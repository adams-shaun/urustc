//! Tests for the numbers above the greatest signed one, as tests of the sign.
//!
//! No list has more than 2^63 - 1 bytes, so an `Option` of one keeps its other
//! case in the number of elements it has room for: 2^63 means that there is no
//! list. Such a constant needs a register, and some targets take several
//! instructions to build it. But a number of which it is known that it is at
//! most 2^63 has its top bit set only if it is 2^63, and that is what the
//! comparison with zero finds. The equality says more to other passes, so this
//! one comes after them.

use super::function_ir_h::*;
use super::known_integer_h::unsigned_range;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::value_simplify_cpp::own_parameters;
use crate::compat::BadAlloc;

pub static TEST_SIGNS: PassFunction = PassFunction { run: test_signs };

/// The constant `v`, which a register may hold already.
fn literal(body: &FunctionBody, v: Value) -> Option<u64> {
    let held = v
        .is(ValueKind::Temp)
        .then(|| &body.temps[v.index as usize])
        .and_then(|temp| body.instructions.get(temp.def as usize))
        .filter(|inst| inst.op == Opcode::Copy && inst.r#type.is_integer());
    let v = held.map_or(v, |copy| copy.ops[0]);
    v.is(ValueKind::Integer)
        .then(|| body.literals[v.index as usize].low)
}

/// The value that `v` is `op` of with the constant `top`.
fn taken_from(body: &FunctionBody, v: Value, op: &[BinaryOp], top: u64) -> Option<Value> {
    let temp = v
        .is(ValueKind::Temp)
        .then(|| &body.temps[v.index as usize])?;
    let inst = body.instructions.get(temp.def as usize)?;
    let same = inst.op == Opcode::Binary
        && op.contains(&BinaryOp(inst.sub))
        && inst.ops[0].is(ValueKind::Temp)
        && literal(body, inst.ops[1]) == Some(top);
    same.then_some(inst.ops[0])
}

/// What the comparison `inst` asks for.
enum Asked {
    /// Whether the number is below zero, or not.
    Sign(Value, bool),
    /// Whether all bits but the top one are zero, or not.
    Rest(Value),
}

fn asked(context: &FunctionContext, inst: &Instruction) -> Result<Option<Asked>, BadAlloc> {
    let body = &*context.body;
    let width = integer_bits(inst.r#type.kind());
    if !matches!(width, 32 | 64) || !inst.ops[0].is(ValueKind::Temp) {
        return Ok(None);
    }
    let all = u64::MAX >> (64 - width);
    let top = 1u64 << (width - 1);
    let (Some(limit), pred) = (literal(body, inst.ops[1]), ComparePredicate(inst.sub)) else {
        return Ok(None);
    };
    let limit = limit & all;
    let equality = matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne);
    // The number, the greatest one that the test allows for, and the outcome
    // for those with the top bit.
    let (number, most, outcome) = if equality && limit == top {
        if let Some(number) = taken_from(body, inst.ops[0], &[BinaryOp::Or], top) {
            return Ok(Some(Asked::Rest(number)));
        }
        (inst.ops[0], top, pred == ComparePredicate::Eq)
    } else {
        // The first one that is as far above 2^63 as the test asks for.
        let past = match pred {
            ComparePredicate::Uge | ComparePredicate::Ult => limit,
            ComparePredicate::Ugt | ComparePredicate::Ule => limit.wrapping_add(1),
            _ => return Ok(None),
        };
        let from = &[BinaryOp::Sub, BinaryOp::Add, BinaryOp::Xor];
        let Some(number) = taken_from(body, inst.ops[0], from, top) else {
            return Ok(None);
        };
        if past == 0 || past > top {
            return Ok(None);
        }
        let below = matches!(pred, ComparePredicate::Ult | ComparePredicate::Ule);
        (number, top + (past - 1), below)
    };
    let parameters = own_parameters(context.program(), context.symbol);
    let range = unsigned_range(body, parameters, number, inst.r#type, &[])?;
    Ok(range
        .is_some_and(|(_, greatest)| greatest <= most)
        .then_some(Asked::Sign(number, outcome)))
}

fn test_signs(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut changed = false;
    for at in 0..context.body.layout.len() {
        let block = context.body.layout[at];
        let mut before = kNoId;
        let mut id = context.body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &context.body.instructions[id as usize];
            if inst.op != Opcode::Compare {
                (before, id) = (id, inst.next);
                continue;
            }
            let inst = *inst;
            if let Some(asked) = asked(context, &inst)? {
                let zero = Literal { low: 0, high: 0 };
                let zero = integer_value(&mut context.body, zero)?;
                let body = &mut *context.body;
                let (number, pred) = match asked {
                    Asked::Sign(number, true) => (number, ComparePredicate::Lt),
                    Asked::Sign(number, false) => (number, ComparePredicate::Ge),
                    Asked::Rest(number) => {
                        let mut rest = make_instruction(Opcode::Binary, inst.r#type);
                        rest.sub = BinaryOp::Add.0;
                        rest.location = inst.location;
                        rest.ops = [number, number, Value::none()];
                        let doubled = append_instruction(body, rest)?;
                        let result = append_temp(body, inst.r#type, doubled)?;
                        body.instructions[doubled as usize].result = result;
                        insert_after(body, block, before, doubled);
                        (Value::temp(result), ComparePredicate(inst.sub))
                    }
                };
                let test = &mut body.instructions[id as usize];
                test.sub = pred.0;
                test.ops[0] = number;
                test.ops[1] = zero;
                changed = true;
            }
            (before, id) = (id, inst.next);
        }
    }
    Ok(changed)
}
