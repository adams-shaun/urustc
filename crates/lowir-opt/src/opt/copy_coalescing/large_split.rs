use super::super::lowir_builder_cpp::integer_literal;
use super::super::lowir_local_kinds_h::SlotKind;
use super::*;

/// Only split non-escaped object slots larger than `aggregate_slots`'s 512-byte
/// field-tracking limit.
const kLargeSlotMinBytes: u64 = 512;
const kMaxLargeComponents: usize = 32;

#[derive(Clone, Copy)]
struct Access {
    lo: u64,
    hi: u64,
    scalar_type: Type,
    is_copy: bool,
    volatile: bool,
}

#[derive(Clone, Copy)]
struct Component {
    lo: u64,
    hi: u64,
    slot: SlotId,
}

struct LargeSlotState {
    eligible: bool,
    has_copy: bool,
    accesses: Vec<Access>,
    components: Vec<Component>,
}

impl LargeSlotState {
    fn new(eligible: bool) -> Self {
        Self {
            eligible,
            has_copy: false,
            accesses: Vec::new(),
            components: Vec::new(),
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

impl CopyCoalescing<'_, '_> {
    /// Splits non-escaped large object slots (`> 512` bytes, above
    /// `aggregate_slots`'s per-eightbyte mask limit) whose accesses partition
    /// cleanly into disjoint sub-ranges alongside at least one `CopyObject`
    /// sub-range (such as a `(LargeStruct, u8)` tuple). Splitting exposes
    /// scalar fields to `PROMOTE_SLOTS` and exact-size sub-object slots to
    /// `SHARE_NONESCAPING_SLOTS` move coalescing.
    #[inline(never)]
    pub(super) fn split_disjoint_large_slots(&mut self) -> Result<bool, BadAlloc> {
        let b = &*self.c.body;
        let slots = b.slots.len();
        if slots == 0
            || self.escaped.len() < slots
            || !b.slots.iter().enumerate().any(|(idx, slot)| {
                self.escaped[idx] == 0
                    && slot.r#type.is_object()
                    && storage_bytes(slot.r#type) > kLargeSlotMinBytes
            })
        {
            return Ok(false);
        }

        let mut derived = Vec::new();
        vector::assign(&mut derived, b.temps.len(), kNoId)?;
        Self::trace_slot_addresses(b, &mut derived, slot_of);

        let mut states = self.collect_large_slot_accesses(&derived)?;
        if !self.plan_large_slot_components(&mut states)? {
            return Ok(false);
        }
        self.rewrite_large_slot_accesses(&derived, &states)?;
        Ok(true)
    }

    fn collect_large_slot_accesses(
        &self,
        derived: &[SlotId],
    ) -> Result<Vec<LargeSlotState>, BadAlloc> {
        let b = &*self.c.body;
        let mut states = Vec::new();
        vector::reserve_move(&mut states, b.slots.len())?;
        for (idx, slot) in b.slots.iter().enumerate() {
            let ok = self.escaped[idx] == 0
                && slot.r#type.is_object()
                && storage_bytes(slot.r#type) > kLargeSlotMinBytes;
            vector::push(&mut states, LargeSlotState::new(ok))?;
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
                            if r.root != Value::slot(slot) || r.offset < 0 {
                                states[slot as usize].eligible = false;
                                return Ok(());
                            }
                            let (width, scalar_type, is_copy) = match (inst.op, at) {
                                (Opcode::Load, 0) => {
                                    (storage_bytes(inst.r#type), inst.r#type, false)
                                }
                                (Opcode::Store, 1) => {
                                    if slot_of(inst.ops[0], derived) == slot {
                                        states[slot as usize].eligible = false;
                                        return Ok(());
                                    }
                                    (storage_bytes(inst.r#type), inst.r#type, false)
                                }
                                (Opcode::CopyObject, 0 | 1) => {
                                    if inst.immediate <= 0 {
                                        states[slot as usize].eligible = false;
                                        return Ok(());
                                    }
                                    (inst.immediate as u64, Type::scalar(TypeKind::Void), true)
                                }
                                (Opcode::ZeroInit, 0) => {
                                    if inst.immediate <= 0 {
                                        states[slot as usize].eligible = false;
                                        return Ok(());
                                    }
                                    (inst.immediate as u64, Type::scalar(TypeKind::Void), false)
                                }
                                _ => {
                                    states[slot as usize].eligible = false;
                                    return Ok(());
                                }
                            };
                            let slot_bytes = storage_bytes(b.slots[slot as usize].r#type);
                            let lo = r.offset as u64;
                            let Some(hi) = lo.checked_add(width) else {
                                states[slot as usize].eligible = false;
                                return Ok(());
                            };
                            if width == 0 || hi > slot_bytes || (lo == 0 && hi == slot_bytes) {
                                states[slot as usize].eligible = false;
                                return Ok(());
                            }
                            let st = &mut states[slot as usize];
                            st.has_copy = st.has_copy || is_copy;
                            let acc = Access {
                                lo,
                                hi,
                                scalar_type,
                                is_copy,
                                volatile: (inst.flags & IF_VOLATILE.0) != 0,
                            };
                            if vector::push(&mut st.accesses, acc).is_err() {
                                alloc_error = true;
                                st.eligible = false;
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

    fn plan_large_slot_components(
        &mut self,
        states: &mut [LargeSlotState],
    ) -> Result<bool, BadAlloc> {
        let mut any = false;
        let orig_slots = states.len();
        for s in 0..orig_slots {
            if !states[s].eligible || !states[s].has_copy || states[s].accesses.is_empty() {
                states[s].eligible = false;
                continue;
            }
            states[s]
                .accesses
                .sort_unstable_by(|a, b| a.lo.cmp(&b.lo).then_with(|| a.hi.cmp(&b.hi)));
            let slot_ty = self.c.body.slots[s].r#type;
            let slot_bytes = storage_bytes(slot_ty);
            let slot_align = 1u64 << slot_ty.align_log2();

            // Merge overlapping access intervals into disjoint components.
            let mut merged: Vec<(u64, u64, usize, usize)> = Vec::new();
            let accs = &states[s].accesses;
            let mut k = 0;
            while k < accs.len() {
                let first = k;
                let lo = accs[k].lo;
                let mut hi = accs[k].hi;
                k += 1;
                while k < accs.len() && accs[k].lo < hi {
                    hi = hi.max(accs[k].hi);
                    k += 1;
                }
                if merged.len() >= kMaxLargeComponents {
                    merged.clear();
                    break;
                }
                vector::push(&mut merged, (lo, hi, first, k))?;
            }
            if merged.is_empty()
                || (merged.len() == 1 && merged[0].0 == 0 && merged[0].1 == slot_bytes)
            {
                states[s].eligible = false;
                continue;
            }

            // Create one replacement slot per disjoint component.
            let mut comps = Vec::new();
            for &(lo, hi, first, end) in &merged {
                let slice = &states[s].accesses[first..end];
                let bytes = hi - lo;
                let first_ty = slice[0].scalar_type;
                let all_same_scalar = !first_ty.is_void()
                    && !first_ty.is_object()
                    && first_ty.kind() != TypeKind::V256
                    && storage_bytes(first_ty) == bytes
                    && slice.iter().all(|a| {
                        !a.is_copy
                            && !a.volatile
                            && a.lo == lo
                            && a.hi == hi
                            && a.scalar_type == first_ty
                    });
                let comp_ty = if all_same_scalar {
                    first_ty
                } else {
                    let eff_align = if lo == 0 {
                        slot_align
                    } else {
                        slot_align.min(1u64 << lo.trailing_zeros())
                    };
                    Type::object(bytes, eff_align.trailing_zeros())
                };
                let new_slot = self.c.body.slots.len() as SlotId;
                vector::push(
                    &mut self.c.body.slots,
                    Slot {
                        name: 0,
                        kind: SlotKind::Aggregate,
                        index: 0,
                        reserved: 0,
                        r#type: comp_ty,
                    },
                )?;
                vector::push(
                    &mut comps,
                    Component {
                        lo,
                        hi,
                        slot: new_slot,
                    },
                )?;
            }
            states[s].components = comps;
            any = true;
        }
        Ok(any)
    }

    fn rewrite_large_slot_accesses(
        &mut self,
        derived: &[SlotId],
        states: &[LargeSlotState],
    ) -> Result<(), BadAlloc> {
        for bi in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[bi];
            let mut prev = kNoId;
            let mut i = self.c.body.blocks[block as usize].first;
            while i != kNoId {
                let inst = self.c.body.instructions[i as usize];
                let next = inst.next;
                match inst.op {
                    Opcode::Load | Opcode::ZeroInit => {
                        if let Some((new_val, _)) = self.remap_large_operand(
                            block,
                            prev,
                            inst.ops[0],
                            inst.location,
                            derived,
                            states,
                        )? {
                            self.c.body.instructions[i as usize].ops[0] = new_val;
                        }
                    }
                    Opcode::Store => {
                        if let Some((new_val, _)) = self.remap_large_operand(
                            block,
                            prev,
                            inst.ops[1],
                            inst.location,
                            derived,
                            states,
                        )? {
                            self.c.body.instructions[i as usize].ops[1] = new_val;
                        }
                    }
                    Opcode::CopyObject => {
                        if let Some((new_val, new_prev)) = self.remap_large_operand(
                            block,
                            prev,
                            inst.ops[0],
                            inst.location,
                            derived,
                            states,
                        )? {
                            prev = new_prev;
                            self.c.body.instructions[i as usize].ops[0] = new_val;
                        }
                        if let Some((new_val, _)) = self.remap_large_operand(
                            block,
                            prev,
                            inst.ops[1],
                            inst.location,
                            derived,
                            states,
                        )? {
                            self.c.body.instructions[i as usize].ops[1] = new_val;
                        }
                    }
                    _ => {}
                }
                prev = i;
                i = next;
            }
        }
        Ok(())
    }

    fn remap_large_operand(
        &mut self,
        block: BlockId,
        mut prev: InstId,
        operand: Value,
        location: u32,
        derived: &[SlotId],
        states: &[LargeSlotState],
    ) -> Result<Option<(Value, InstId)>, BadAlloc> {
        let slot = slot_of(operand, derived);
        if slot == kNoId || (slot as usize) >= states.len() || !states[slot as usize].eligible {
            return Ok(None);
        }
        let r = rooted(&self.c.body, operand).unwrap();
        let off = r.offset as u64;
        let comps = &states[slot as usize].components;
        let idx = comps.partition_point(|c| c.hi <= off);
        let comp = comps[idx];
        let rel = off - comp.lo;
        if rel == 0 {
            return Ok(Some((Value::slot(comp.slot), prev)));
        }
        let body = &mut *self.c.body;
        let ptr_ty = body.pointer_type();
        let mut addr = make_instruction(Opcode::Addr, ptr_ty);
        addr.ops[0] = Value::slot(comp.slot);
        addr.location = location;
        let addr_id = append_instruction(body, addr)?;
        let addr_temp = append_temp(body, ptr_ty, addr_id)?;
        body.instructions[addr_id as usize].result = addr_temp;
        insert_after(body, block, prev, addr_id);
        prev = addr_id;

        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.sub = super::super::ir_symbol_model_h::IPK_FIELD.0;
        index.set_index_bounds(part_bounds(body));
        index.ops[0] = Value::temp(addr_temp);
        index.ops[1] = integer_value(body, integer_literal(rel as i64))?;
        index.location = location;
        let idx_id = append_instruction(body, index)?;
        let idx_temp = append_temp(body, ptr_ty, idx_id)?;
        body.instructions[idx_id as usize].result = idx_temp;
        insert_after(body, block, prev, idx_id);
        prev = idx_id;

        Ok(Some((Value::temp(idx_temp), prev)))
    }
}
