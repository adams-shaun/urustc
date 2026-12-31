//! Copies between two objects that are both split into fields.
use super::*;

impl AggregateSlots<'_, '_> {
    /// Whether an object is still to be split once both sides of each copy have
    /// the same fields. Objects of a copy with different ones stay whole.
    pub(super) fn compatible_copies(&mut self) -> bool {
        // Float sharing only edits slot types and the separate fact column.
        // The layout and instruction links stay borrowed across those edits.
        let body = self.function.body_mut();
        let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
        let mut changed = true;
        while changed {
            changed = false;
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                loop {
                    let Some(inst) = instructions.get(i as usize) else {
                        assert!(i == kNoId, "invalid instruction link");
                        break;
                    };
                    macro_rules! next_instruction {
                        () => {{
                            i = inst.next;
                            continue;
                        }};
                    }
                    if inst.op != Opcode::CopyObject {
                        next_instruction!();
                    }
                    let mut x = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    let mut y = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    if inst.ops[0].is(ValueKind::Slot) {
                        x = SlotAddress {
                            slot: inst.ops[0].index,
                            offset: 0,
                        };
                    } else if !self.analysis.address_of(inst.ops[0], &mut x) {
                        next_instruction!();
                    }
                    if inst.ops[1].is(ValueKind::Slot) {
                        y = SlotAddress {
                            slot: inst.ops[1].index,
                            offset: 0,
                        };
                    } else if !self.analysis.address_of(inst.ops[1], &mut y) {
                        next_instruction!();
                    }
                    if self.first_field[x.slot as usize] == kNoId
                        || self.first_field[y.slot as usize] == kNoId
                    {
                        next_instruction!();
                    }
                    changed = Self::share_floats(
                        &mut self.analysis.facts,
                        &self.first_field,
                        &mut body.slots,
                        &x,
                        &y,
                        inst.immediate as u64,
                    ) || changed;
                    if x.slot == y.slot
                        || !Self::same_fields(&self.analysis.facts, &x, &y, inst.immediate as u64)
                    {
                        self.first_field[y.slot as usize] = kNoId;
                        self.first_field[x.slot as usize] = kNoId;
                        changed = true;
                    }
                    i = inst.next;
                }
            }
        }
        for &entry in &self.first_field {
            if entry != kNoId {
                return true;
            }
        }
        false
    }
    fn share_floats(
        facts: &mut [SlotFacts],
        first_field: &[u32],
        slots: &mut [Slot],
        x: &SlotAddress,
        y: &SlotAddress,
        bytes: u64,
    ) -> bool {
        let mut changed = false;
        // Index the two original vector identities separately: they may alias.
        // All type demands stay live after each earlier field write.
        for i in 0..facts[x.slot as usize].fields.len() {
            if facts[x.slot as usize].fields[i].offset < x.offset as u64
                || facts[x.slot as usize].fields[i]
                    .offset
                    .wrapping_add(storage_bytes(facts[x.slot as usize].fields[i].r#type))
                    > (x.offset as u64).wrapping_add(bytes)
            {
                continue;
            }
            let at = facts[x.slot as usize].fields[i]
                .offset
                .wrapping_sub(x.offset as u64)
                .wrapping_add(y.offset as u64);
            for k in 0..facts[y.slot as usize].fields.len() {
                if facts[y.slot as usize].fields[k].offset == at
                    && float_twins(
                        facts[x.slot as usize].fields[i].r#type,
                        facts[y.slot as usize].fields[k].r#type,
                    )
                {
                    let integer = if facts[x.slot as usize].fields[i].r#type.is_float() {
                        (y.slot as usize, k)
                    } else {
                        (x.slot as usize, i)
                    };
                    let floating = if facts[x.slot as usize].fields[i].r#type.is_float() {
                        facts[x.slot as usize].fields[i].r#type
                    } else {
                        facts[y.slot as usize].fields[k].r#type
                    };
                    let field = first_field[if facts[x.slot as usize].fields[i].r#type.is_float() {
                        y.slot as usize
                    } else {
                        x.slot as usize
                    }]
                    .wrapping_add(
                        if facts[x.slot as usize].fields[i].r#type.is_float() {
                            k as u32
                        } else {
                            i as u32
                        },
                    );
                    facts[integer.0].fields[integer.1].r#type = floating;
                    slots[field as usize].r#type = floating;
                    changed = true;
                }
            }
        }
        changed
    }
    fn same_fields(facts: &[SlotFacts], x: &SlotAddress, y: &SlotAddress, bytes: u64) -> bool {
        let in_span = |a: &SlotAddress, f: &Field| {
            f.offset >= a.offset as u64
                && f.offset.wrapping_add(storage_bytes(f.r#type))
                    <= (a.offset as u64).wrapping_add(bytes)
        };
        let mut count_x = 0u32;
        let mut count_y = 0u32;
        for f in &facts[x.slot as usize].fields {
            count_x = count_x.wrapping_add(u32::from(in_span(x, f)));
        }
        for f in &facts[y.slot as usize].fields {
            if !in_span(y, f) {
                continue;
            }
            count_y = count_y.wrapping_add(1);
            let at = f
                .offset
                .wrapping_sub(y.offset as u64)
                .wrapping_add(x.offset as u64);
            let mut found = false;
            for g in &facts[x.slot as usize].fields {
                found = found
                    || (g.offset == at
                        && (g.r#type == f.r#type || integer_twins(g.r#type, f.r#type)));
            }
            if !found {
                return false;
            }
        }
        count_x == count_y
    }
}
