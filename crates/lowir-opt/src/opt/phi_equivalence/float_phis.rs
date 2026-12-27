//! Joins that carry the bits of floats in an integer.
//!
//! A pair of floats is returned in one word, so its halves are integers. Once
//! the word is split, a loop copies each half to a float for its arithmetic and
//! back for the next round, though the phi could be a float.

use super::packed::{arms, producer_inst};
use super::*;

/// The float type with the size of an integer.
fn float_twin(ty: Type) -> Option<Type> {
    match ty.kind() {
        TypeKind::I32 | TypeKind::U32 => Some(Type::scalar(TypeKind::F32)),
        TypeKind::I64 => Some(Type::scalar(TypeKind::F64)),
        _ => None,
    }
}

/// The float whose bits `v` is.
fn float_behind(body: &FunctionBody, v: Value, float: Type) -> Option<Value> {
    let copy = producer_inst(body, v)?;
    let source = copy.ops[0];
    (copy.op == Opcode::Copy
        && source.is(ValueKind::Temp)
        && body.temps[source.index as usize].r#type == float)
        .then_some(source)
}

struct Join {
    phi: InstId,
    float: Type,
    /// Something needs the integer, or gives one that was no float.
    integer: bool,
    /// The copies between the two types that a float saves.
    copies: u32,
}

/// The phis of a size that a float has, and the place of each by its result.
fn joins(body: &FunctionBody) -> Result<(Vec<Join>, Vec<u32>), BadAlloc> {
    let mut joins = Vec::new();
    let mut join_of = Vec::new();
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = &body.instructions[i as usize];
            if let Some(float) = float_twin(phi.r#type) {
                if join_of.is_empty() {
                    vector::assign(&mut join_of, body.temps.len(), kNoId)?;
                }
                join_of[phi.result as usize] = joins.len() as u32;
                let join = Join {
                    phi: i,
                    float,
                    integer: false,
                    copies: 0,
                };
                vector::push(&mut joins, join)?;
            }
            i = phi.next;
        }
    }
    Ok((joins, join_of))
}

/// Makes such phis floats. Phis that take each other change together.
pub(super) fn retype_float_phis(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let (mut joins, join_of) = joins(body)?;
    if joins.is_empty() {
        return Ok(false);
    }
    let join_at = |v: Value| {
        let at = if v.is(ValueKind::Temp) {
            join_of[v.index as usize]
        } else {
            kNoId
        };
        (at != kNoId).then_some(at as usize)
    };
    // A phi and one that it takes.
    let mut taken: Vec<(usize, usize)> = Vec::new();
    for at in 0..joins.len() {
        let float = joins[at].float;
        for v in arms(body, &body.instructions[joins[at].phi as usize]) {
            if let Some(other) = join_at(v).filter(|&other| joins[other].float == float) {
                vector::push(&mut taken, (at, other))?;
            } else if float_behind(body, v, float).is_some() {
                joins[at].copies += 1;
            } else if !v.is(ValueKind::Integer) {
                joins[at].integer = true;
            }
        }
    }
    if joins.iter().all(|join| join.integer) {
        return Ok(false);
    }
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let phi = inst.op == Opcode::Phi && join_at(Value::temp(inst.result)).is_some();
            if !phi {
                for_each_operand_const(body, inst, |&v| {
                    if let Some(at) = join_at(v) {
                        let join = &mut joins[at];
                        if inst.op == Opcode::Copy && inst.r#type == join.float {
                            join.copies += 1;
                        } else {
                            join.integer = true;
                        }
                    }
                    Ok::<_, BadAlloc>(())
                })?;
            }
            i = inst.next;
        }
    }
    let mut again = true;
    while again {
        again = false;
        for &(one, other) in &taken {
            let (integer, copies) = (
                joins[one].integer || joins[other].integer,
                joins[one].copies.max(joins[other].copies),
            );
            for at in [one, other] {
                again |= joins[at].integer != integer || joins[at].copies != copies;
                joins[at].integer = integer;
                joins[at].copies = copies;
            }
        }
    }
    let mut changed = false;
    for join in joins
        .iter()
        .filter(|join| !join.integer && join.copies != 0)
    {
        let phi = &mut body.instructions[join.phi as usize];
        phi.r#type = join.float;
        let (result, first, count) = (phi.result, phi.extra_first, phi.extra_count & !1);
        body.temps[result as usize].r#type = join.float;
        for at in (first + 1..first + count).step_by(2) {
            let v = body.operands[at as usize];
            let float = if v.is(ValueKind::Integer) {
                let bits = body.literals[v.index as usize];
                literal_value(body, ValueKind::Float, join.float.kind(), bits)?
            } else {
                float_behind(body, v, join.float).unwrap_or(v)
            };
            body.operands[at as usize] = float;
        }
        changed = true;
    }
    Ok(changed)
}
