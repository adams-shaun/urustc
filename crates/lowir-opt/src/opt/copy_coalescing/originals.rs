use super::super::lowir_builder_cpp::integer_literal;
use super::*;

/// Reads the original in place of a private copy. A value that a call returned
/// or a field held is copied whole into a slot of its own. A part of it decides
/// what happens, and then it may move on whole. While nothing writes the
/// original, both can use that, and the copy goes. This has to come before the
/// slot is split, which would carry the object between its places in words, all
/// of them loaded where the copy was.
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
    /// Whether anything else writes to the slot.
    written: bool,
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
#[derive(Clone, Copy)]
struct Source {
    base: Value,
    offset: i64,
    /// How the original is aligned at least, as a power of two.
    align: u8,
}

struct Originals<'a, 'ctx> {
    c: CopyCoalescing<'a, 'ctx>,
    copies: Vec<Copied>,
    /// The copy into each slot, by its position in `copies`.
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

fn read_originals(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let large = |slot: &Slot| storage_bytes(slot.r#type) > kSmallCopy as u64;
    if !context.body.slots.iter().any(large) {
        return Ok(false);
    }
    let mut pass = Originals {
        c: CopyCoalescing::new(context),
        copies: Vec::new(),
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

    /// What `copy` reads, once the copies before it are gone.
    fn source(&self, copy: InstId) -> Source {
        let inst = &self.c.body().instructions[copy as usize];
        let source = self.sources.get(self.source_of[copy as usize] as usize);
        source.copied().unwrap_or(Source {
            base: inst.ops[0],
            offset: 0,
            align: inst.sub,
        })
    }

    /// The slots that one copy fills whole.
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
                    && to.offset == 0
                {
                    let slot = to.root.index;
                    let ty = body.slots[slot as usize].r#type;
                    let from = inst.ops[0];
                    if self.of_slot.is_empty() {
                        vector::assign(&mut self.of_slot, body.slots.len(), kNoId)?;
                    }
                    if self.of_slot[slot as usize] == kNoId
                        && storage_bytes(ty) == inst.immediate as u64
                        && inst.sub >= ty.align_log2() as u8
                        && (from.is(ValueKind::Slot)
                            || (from.is(ValueKind::Temp)
                                && body.temps[from.index as usize].r#type.is_pointer()))
                    {
                        self.of_slot[slot as usize] = self.copies.len() as u32;
                        vector::push(
                            &mut self.copies,
                            Copied {
                                copy: i,
                                block,
                                slot,
                                written: false,
                            },
                        )?;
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
        for copied in &self.copies {
            if self.c.escaped[copied.slot as usize] != 0 {
                self.of_slot[copied.slot as usize] = kNoId;
            }
        }
        let of_slot = &self.of_slot;
        let copied = |v: Value| {
            let at = rooted(body, v)?;
            let copy = (at.root.is(ValueKind::Slot)).then(|| of_slot[at.root.index as usize])?;
            (copy != kNoId).then_some((copy, at.offset))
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
                if let Some((copy, _)) = copied(target)
                    && self.copies[copy as usize].copy != i
                {
                    vector::push(&mut written, copy)?;
                }
                if matches!(inst.op, Opcode::Load | Opcode::CopyObject)
                    && let Some((copy, offset)) = copied(inst.ops[0])
                {
                    let whole = self.copies[copy as usize];
                    let bytes = body.instructions[whole.copy as usize].immediate;
                    let read = match inst.op {
                        Opcode::Load => storage_bytes(inst.r#type) as i64,
                        _ => inst.immediate,
                    };
                    if inst.flags & IF_VOLATILE.0 != 0
                        || offset < 0
                        || read > bytes
                        || offset > bytes - read
                    {
                        vector::push(&mut written, copy)?;
                    }
                    vector::push(
                        &mut self.readers,
                        Reader {
                            copy,
                            inst: i,
                            block,
                            offset,
                        },
                    )?;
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
        let source = self.source(copied.copy);
        let body = &*self.c.c.body;
        let cfg = &self.c.c.cfg;
        let head = &body.instructions[copied.copy as usize];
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
                if facts.writes_original(inst, origin, head.immediate as u64) {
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
            if reader.block == copied.block {
                if !still(head.next, after) {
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
                let first = match pred == copied.block {
                    true => head.next,
                    false => body.blocks[pred as usize].first,
                };
                if !still(first, kNoId) {
                    return Ok(false);
                }
                if pred != copied.block && self.reached[pred as usize] != copy {
                    self.reached[pred as usize] = copy;
                    vector::push(&mut self.work, pred)?;
                }
            }
        }
        Ok(true)
    }

    fn redirect(&mut self, copy: u32, readers: std::ops::Range<usize>) -> Result<(), BadAlloc> {
        let copied = self.copies[copy as usize];
        let source = self.source(copied.copy);
        for reader in &self.readers[readers] {
            let source = Source {
                offset: source.offset.wrapping_add(reader.offset),
                ..source
            };
            self.source_of[reader.inst as usize] = self.sources.len() as u32;
            vector::push(&mut self.sources, source)?;
        }
        self.source_of[copied.copy as usize] = kGone;
        // Readers of an object further back were found before these.
        if let Some(at) = rooted(self.c.body(), source.base)
            && at.root.is(ValueKind::Slot)
            && let Some(&earlier) = self.of_slot.get(at.root.index as usize)
            && earlier != kNoId
            && earlier > copy
        {
            self.copies[earlier as usize].written = true;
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
