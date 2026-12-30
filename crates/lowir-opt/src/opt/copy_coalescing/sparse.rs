use super::super::lowir_builder_cpp::integer_literal;
use super::*;

/// Maximum distinct store ranges tracked for a sparsely initialized slot.
const kMaxSparseRanges: usize = 16;
/// Maximum number of scalar stores replayed in place of a single CopyObject.
const kMaxReplayedStores: usize = 8;

#[derive(Clone, Copy)]
struct ByteRange {
    lo: i64,
    hi: i64,
}

#[derive(Clone, Copy)]
struct RecordedStore {
    slot: SlotId,
    offset: i64,
    width: u64,
    r#type: Type,
    value: Value,
    flags: u8,
}

struct SlotState {
    eligible: bool,
    has_copy_read: bool,
    has_other_read: bool,
    replaced_any: bool,
    ever_written: Vec<ByteRange>,
}

impl SlotState {
    fn new(eligible: bool) -> Self {
        Self {
            eligible,
            has_copy_read: false,
            has_other_read: false,
            replaced_any: false,
            ever_written: Vec::new(),
        }
    }
}

#[inline(always)]
fn slot_of(v: Value, derived: &[SlotId]) -> SlotId {
    if v.is(ValueKind::Slot) {
        v.index
    } else if v.is(ValueKind::Temp) && (v.index as usize) < derived.len() {
        derived[v.index as usize]
    } else {
        kNoId
    }
}

fn record_range(ranges: &mut Vec<ByteRange>, lo: i64, hi: i64) -> Result<bool, BadAlloc> {
    if ranges.iter().any(|r| r.lo == lo && r.hi == hi) {
        return Ok(true);
    }
    if ranges.len() >= kMaxSparseRanges {
        return Ok(false);
    }
    vector::push(ranges, ByteRange { lo, hi })?;
    Ok(true)
}

impl CopyCoalescing<'_, '_> {
    /// Replaces a large `CopyObject` from a sparsely written private slot
    /// (for example `Option::<LargeStruct>::None`, where only a discriminant
    /// store initializes the slot) with direct stores into the copy
    /// destination. When no other reads of the slot remain, the dead stores
    /// to the private slot are removed as well.
    #[inline(never)]
    pub(super) fn forward_sparse_copies(&mut self) -> Result<bool, BadAlloc> {
        let b = &*self.c.body;
        let slots = b.slots.len();
        if slots == 0
            || self.escaped.len() < slots
            || !b
                .slots
                .iter()
                .enumerate()
                .any(|(idx, slot)| self.escaped[idx] == 0 && storage_bytes(slot.r#type) > 16)
        {
            return Ok(false);
        }

        let mut derived = Vec::new();
        vector::assign(&mut derived, b.temps.len(), kNoId)?;
        Self::trace_slot_addresses(b, &mut derived, slot_of);

        let mut states = self.collect_sparse_slots(&derived)?;
        if !states
            .iter()
            .any(|s| s.eligible && s.has_copy_read && !s.ever_written.is_empty())
        {
            return Ok(false);
        }

        if !self.rewrite_sparse_copies(&derived, &mut states)? {
            return Ok(false);
        }

        self.remove_dead_sparse_stores(&derived, &states);
        Ok(true)
    }

    fn collect_sparse_slots(&self, derived: &[SlotId]) -> Result<Vec<SlotState>, BadAlloc> {
        let b = &*self.c.body;
        let mut states = Vec::new();
        vector::reserve_move(&mut states, b.slots.len())?;
        for (idx, slot) in b.slots.iter().enumerate() {
            let ok = self.escaped[idx] == 0 && storage_bytes(slot.r#type) > 16;
            vector::push(&mut states, SlotState::new(ok))?;
        }

        let mut alloc_error = false;
        for &block in &b.layout {
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let inst = &b.instructions[i as usize];
                let dead_step = (inst.op == Opcode::Addr
                    || inst.op == Opcode::Index
                    || (inst.op == Opcode::Copy && inst.r#type.is_pointer()))
                    && inst.result != kNoId
                    && self.uses.get(inst.result as usize).copied() == Some(0);
                if !dead_step {
                    let step_slot = if inst.result != kNoId
                        && (inst.op == Opcode::Addr
                            || inst.op == Opcode::Index
                            || (inst.op == Opcode::Copy && inst.r#type.is_pointer()))
                    {
                        derived[inst.result as usize]
                    } else {
                        kNoId
                    };
                    let mut position = 0u32;
                    let Ok(()) = for_each_operand_const(
                        b,
                        inst,
                        #[inline(always)]
                        |v| -> Result<(), Infallible> {
                            let at = position;
                            position = position.wrapping_add(1);
                            let slot = slot_of(*v, derived);
                            if slot == kNoId || !states[slot as usize].eligible {
                                return Ok(());
                            }
                            if step_slot == slot && at == 0 {
                                return Ok(());
                            }
                            let Some(r) = rooted(b, *v) else {
                                states[slot as usize].eligible = false;
                                return Ok(());
                            };
                            if r.root != Value::slot(slot) {
                                states[slot as usize].eligible = false;
                                return Ok(());
                            }
                            let slot_bytes = storage_bytes(b.slots[slot as usize].r#type);
                            if inst.op == Opcode::Store && at == 1 {
                                let width = storage_bytes(inst.r#type);
                                if (inst.flags & IF_VOLATILE.0) != 0
                                    || inst.ops[0].is(ValueKind::Slot)
                                    || slot_of(inst.ops[0], derived) == slot
                                    || width == 0
                                    || r.offset < 0
                                    || (r.offset as u64)
                                        .checked_add(width)
                                        .is_none_or(|hi| hi > slot_bytes)
                                {
                                    states[slot as usize].eligible = false;
                                    return Ok(());
                                }
                                match record_range(
                                    &mut states[slot as usize].ever_written,
                                    r.offset,
                                    r.offset.wrapping_add(width as i64),
                                ) {
                                    Ok(true) => {}
                                    Ok(false) => states[slot as usize].eligible = false,
                                    Err(_) => {
                                        alloc_error = true;
                                        states[slot as usize].eligible = false;
                                    }
                                }
                            } else if inst.op == Opcode::CopyObject && at == 0 {
                                if (inst.flags & IF_VOLATILE.0) != 0 {
                                    states[slot as usize].has_other_read = true;
                                } else {
                                    states[slot as usize].has_copy_read = true;
                                }
                            } else if inst.op == Opcode::Load && at == 0 {
                                states[slot as usize].has_other_read = true;
                            } else {
                                states[slot as usize].eligible = false;
                            }
                            Ok(())
                        },
                    );
                }
                i = inst.next;
            }
        }
        if alloc_error {
            return Err(BadAlloc);
        }
        Ok(states)
    }

    fn rewrite_sparse_copies(
        &mut self,
        derived: &[SlotId],
        states: &mut [SlotState],
    ) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut block_stores = Vec::<RecordedStore>::new();
        let mut relevant = Vec::<RecordedStore>::new();
        let mut overflowed = Vec::<u8>::new();
        vector::assign(&mut overflowed, states.len(), 0u8)?;

        for bi in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[bi];
            block_stores.clear();
            overflowed.fill(0);
            let mut prev = kNoId;
            let mut i = self.c.body.blocks[block as usize].first;
            while i != kNoId {
                let inst = self.c.body.instructions[i as usize];
                let next = inst.next;
                if inst.op == Opcode::Store && (inst.flags & IF_VOLATILE.0) == 0 {
                    let slot = slot_of(inst.ops[1], derived);
                    if slot != kNoId
                        && states[slot as usize].eligible
                        && states[slot as usize].has_copy_read
                        && !states[slot as usize].ever_written.is_empty()
                        && let Some(r) = rooted(&self.c.body, inst.ops[1])
                        && r.root == Value::slot(slot)
                    {
                        let count = block_stores.iter().filter(|s| s.slot == slot).count();
                        if count >= kMaxSparseRanges {
                            overflowed[slot as usize] = 1;
                        } else {
                            vector::push(
                                &mut block_stores,
                                RecordedStore {
                                    slot,
                                    offset: r.offset,
                                    width: storage_bytes(inst.r#type),
                                    r#type: inst.r#type,
                                    value: inst.ops[0],
                                    flags: inst.flags,
                                },
                            )?;
                        }
                    }
                    prev = i;
                    i = next;
                    continue;
                }

                if inst.op == Opcode::CopyObject && (inst.flags & IF_VOLATILE.0) == 0 {
                    let slot = slot_of(inst.ops[0], derived);
                    if slot != kNoId
                        && states[slot as usize].eligible
                        && !states[slot as usize].ever_written.is_empty()
                    {
                        let can_replace = self.try_plan_sparse_copy(
                            &inst,
                            slot,
                            derived,
                            &states[slot as usize],
                            overflowed[slot as usize] != 0,
                            &block_stores,
                            &mut relevant,
                        )?;
                        if can_replace {
                            prev = self.emit_sparse_copy_stores(block, prev, &inst, &relevant)?;
                            unlink_after(&mut self.c.body, block, prev, i);
                            states[slot as usize].replaced_any = true;
                            stores_removed(self.c.stats);
                            changed = true;
                            i = next;
                            continue;
                        }
                        states[slot as usize].has_other_read = true;
                    }
                }
                prev = i;
                i = next;
            }
        }
        Ok(changed)
    }

    fn emit_sparse_copy_stores(
        &mut self,
        block: BlockId,
        mut prev: InstId,
        copy: &Instruction,
        relevant: &[RecordedStore],
    ) -> Result<InstId, BadAlloc> {
        let dst = copy.ops[1];
        let copy_off = rooted(&self.c.body, copy.ops[0]).unwrap().offset;
        let mut dst_base = dst;
        let needs_index = relevant.iter().any(|s| s.offset != copy_off);
        if needs_index && dst.is(ValueKind::Slot) {
            let body = &mut *self.c.body;
            let ptr_ty = body.pointer_type();
            let mut addr = make_instruction(Opcode::Addr, ptr_ty);
            addr.ops[0] = dst;
            addr.location = copy.location;
            let id = append_instruction(body, addr)?;
            let res = append_temp(body, ptr_ty, id)?;
            body.instructions[id as usize].result = res;
            insert_after(body, block, prev, id);
            prev = id;
            dst_base = Value::temp(res);
        }
        for &store_info in relevant {
            let rel_off = store_info.offset - copy_off;
            let target = if rel_off == 0 {
                dst
            } else {
                let body = &mut *self.c.body;
                let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                index.sub = super::super::ir_symbol_model_h::IPK_FIELD.0;
                index.set_index_bounds(part_bounds(body));
                index.ops[0] = dst_base;
                index.ops[1] = integer_value(body, integer_literal(rel_off))?;
                index.location = copy.location;
                let id = append_instruction(body, index)?;
                let res = append_temp(body, body.pointer_type(), id)?;
                body.instructions[id as usize].result = res;
                insert_after(body, block, prev, id);
                prev = id;
                Value::temp(res)
            };
            let body = &mut *self.c.body;
            let mut store = make_instruction(Opcode::Store, store_info.r#type);
            store.ops[0] = store_info.value;
            store.ops[1] = target;
            store.flags = store_info.flags & !IF_TYPED.0;
            store.location = copy.location;
            let id = append_instruction(body, store)?;
            insert_after(body, block, prev, id);
            prev = id;
        }
        Ok(prev)
    }

    fn remove_dead_sparse_stores(&mut self, derived: &[SlotId], states: &[SlotState]) {
        if !states
            .iter()
            .any(|s| s.eligible && s.replaced_any && !s.has_other_read)
        {
            return;
        }
        let body = &mut *self.c.body;
        for bi in 0..body.layout.len() {
            let block = body.layout[bi];
            let mut prev = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = body.instructions[i as usize];
                let next = inst.next;
                if inst.op == Opcode::Store {
                    let slot = slot_of(inst.ops[1], derived);
                    if slot != kNoId {
                        let st = &states[slot as usize];
                        if st.eligible && st.replaced_any && !st.has_other_read {
                            unlink_after(body, block, prev, i);
                            stores_removed(self.c.stats);
                            i = next;
                            continue;
                        }
                    }
                }
                prev = i;
                i = next;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn try_plan_sparse_copy(
        &self,
        copy: &Instruction,
        slot: SlotId,
        derived: &[SlotId],
        state: &SlotState,
        overflowed: bool,
        block_stores: &[RecordedStore],
        out: &mut Vec<RecordedStore>,
    ) -> Result<bool, BadAlloc> {
        out.clear();
        if overflowed || copy.immediate <= 16 {
            return Ok(false);
        }
        let body = &*self.c.body;
        let Some(from) = rooted(body, copy.ops[0]) else {
            return Ok(false);
        };
        if from.root != Value::slot(slot) || from.offset < 0 {
            return Ok(false);
        }
        let copy_lo = from.offset;
        let copy_len = copy.immediate as u64;
        let slot_bytes = storage_bytes(body.slots[slot as usize].r#type);
        let Some(copy_hi_u) = (copy_lo as u64).checked_add(copy_len) else {
            return Ok(false);
        };
        if copy_hi_u > slot_bytes {
            return Ok(false);
        }
        let copy_hi = copy_hi_u as i64;

        let dst = copy.ops[1];
        if slot_of(dst, derived) == slot {
            return Ok(false);
        }
        let dst_ok = dst.is(ValueKind::Slot)
            || (dst.is(ValueKind::Temp)
                && (dst.index as usize) < body.temps.len()
                && body.temps[dst.index as usize].r#type.is_pointer());
        if !dst_ok {
            return Ok(false);
        }

        // Collect every store to `slot` in this block that overlaps the copied slice.
        let mut total_bytes = 0u64;
        for &s in block_stores {
            if s.slot != slot {
                continue;
            }
            let s_lo = s.offset;
            let s_hi = s.offset.wrapping_add(s.width as i64);
            if s_hi <= copy_lo || s_lo >= copy_hi {
                continue;
            }
            if s_lo < copy_lo || s_hi > copy_hi {
                return Ok(false);
            }
            let rel_off = (s_lo - copy_lo) as u64;
            let align = u64::from(data_alignment(s.r#type)).max(1);
            let need_align = align.trailing_zeros() as u8;
            if copy.sub < need_align || (rel_off & (align - 1)) != 0 {
                return Ok(false);
            }
            if out.len() >= kMaxReplayedStores {
                return Ok(false);
            }
            total_bytes = total_bytes.saturating_add(s.width);
            vector::push(out, s)?;
        }
        if out.is_empty() || total_bytes.saturating_mul(2) > copy_len {
            return Ok(false);
        }

        // Every byte range ever written to `slot` anywhere in the function
        // that intersects [copy_lo, copy_hi) must lie fully inside [copy_lo, copy_hi)
        // and be completely overwritten by a store in this block prior to the copy.
        for &w in &state.ever_written {
            if w.hi <= copy_lo || w.lo >= copy_hi {
                continue;
            }
            if w.lo < copy_lo || w.hi > copy_hi {
                return Ok(false);
            }
            let covered = out.iter().any(|s| {
                let s_lo = s.offset;
                let s_hi = s.offset.wrapping_add(s.width as i64);
                s_lo <= w.lo && s_hi >= w.hi
            });
            if !covered {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
