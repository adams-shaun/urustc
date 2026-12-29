//! Two pointers that go through a loop side by side.
//!
//! A loop that moves elements up by one keeps a pointer to the free place and
//! one to the element below. In each round the second becomes the first, so
//! that both need a register and the two swap theirs. The distance between
//! them never changes, and one pointer is enough.

use super::super::loops_cpp::locate_steps;
use super::*;

/// How many pointers of a block are compared with each other.
const POINTERS: usize = 8;

/// Whether every use of `pointer` is an address, to which an instruction adds
/// a distance for free.
fn only_addresses(body: &FunctionBody, pointer: TempId) -> bool {
    let pointer = Value::temp(pointer);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            i = inst.next;
            let address = match inst.op {
                Opcode::Load => inst.ops[0] == pointer,
                Opcode::Store => inst.ops[1] == pointer && inst.ops[0] != pointer,
                Opcode::CopyObject => inst.ops[0] == pointer || inst.ops[1] == pointer,
                Opcode::Index => inst.ops[0] == pointer && inst.ops[1].is(ValueKind::Integer),
                _ => false,
            };
            if address {
                continue;
            }
            let mut other = false;
            let Ok(()) = for_each_operand_const(body, inst, |v| {
                other |= *v == pointer;
                Ok::<(), std::convert::Infallible>(())
            });
            if other {
                return false;
            }
        }
    }
    true
}

/// What `phi` is when the block is entered from `from`.
fn input_from(body: &FunctionBody, phi: &Instruction, from: u32) -> Option<Value> {
    let first = phi.extra_first as usize;
    let row = &body.operands[first..first + phi.extra_count as usize];
    (row.as_chunks::<2>().0.iter()).find_map(|arm| (arm[0].index == from).then_some(arm[1]))
}

/// How far `phi` is above `other`, if that is the same however their block is
/// entered.
fn distance(
    body: &FunctionBody,
    replacements: &[Value],
    phi: &Instruction,
    other: &Instruction,
) -> Option<i64> {
    let first = phi.extra_first as usize;
    let mut known = None;
    for arm in body.operands[first..first + phi.extra_count as usize]
        .as_chunks::<2>()
        .0
    {
        let below = input_from(body, other, arm[0].index)?;
        let at = locate_steps(body, resolve(arm[1], replacements));
        let below = locate_steps(body, resolve(below, replacements));
        if !at.known || !below.known || at.root != below.root {
            return None;
        }
        let distance = at.offset.checked_sub(below.offset)?;
        if *known.get_or_insert(distance) != distance {
            return None;
        }
    }
    known.filter(|&d| d != 0 && i32::try_from(d).is_ok())
}

/// Computes a pointer of `block` that is only used as an address from another
/// one that is always at the same distance.
pub fn pair_pointers(
    c: &mut FunctionContext,
    block: BlockId,
    replacements: &mut [Value],
    uses: &mut [u32],
) -> Result<bool, BadAlloc> {
    let body = &mut *c.body;
    let mut pointers = [kNoId; POINTERS];
    let (mut count, mut last) = (0, kNoId);
    let mut i = body.blocks[block as usize].first;
    while let Some(inst) = body.instructions.get(i as usize) {
        if inst.op != Opcode::Phi {
            break;
        }
        let replaced = !replacements[inst.result as usize].is(ValueKind::None);
        if inst.r#type.is_pointer() && inst.extra_count >= 4 && !replaced && count < POINTERS {
            pointers[count] = i;
            count += 1;
        }
        last = i;
        i = inst.next;
    }
    let mut changed = false;
    for k in 0..count {
        let id = pointers[k];
        let phi = body.instructions[id as usize];
        let base = pointers[..count]
            .iter()
            .enumerate()
            .find_map(|(j, &other)| {
                if j == k || other == kNoId {
                    return None;
                }
                let other = &body.instructions[other as usize];
                let distance = distance(body, replacements, &phi, other)?;
                Some((other.result, distance))
            });
        let Some((base, distance)) = base else {
            continue;
        };
        if !only_addresses(body, phi.result) {
            continue;
        }
        for k in (1..phi.extra_count).step_by(2) {
            let old = resolve(body.operands[(phi.extra_first + k) as usize], replacements);
            if old.is(ValueKind::Temp) && !matches!(uses[old.index as usize], 0 | u32::MAX) {
                uses[old.index as usize] -= 1;
            }
        }
        uses[base as usize] = uses[base as usize].saturating_add(1);
        let distance = Literal {
            low: distance as u64,
            high: 0,
        };
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.ops[0] = Value::temp(base);
        index.ops[1] = crate::compat::cpp_try!(integer_value(body, distance));
        index.location = phi.location;
        index.result = phi.result;
        let mut before = kNoId;
        let mut i = body.blocks[block as usize].first;
        while i != id {
            before = i;
            i = body.instructions[i as usize].next;
        }
        unlink_after(body, block, before, id);
        if last == id {
            last = before;
        }
        body.instructions[id as usize] = index;
        insert_after(body, block, last, id);
        pointers[k] = kNoId;
        changed = true;
    }
    Ok(changed)
}
