use super::super::lowir_builder_cpp::integer_literal;
use super::*;

/// Reads the original in place of a private copy. A value that a call returned
/// or a field held is copied whole (or into a disjoint sub-range) into a slot
/// of its own. A part of it decides what happens, and then it may move on.
/// While nothing writes the original, both can use that, and the copy goes.
/// This has to come before the slot is split, which would carry the object
/// between its places in words, all of them loaded where the copy was.
pub(crate) static READ_ORIGINALS: PassFunction = PassFunction {
    run: read_originals,
};

/// Smaller objects travel in registers.
const kSmallCopy: i64 = 16;
/// How many instructions the search from the readers back to a copy passes.
const kPassed: usize = 2048;

#[derive(Clone, Copy)]
struct Copied {
    copy: InstId,
    block: BlockId,
    slot: SlotId,
    offset: i64,
    bytes: i64,
    align: u8,
    /// Strongest alignment needed by any scalar `Load` reader of this range.
    need_load_align: u8,
    /// Next `Copied` entry on the same slot (`kNoId` if none).
    next_in_slot: u32,
    /// Additional identical-source copies into the exact same `(slot, offset, bytes)`
    /// in other blocks (indices into `extra_copies`).
    extra_first: u32,
    extra_count: u32,
    /// Whether anything else writes to the copied range or makes forwarding unsafe.
    written: bool,
}

#[derive(Clone, Copy)]
struct ExtraCopy {
    copy: InstId,
    block: BlockId,
}

/// An instruction that reads from the copy.
#[derive(Clone, Copy)]
struct Reader {
    copy: u32,
    inst: InstId,
    block: BlockId,
    offset: i64,
}

/// Where a reader finds the bytes instead.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Source {
    base: Value,
    offset: i64,
    /// How the original is aligned at least, as a power of two.
    align: u8,
}

struct Originals<'a, 'ctx> {
    c: CopyCoalescing<'a, 'ctx>,
    copies: Vec<Copied>,
    /// Extra identical-source copies grouped by `Copied::extra_first..`.
    /// Stored as `(owner_copy_index, inst, block)` during collection, then
    /// sorted by `owner_copy_index` before reading.
    extra_copies: Vec<(u32, ExtraCopy)>,
    /// Head of the `Copied` list for each slot, by its position in `copies`.
    of_slot: Vec<u32>,
    readers: Vec<Reader>,
    /// The last walk that came to each block.
    reached: Vec<u32>,
    work: Vec<BlockId>,
    /// The new source of each reader, by its position in `sources`. A copy
    /// that goes has the last position there is.
    source_of: Vec<u32>,
    sources: Vec<Source>,
}

const kGone: u32 = kNoId - 1;

#[inline(always)]
fn ranges_overlap(a_lo: i64, a_len: i64, b_lo: i64, b_len: i64) -> bool {
    let a_hi = a_lo.saturating_add(a_len);
    let b_hi = b_lo.saturating_add(b_len);
    a_lo < b_hi && b_lo < a_hi
}

fn read_originals(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let large = |slot: &Slot| storage_bytes(slot.r#type) > kSmallCopy as u64;
    if !context.body.slots.iter().any(large) {
        return Ok(false);
    }
    let mut pass = Originals {
        c: CopyCoalescing::new(context),
        copies: Vec::new(),
        extra_copies: Vec::new(),
        of_slot: Vec::new(),
        readers: Vec::new(),
        reached: Vec::new(),
        work: Vec::new(),
        source_of: Vec::new(),
        sources: Vec::new(),
    };
    pass.run()
}

impl Originals<'_, '_> {
    fn run(&mut self) -> Result<bool, BadAlloc> {
        self.find_copies()?;
        if self.copies.is_empty() {
            return Ok(false);
        }
        self.c.escaped = escaped_slots(self.c.body(), false)?;
        let kept = |copied: &Copied| self.c.escaped[copied.slot as usize] == 0;
        if !self.copies.iter().any(kept) {
            return Ok(false);
        }
        self.pack_extra_copies();
        self.find_readers()?;
        self.c.c.ensure_cfg_light()?;
        vector::assign(&mut self.reached, self.c.body().blocks.len(), kNoId)?;
        let instructions = self.c.body().instructions.len();
        vector::assign(&mut self.source_of, instructions, kNoId)?;
        self.readers.sort_by_key(|reader| reader.copy);
        let mut changed = false;
        let mut first = 0;
        while first < self.readers.len() {
            let copy = self.readers[first].copy;
            let last = first + self.readers[first..].partition_point(|r| r.copy == copy);
            if !self.copies[copy as usize].written && self.unwritten(copy, first..last)? {
                self.redirect(copy, first..last)?;
                changed = true;
            }
            first = last;
        }
        if changed {
            self.rewrite()?;
        }
        Ok(changed)
    }

    fn pack_extra_copies(&mut self) {
        if self.extra_copies.is_empty() {
            return;
        }
        self.extra_copies.sort_by_key(|entry| entry.0);
        let mut i = 0;
        while i < self.extra_copies.len() {
            let owner = self.extra_copies[i].0;
            let start = i;
            while i < self.extra_copies.len() && self.extra_copies[i].0 == owner {
                i += 1;
            }
            let entry = &mut self.copies[owner as usize];
            entry.extra_first = start as u32;
            entry.extra_count = (i - start) as u32;
        }
    }

    fn is_own_copy(&self, copy_idx: u32, inst: InstId) -> bool {
        let entry = &self.copies[copy_idx as usize];
        if entry.copy == inst {
            return true;
        }
        if entry.extra_count != 0 {
            let first = entry.extra_first as usize;
            let end = first + entry.extra_count as usize;
            return self.extra_copies[first..end]
                .iter()
                .any(|e| e.1.copy == inst);
        }
        false
    }

    fn copy_in_block(&self, copy_idx: u32, block: BlockId) -> Option<InstId> {
        let entry = &self.copies[copy_idx as usize];
        if entry.block == block {
            return Some(entry.copy);
        }
        if entry.extra_count != 0 {
            let first = entry.extra_first as usize;
            let end = first + entry.extra_count as usize;
            for e in &self.extra_copies[first..end] {
                if e.1.block == block {
                    return Some(e.1.copy);
                }
            }
        }
        None
    }

    /// What `copy` reads, once the copies before it are gone.
    /// Returns `None` if an extra copy was redirected to a different source.
    fn resolved_source(&self, copy_idx: u32) -> Option<Source> {
        let entry = &self.copies[copy_idx as usize];
        let of = |inst_id: InstId| {
            let inst = &self.c.body().instructions[inst_id as usize];
            self.sources
                .get(self.source_of[inst_id as usize] as usize)
                .copied()
                .unwrap_or(Source {
                    base: inst.ops[0],
                    offset: 0,
                    align: inst.sub,
                })
        };
        let mut source = of(entry.copy);
        if entry.extra_count != 0 {
            let first = entry.extra_first as usize;
            let end = first + entry.extra_count as usize;
            for e in &self.extra_copies[first..end] {
                let other = of(e.1.copy);
                if other.base != source.base || other.offset != source.offset {
                    return None;
                }
                source.align = source.align.min(other.align);
            }
        }
        Some(source)
    }

    /// The slot ranges filled by copies from a pointer or another slot.
    fn find_copies(&mut self) -> Result<(), BadAlloc> {
        let body = self.c.body();
        let instructions = InstructionWindow::new(body);
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = instructions.link(i) {
                if inst.op == Opcode::CopyObject
                    && inst.flags & IF_VOLATILE.0 == 0
                    && inst.immediate > kSmallCopy
                    && let Some(to) = rooted(body, inst.ops[1])
                    && to.root.is(ValueKind::Slot)
                    && to.offset >= 0
                {
                    let slot = to.root.index;
                    let ty = body.slots[slot as usize].r#type;
                    let slot_bytes = storage_bytes(ty);
                    let from = inst.ops[0];
                    let in_bounds = (to.offset as u64)
                        .checked_add(inst.immediate as u64)
                        .is_some_and(|end| end <= slot_bytes);
                    let from_ok = from.is(ValueKind::Slot)
                        || (from.is(ValueKind::Temp)
                            && body.temps[from.index as usize].r#type.is_pointer());
                    if in_bounds && from_ok {
                        if self.of_slot.is_empty() {
                            vector::assign(&mut self.of_slot, body.slots.len(), kNoId)?;
                        }
                        let mut matched = kNoId;
                        let mut overlapped = false;
                        let mut cur = self.of_slot[slot as usize];
                        while cur != kNoId {
                            let existing = &mut self.copies[cur as usize];
                            if existing.offset == to.offset
                                && existing.bytes == inst.immediate
                                && body.instructions[existing.copy as usize].ops[0] == from
                            {
                                matched = cur;
                                break;
                            }
                            if ranges_overlap(
                                existing.offset,
                                existing.bytes,
                                to.offset,
                                inst.immediate,
                            ) {
                                existing.written = true;
                                overlapped = true;
                            }
                            cur = existing.next_in_slot;
                        }
                        if matched != kNoId {
                            let same_block = self.copies[matched as usize].block == block
                                || self
                                    .extra_copies
                                    .iter()
                                    .any(|e| e.0 == matched && e.1.block == block);
                            if same_block {
                                self.copies[matched as usize].written = true;
                            } else {
                                self.copies[matched as usize].align =
                                    self.copies[matched as usize].align.min(inst.sub);
                                vector::push(
                                    &mut self.extra_copies,
                                    (matched, ExtraCopy { copy: i, block }),
                                )?;
                            }
                        } else if !overlapped {
                            let id = self.copies.len() as u32;
                            let head = self.of_slot[slot as usize];
                            self.of_slot[slot as usize] = id;
                            vector::push(
                                &mut self.copies,
                                Copied {
                                    copy: i,
                                    block,
                                    slot,
                                    offset: to.offset,
                                    bytes: inst.immediate,
                                    align: inst.sub,
                                    need_load_align: 0,
                                    next_in_slot: head,
                                    extra_first: 0,
                                    extra_count: 0,
                                    written: false,
                                },
                            )?;
                        }
                    }
                }
                i = inst.next;
            }
        }
        Ok(())
    }

    /// Finds what reads each copy, and drops those that anything else writes
    /// or that a call can reach.
    fn find_readers(&mut self) -> Result<(), BadAlloc> {
        let body = &*self.c.c.body;
        let instructions = InstructionWindow::new(body);
        for copied in &mut self.copies {
            if self.c.escaped[copied.slot as usize] != 0 {
                copied.written = true;
                self.of_slot[copied.slot as usize] = kNoId;
            }
        }
        let of_slot = &self.of_slot;
        let slot_of = |v: Value| {
            let at = rooted(body, v)?;
            let head = at
                .root
                .is(ValueKind::Slot)
                .then(|| of_slot[at.root.index as usize])?;
            (head != kNoId).then_some((at.root.index, head, at.offset))
        };
        let mut written = Vec::new();
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = instructions.link(i) {
                let target = match inst.op {
                    Opcode::Store | Opcode::CopyObject => inst.ops[1],
                    Opcode::ZeroInit | Opcode::Return => inst.ops[0],
                    _ => Value::none(),
                };
                if let Some((slot, mut cur, offset)) = slot_of(target) {
                    let write_len = match inst.op {
                        Opcode::Store => storage_bytes(inst.r#type) as i64,
                        Opcode::CopyObject | Opcode::ZeroInit => inst.immediate,
                        _ => storage_bytes(body.slots[slot as usize].r#type) as i64,
                    };
                    while cur != kNoId {
                        let c = self.copies[cur as usize];
                        if !self.is_own_copy(cur, i)
                            && (inst.op == Opcode::Return
                                || offset < 0
                                || write_len <= 0
                                || ranges_overlap(offset, write_len, c.offset, c.bytes))
                        {
                            vector::push(&mut written, cur)?;
                        }
                        cur = c.next_in_slot;
                    }
                }
                if matches!(inst.op, Opcode::Load | Opcode::CopyObject)
                    && let Some((_, mut cur, offset)) = slot_of(inst.ops[0])
                {
                    let read = match inst.op {
                        Opcode::Load => storage_bytes(inst.r#type) as i64,
                        _ => inst.immediate,
                    };
                    while cur != kNoId {
                        let c = self.copies[cur as usize];
                        if offset < 0 || read <= 0 {
                            vector::push(&mut written, cur)?;
                        } else if ranges_overlap(offset, read, c.offset, c.bytes) {
                            let rel = offset - c.offset;
                            if inst.flags & IF_VOLATILE.0 != 0
                                || rel < 0
                                || read > c.bytes
                                || rel > c.bytes - read
                            {
                                vector::push(&mut written, cur)?;
                            } else {
                                if inst.op == Opcode::Load {
                                    let align = u64::from(data_alignment(inst.r#type)).max(1);
                                    let need = align.trailing_zeros() as u8;
                                    if c.align < need || ((rel as u64) & (align - 1)) != 0 {
                                        vector::push(&mut written, cur)?;
                                    } else if need > self.copies[cur as usize].need_load_align {
                                        self.copies[cur as usize].need_load_align = need;
                                    }
                                }
                                vector::push(
                                    &mut self.readers,
                                    Reader {
                                        copy: cur,
                                        inst: i,
                                        block,
                                        offset: rel,
                                    },
                                )?;
                            }
                        }
                        cur = c.next_in_slot;
                    }
                }
                i = inst.next;
            }
        }
        for copy in written {
            self.copies[copy as usize].written = true;
        }
        Ok(())
    }

    /// Whether the original is the same at each of `readers` as it was when it
    /// was copied. Goes back from them to the copy, over all ways that lead to
    /// one from it.
    fn unwritten(&mut self, copy: u32, readers: std::ops::Range<usize>) -> Result<bool, BadAlloc> {
        let copied = self.copies[copy as usize];
        let Some(source) = self.resolved_source(copy) else {
            return Ok(false);
        };
        if copied.need_load_align != 0
            && (source.align < copied.need_load_align
                || ((source.offset as u64) & ((1u64 << copied.need_load_align) - 1)) != 0)
        {
            return Ok(false);
        }
        let body = &*self.c.c.body;
        let cfg = &self.c.c.cfg;
        let origin = rooted(body, source.base).map(|at| Rooted {
            offset: at.offset.wrapping_add(source.offset),
            ..at
        });
        let facts = &self.c;
        let mut left = kPassed;
        let mut still = |from: InstId, to: InstId| {
            let mut i = from;
            while i != to && i != kNoId && left != 0 {
                let inst = &body.instructions[i as usize];
                if facts.writes_original(inst, origin, copied.bytes as u64) {
                    return false;
                }
                i = inst.next;
                left -= 1;
            }
            i == to
        };
        self.work.clear();
        for reader in &self.readers[readers] {
            // A reader writes as well where it copies the object on.
            let after = body.instructions[reader.inst as usize].next;
            if let Some(copy_inst) = self.copy_in_block(copy, reader.block) {
                let head_next = body.instructions[copy_inst as usize].next;
                if !still(head_next, after) {
                    return Ok(false);
                }
            } else {
                if !still(body.blocks[reader.block as usize].first, after) {
                    return Ok(false);
                }
                if self.reached[reader.block as usize] != copy {
                    self.reached[reader.block as usize] = copy;
                    vector::push(&mut self.work, reader.block)?;
                }
            }
        }
        while let Some(block) = self.work.pop() {
            if cfg.pred_count(block) == 0 || cfg.flags[block as usize] & BF_HANDLER != 0 {
                return Ok(false);
            }
            for &pred in cfg.pred.row_slice(block) {
                // The whole of a block on the way is passed, also of one with
                // a reader, and the rest of the block with the copy.
                let pred_copy = self.copy_in_block(copy, pred);
                let first = match pred_copy {
                    Some(copy_inst) => body.instructions[copy_inst as usize].next,
                    None => body.blocks[pred as usize].first,
                };
                if !still(first, kNoId) {
                    return Ok(false);
                }
                if pred_copy.is_none() && self.reached[pred as usize] != copy {
                    self.reached[pred as usize] = copy;
                    vector::push(&mut self.work, pred)?;
                }
            }
        }
        Ok(true)
    }

    fn redirect(&mut self, copy: u32, readers: std::ops::Range<usize>) -> Result<(), BadAlloc> {
        let copied = self.copies[copy as usize];
        let source = self.resolved_source(copy).unwrap();
        for reader in &self.readers[readers] {
            let source = Source {
                offset: source.offset.wrapping_add(reader.offset),
                ..source
            };
            self.source_of[reader.inst as usize] = self.sources.len() as u32;
            vector::push(&mut self.sources, source)?;
        }
        self.source_of[copied.copy as usize] = kGone;
        if copied.extra_count != 0 {
            let first = copied.extra_first as usize;
            let end = first + copied.extra_count as usize;
            for e in &self.extra_copies[first..end] {
                self.source_of[e.1.copy as usize] = kGone;
            }
        }
        // Readers of an object further back were found before these.
        if let Some(at) = rooted(self.c.body(), source.base)
            && at.root.is(ValueKind::Slot)
            && let Some(&head) = self.of_slot.get(at.root.index as usize)
        {
            let mut earlier = head;
            while earlier != kNoId {
                let next = self.copies[earlier as usize].next_in_slot;
                if earlier > copy {
                    self.copies[earlier as usize].written = true;
                }
                earlier = next;
            }
        }
        stores_removed(self.c.c.stats);
        Ok(())
    }

    /// Gives the readers their new sources and takes out the copies.
    fn rewrite(&mut self) -> Result<(), BadAlloc> {
        let body = &mut *self.c.c.body;
        for at in 0..body.layout.len() {
            let block = body.layout[at];
            let mut previous = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let next = body.instructions[i as usize].next;
                let source = self.source_of.get(i as usize).copied().unwrap_or(kNoId);
                if source == kGone {
                    unlink_after(body, block, previous, i);
                    i = next;
                    continue;
                }
                if let Some(&source) = self.sources.get(source as usize) {
                    let mut from = source.base;
                    if source.offset != 0 {
                        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                        index.sub = super::super::ir_symbol_model_h::IPK_FIELD.0;
                        index.set_index_bounds(part_bounds(body));
                        index.ops[0] = from;
                        index.ops[1] = integer_value(body, integer_literal(source.offset))?;
                        index.location = body.instructions[i as usize].location;
                        let id = append_instruction(body, index)?;
                        let result = append_temp(body, body.pointer_type(), id)?;
                        body.instructions[id as usize].result = result;
                        insert_after(body, block, previous, id);
                        from = Value::temp(result);
                    }
                    let inst = &mut body.instructions[i as usize];
                    inst.ops[0] = from;
                    match inst.op {
                        Opcode::CopyObject => inst.sub = inst.sub.min(source.align),
                        // What is known of the slot's type need not hold there.
                        _ => inst.flags &= !IF_TYPED.0,
                    }
                }
                previous = i;
                i = next;
            }
        }
        Ok(())
    }
}
