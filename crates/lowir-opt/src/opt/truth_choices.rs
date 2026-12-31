//! Choices between truth values, which are 0 or 1.
//!
//! `a || b` is a choice, too: 1 where `a` holds, else `b`. An OR of the two
//! says the same without a test, once both are there.
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::scalar_fold_h::*;

const kNoConstant: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};

fn producer(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return None;
    }
    let def = body.temps.get(v.index as usize)?.def;
    body.instructions.get(def as usize)
}

/// Whether `v` can only be 0 or 1.
pub fn boolean(body: &FunctionBody, v: Value, depth: u32) -> bool {
    let mut c = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if literal_constant(body, v, &mut c) {
        return c.kind == ValueKind::Integer && c.bits.low <= 1 && c.bits.high == 0;
    }
    let Some(def) = producer(body, v) else {
        return false;
    };
    if depth > 3 {
        return false;
    }
    match def.op {
        Opcode::Compare => true,
        Opcode::Load => def.limit().is_some_and(|limit| limit <= 2),
        Opcode::Unary => UnaryOp(def.sub) == UnaryOp::Not,
        Opcode::Copy => def.r#type.is_integer() && boolean(body, def.ops[0], depth + 1),
        Opcode::Binary => {
            if def.r#type.is_integer() && BinaryOp(def.sub) == BinaryOp::And {
                for &op in &def.ops[..2] {
                    if literal_constant(body, op, &mut c)
                        && c.kind == ValueKind::Integer
                        && c.bits.low <= 1
                        && c.bits.high == 0
                    {
                        return true;
                    }
                }
            }
            false
        }
        Opcode::Convert => {
            matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc)
                && boolean(body, def.ops[0], depth.wrapping_add(1))
        }
        Opcode::Phi => {
            let mut k = 1u32;
            while k < def.extra_count {
                let input = body.operands[def.extra_first.wrapping_add(k) as usize];
                if !(input.is(ValueKind::Temp) && input.index == def.result)
                    && !boolean(body, input, depth.wrapping_add(1))
                {
                    return false;
                }
                k = k.wrapping_add(2);
            }
            true
        }
        Opcode::Select => {
            def.r#type.is_integer()
                && boolean(body, def.ops[1], depth + 1)
                && boolean(body, def.ops[2], depth + 1)
        }
        _ => false,
    }
}

/// The values that `v` comes from by steps that keep a truth value or turn it
/// around, `v` first, each with whether `v` is its opposite.
fn truths(body: &FunctionBody, v: Value) -> [(Value, bool); 4] {
    let mut found = [(Value::none(), false); 4];
    let (mut v, mut opposite) = (v, false);
    for step in &mut found {
        *step = (v, opposite);
        let Some(def) = producer(body, v) else {
            break;
        };
        opposite ^= match def.op {
            Opcode::Convert if matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc) => {
                false
            }
            Opcode::Unary if UnaryOp(def.sub) == UnaryOp::Not => true,
            Opcode::Compare if compares_with_zero(body, def) => {
                ComparePredicate(def.sub) == ComparePredicate::Eq
            }
            _ => break,
        };
        v = def.ops[0];
    }
    found
}

fn compares_with_zero(body: &FunctionBody, test: &Instruction) -> bool {
    let mut zero = kNoConstant;
    matches!(
        ComparePredicate(test.sub),
        ComparePredicate::Eq | ComparePredicate::Ne
    ) && test.r#type.is_integer()
        && literal_constant(body, test.ops[1], &mut zero)
        && is_integer(test.r#type, &zero, 0)
}

/// Whether `a` and `b` compare the same numbers for opposite outcomes.
fn opposite_tests(body: &FunctionBody, a: Value, b: Value) -> bool {
    let (Some(a), Some(b)) = (producer(body, a), producer(body, b)) else {
        return false;
    };
    a.op == Opcode::Compare
        && b.op == Opcode::Compare
        && !a.r#type.is_float()
        && a.r#type == b.r#type
        && a.ops[..2] == b.ops[..2]
        && inverted(ComparePredicate(a.sub)) == ComparePredicate(b.sub)
}

/// Whether `v` can only be 0 or 1 by its type or by what makes it.
fn truth(body: &FunctionBody, v: Value) -> bool {
    v.is(ValueKind::Temp)
        && (body.temps[v.index as usize].r#type.kind() == TypeKind::I1 || boolean(body, v, 0))
}

/// The OR or the AND that `choice` is if its condition is one of the truth
/// values that it chooses between, or the opposite of one.
pub fn truth_choice(body: &FunctionBody, choice: &Instruction) -> Option<Instruction> {
    if !choice.r#type.is_integer() || !choice.ops[0].is(ValueKind::Temp) {
        return None;
    }
    let asked = truths(body, choice.ops[0]);
    for arm in [1, 2] {
        let (value, other) = (choice.ops[arm], choice.ops[3 - arm]);
        let common = truths(body, value).into_iter().find_map(|(v, not)| {
            asked.iter().find_map(|&(asked, asked_not)| {
                let turned = v != asked;
                let same = !turned || opposite_tests(body, v, asked);
                (v.is(ValueKind::Temp) && same).then_some((v, not ^ asked_not ^ turned))
            })
        });
        let Some((common, opposite)) = common else {
            continue;
        };
        let truths =
            choice.r#type.kind() == TypeKind::I1 || (truth(body, value) && boolean(body, other, 0));
        if !truths || !truth(body, common) {
            continue;
        }
        // Where this arm is chosen, it is always 1 or always 0.
        let one = (arm == 1) ^ opposite;
        let mut joined = make_instruction(Opcode::Binary, choice.r#type);
        joined.sub = if one { BinaryOp::Or.0 } else { BinaryOp::And.0 };
        joined.ops[0] = value;
        joined.ops[1] = other;
        joined.result = choice.result;
        joined.location = choice.location;
        joined.next = choice.next;
        return Some(joined);
    }
    None
}
