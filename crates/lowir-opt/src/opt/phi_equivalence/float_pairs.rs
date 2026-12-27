//! Two floats that are read or written as one word.
//!
//! The halves of such a word pass through general registers and shifts on their
//! way from or to memory. Each float can have a load or a store of its own.

use super::packed::producer_inst;
use super::*;

const HALF: TypeKind = TypeKind::U32;
const FLOAT: TypeKind = TypeKind::F32;

/// The parts of a loaded word that a temporary can be.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    None,
    Word,
    /// The upper half, moved down in a whole word.
    Upper,
    Low,
    High,
}

/// What each temporary is of which load.
struct Loads {
    of: Vec<(Part, u32)>,
    loads: Vec<InstId>,
    whole: Vec<bool>,
}

fn is_word_access(inst: &Instruction, op: Opcode, address: Value) -> bool {
    inst.op == op
        && inst.r#type.kind() == TypeKind::I64
        && inst.flags & IF_VOLATILE.0 == 0
        && address.is(ValueKind::Temp)
}

fn is_literal(body: &FunctionBody, v: Value, bits: u64) -> bool {
    v.is(ValueKind::Integer) && body.literals[v.index as usize].low == bits
}

fn for_each(
    body: &FunctionBody,
    mut f: impl FnMut(BlockId, InstId, &Instruction) -> Result<(), BadAlloc>,
) -> Result<(), BadAlloc> {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            f(b, i, inst)?;
            i = inst.next;
        }
    }
    Ok(())
}

fn to_half(inst: &Instruction) -> bool {
    inst.op == Opcode::Convert
        && ConvertOp(inst.sub) == ConvertOp::Trunc
        && inst.r#type.kind() == HALF
}

/// Loads of a word whose halves are floats and nothing else.
fn float_loads(body: &FunctionBody) -> Result<Loads, BadAlloc> {
    let mut found = Loads {
        of: Vec::new(),
        loads: Vec::new(),
        whole: Vec::new(),
    };
    let mut floats = false;
    for_each(body, |_, i, inst| {
        floats |= inst.op == Opcode::Copy
            && inst.r#type.kind() == FLOAT
            && inst.ops[0].is(ValueKind::Temp)
            && body.temps[inst.ops[0].index as usize].r#type.kind() == HALF;
        if is_word_access(inst, Opcode::Load, inst.ops[0]) {
            vector::push(&mut found.loads, i)?;
        }
        Ok(())
    })?;
    if !floats || found.loads.is_empty() {
        found.loads.clear();
        return Ok(found);
    }
    vector::assign(&mut found.of, body.temps.len(), (Part::None, 0))?;
    vector::assign(&mut found.whole, found.loads.len(), false)?;
    for (at, &id) in found.loads.iter().enumerate() {
        let result = body.instructions[id as usize].result;
        found.of[result as usize] = (Part::Word, at as u32);
    }
    // The second time finds the halves of the upper parts of the first.
    for _ in 0..2 {
        for_each(body, |_, _, inst| {
            if inst.result == kNoId || !inst.ops[0].is(ValueKind::Temp) {
                return Ok(());
            }
            let (from, at) = found.of[inst.ops[0].index as usize];
            let part = match from {
                Part::Word if to_half(inst) => Part::Low,
                Part::Upper if to_half(inst) => Part::High,
                Part::Word
                    if inst.op == Opcode::Binary
                        && BinaryOp(inst.sub) == BinaryOp::UShr
                        && is_literal(body, inst.ops[1], 32) =>
                {
                    Part::Upper
                }
                _ => return Ok(()),
            };
            found.of[inst.result as usize] = (part, at);
            Ok(())
        })?;
    }
    for_each(body, |_, _, inst| {
        let to = if inst.result == kNoId {
            Part::None
        } else {
            found.of[inst.result as usize].0
        };
        for_each_operand_const(body, inst, |v| {
            if v.is(ValueKind::Temp) {
                let (from, at) = found.of[v.index as usize];
                let cut = match from {
                    Part::None => true,
                    Part::Word => matches!(to, Part::Low | Part::Upper),
                    Part::Upper => to == Part::High,
                    Part::Low | Part::High => {
                        inst.op == Opcode::Copy && inst.r#type.kind() == FLOAT
                    }
                };
                found.whole[at as usize] |= !cut;
            }
            Ok(())
        })
    })?;
    Ok(found)
}

/// Adds an instruction behind `prev`, which then is the new one.
fn add(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    inst: Instruction,
    ty: Option<Type>,
) -> Result<Value, BadAlloc> {
    let id = append_instruction(body, inst)?;
    let result = match ty {
        Some(ty) => append_temp(body, ty, id)?,
        None => kNoId,
    };
    body.instructions[id as usize].result = result;
    insert_after(body, block, *prev, id);
    *prev = id;
    Ok(Value::temp(result))
}

fn upper_address(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    access: &Instruction,
    address: Value,
) -> Result<Value, BadAlloc> {
    let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
    index.location = access.location;
    index.ops[0] = address;
    index.ops[1] = integer_value(body, Literal { low: 4, high: 0 })?;
    let ty = body.temps[address.index as usize].r#type;
    add(body, block, prev, index, Some(ty))
}

fn split_loads(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let found = float_loads(body)?;
    if found.loads.is_empty() || found.whole.iter().all(|&whole| whole) {
        return Ok(false);
    }
    let mut halves = Vec::new();
    vector::assign(&mut halves, found.loads.len(), [Value::none(); 2])?;
    let mut changed = false;
    for at in 0..body.layout.len() {
        let block = body.layout[at];
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let load = body.instructions[i as usize];
            let next = load.next;
            if load.result != kNoId
                && (load.result as usize) < found.of.len()
                && let (Part::Word, at) = found.of[load.result as usize]
                && !found.whole[at as usize]
            {
                let mut prev = i;
                let upper = upper_address(body, block, &mut prev, &load, load.ops[0])?;
                for (half, address) in halves[at as usize].iter_mut().zip([load.ops[0], upper]) {
                    let mut part = make_instruction(Opcode::Load, Type::scalar(FLOAT));
                    part.location = load.location;
                    part.ops[0] = address;
                    *half = add(body, block, &mut prev, part, Some(Type::scalar(FLOAT)))?;
                }
                changed = true;
            }
            i = next;
        }
    }
    for at in 0..body.layout.len() {
        let mut i = body.blocks[body.layout[at] as usize].first;
        while i != kNoId {
            let inst = &mut body.instructions[i as usize];
            if inst.op == Opcode::Copy
                && inst.ops[0].is(ValueKind::Temp)
                && let Some(&(part, at)) = found.of.get(inst.ops[0].index as usize)
                && matches!(part, Part::Low | Part::High)
                && !found.whole[at as usize]
            {
                inst.ops[0] = halves[at as usize][usize::from(part == Part::High)];
            }
            i = inst.next;
        }
    }
    Ok(changed)
}

/// The half that is made a word here, as a float if it was one.
fn stored_half(body: &FunctionBody, v: Value) -> Option<(Value, TypeKind)> {
    let wide = producer_inst(body, v)?;
    if wide.op != Opcode::Convert
        || ConvertOp(wide.sub) != ConvertOp::ZExt
        || convert_source_type(wide).kind() != HALF
        || !wide.ops[0].is(ValueKind::Temp)
    {
        return None;
    }
    let half = wide.ops[0];
    match producer_inst(body, half) {
        Some(copy)
            if copy.op == Opcode::Copy
                && copy.ops[0].is(ValueKind::Temp)
                && body.temps[copy.ops[0].index as usize].r#type.kind() == FLOAT =>
        {
            Some((copy.ops[0], FLOAT))
        }
        _ => Some((half, HALF)),
    }
}

fn stored_pair(body: &FunctionBody, v: Value) -> Option<[(Value, TypeKind); 2]> {
    let pair = producer_inst(body, v)?;
    if pair.op != Opcode::Binary || BinaryOp(pair.sub) != BinaryOp::Or {
        return None;
    }
    let upper = |v: Value| {
        let shift = producer_inst(body, v)?;
        (shift.op == Opcode::Binary
            && BinaryOp(shift.sub) == BinaryOp::Shl
            && is_literal(body, shift.ops[1], 32))
        .then_some(shift.ops[0])
    };
    let [one, other] = [pair.ops[0], pair.ops[1]];
    let (low, high) = match upper(other) {
        Some(high) => (one, high),
        None => (other, upper(one)?),
    };
    let pair = [stored_half(body, low)?, stored_half(body, high)?];
    pair.iter().any(|half| half.1 == FLOAT).then_some(pair)
}

fn split_stores(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let mut stores = Vec::new();
    for_each(body, |b, i, inst| {
        if is_word_access(inst, Opcode::Store, inst.ops[1])
            && stored_pair(body, inst.ops[0]).is_some()
        {
            vector::push(&mut stores, (b, i))?;
        }
        Ok(())
    })?;
    if stores.is_empty() {
        return Ok(false);
    }
    let mut uses = Vec::new();
    count_uses(body, &mut uses)?;
    let mut changed = false;
    for (block, id) in stores {
        let store = body.instructions[id as usize];
        // Another reader needs the word in any case.
        if uses[store.ops[0].index as usize] != 1 {
            continue;
        }
        let Some([low, high]) = stored_pair(body, store.ops[0]) else {
            continue;
        };
        let mut prev = id;
        let upper = upper_address(body, block, &mut prev, &store, store.ops[1])?;
        let mut part = make_instruction(Opcode::Store, Type::scalar(high.1));
        part.location = store.location;
        part.ops[0] = high.0;
        part.ops[1] = upper;
        add(body, block, &mut prev, part, None)?;
        let first = &mut body.instructions[id as usize];
        first.r#type = Type::scalar(low.1);
        first.ops[0] = low.0;
        first.flags &= !IF_TYPED.0;
        changed = true;
    }
    Ok(changed)
}

pub(super) fn split_float_pairs(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let loads = split_loads(body)?;
    Ok(split_stores(body)? || loads)
}
