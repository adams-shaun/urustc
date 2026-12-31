//! Tests of a field in a word that several paths join.
//!
//! A small result is one word: the tag in some bits, the payload in others. A
//! function that is copied into its caller makes such a word on each path, and
//! the caller takes the tag out of it to learn which path it was.

use super::*;

/// How far up a field is in its word, and the type that it is read as.
pub(super) type Field = (u32, Type);

/// How many operations of a word are looked through.
const DEPTH: u32 = 5;

/// How many bits a value of type `t` has.
fn width(t: Type) -> u32 {
    match t.kind() {
        TypeKind::I1 => 1,
        _ if t.is_integer() => 8 * storage_bytes(t) as u32,
        _ => 0,
    }
}

pub(super) fn producer(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    let made = v.is(ValueKind::Temp) && v.index >= body.parameter_count;
    let def = body.temps.get(v.index as usize)?.def;
    made.then(|| body.instructions.get(def as usize)).flatten()
}

fn count_of(body: &FunctionBody, shift: &Instruction, op: BinaryOp) -> Option<u32> {
    let literal = shift.ops[1].is(ValueKind::Integer);
    if shift.op != Opcode::Binary || BinaryOp(shift.sub) != op || !literal {
        return None;
    }
    let count = body.literals[shift.ops[1].index as usize].low;
    (count < u64::from(width(shift.r#type))).then_some(count as u32)
}

/// The word that `field` was taken out of, and how far up it was there.
fn word_of(body: &FunctionBody, field: Value) -> Option<(Value, u32)> {
    let mut word = field;
    let mut inst = producer(body, field)?;
    if inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc {
        word = inst.ops[0];
        let Some(shift) = producer(body, word) else {
            return Some((word, 0));
        };
        inst = shift;
    }
    match count_of(body, inst, BinaryOp::UShr) {
        Some(count) => Some((inst.ops[0], count)),
        None => (word != field).then_some((word, 0)),
    }
}

/// The `bits` bits at `at` of the value `v` of type `ty`, if they are always
/// the same. A value has zeros above its type.
fn fixed_bits(
    body: &FunctionBody,
    (v, ty): (Value, Type),
    at: u32,
    bits: u32,
    depth: u32,
) -> Option<u64> {
    let whole = width(ty);
    if whole == 0 || bits > 64 {
        return None;
    }
    if at >= whole {
        return Some(0);
    }
    let mask = |n: u32| u128::MAX >> (128 - n);
    if v.is(ValueKind::Integer) {
        let literal = body.literals[v.index as usize];
        let value = (u128::from(literal.high) << 64 | u128::from(literal.low)) & mask(whole);
        return Some((value >> at & mask(bits)) as u64);
    }
    let inst = producer(body, v)?;
    if depth == DEPTH || width(inst.r#type) != whole {
        return None;
    }
    let of = |k: usize, ty: Type, at: u32| fixed_bits(body, (inst.ops[k], ty), at, bits, depth + 1);
    match inst.op {
        Opcode::Binary => match BinaryOp(inst.sub) {
            BinaryOp::Or => Some(of(0, ty, at)? | of(1, ty, at)?),
            BinaryOp::And => match (of(0, ty, at), of(1, ty, at)) {
                (Some(0), _) | (_, Some(0)) => Some(0),
                (a, b) => Some(a? & b?),
            },
            BinaryOp::Shl => {
                let count = count_of(body, inst, BinaryOp::Shl)?;
                match at.checked_sub(count) {
                    None if at + bits <= count => Some(0),
                    Some(at) if at + count + bits <= whole => of(0, ty, at),
                    _ => None,
                }
            }
            BinaryOp::UShr => of(0, ty, at + count_of(body, inst, BinaryOp::UShr)?),
            _ => None,
        },
        Opcode::Convert => match ConvertOp(inst.sub) {
            ConvertOp::ZExt => of(0, convert_source_type(inst), at),
            ConvertOp::Trunc if at + bits <= whole => of(0, convert_source_type(inst), at),
            _ => None,
        },
        Opcode::Select => of(1, ty, at).filter(|&a| of(2, ty, at) == Some(a)),
        _ => None,
    }
}

/// The word that the tested value `x` of `bits` bits was taken out of by the
/// `copied` instructions between the phis and the test, with the instruction
/// that cut its low bits off, or the place and the type of `x` in it.
pub(super) fn tested_word(
    body: &FunctionBody,
    first: InstId,
    (x, bits): (Value, u32),
    copied: u32,
) -> Option<(Value, InstId, Option<Field>)> {
    if !matches!(copied, 1 | 2) {
        return None;
    }
    let cut = (copied == 1)
        .then(|| JumpThreading::word_of_a_tag(body, first, x, bits))
        .flatten();
    let ty = body.temps[x.index as usize].r#type;
    if value_bits(ty) == bits
        && let Some((word, at)) = word_of(body, x)
    {
        return Some((word, cut.map_or(kNoId, |(tag, _)| tag), Some((at, ty))));
    }
    cut.map(|(tag, word)| (word, tag, None))
}

impl JumpThreading<'_, '_> {
    /// Where a test of a tag goes when its block `s` is entered from `p` with
    /// the word `v`, if that is known. The tag is what `narrowed` cuts from the
    /// word or, if it is higher up, `field`.
    pub(super) fn tag_outcome(
        &mut self,
        (p, s): (BlockId, BlockId),
        (v, word): (Value, Type),
        (narrowed, field, bits): (InstId, Option<Field>, u32),
        decide: &impl Fn(ValueSet) -> BlockId,
    ) -> Result<BlockId, BadAlloc> {
        let body = self.body();
        let low = match field {
            Some((at, _)) if at != 0 => None,
            _ => Self::constant_input(body, narrowed, v),
        };
        let fixed = low.or_else(|| {
            let (at, ty) = field?;
            fixed_bits(body, (v, word), at, value_bits(ty), 0)
        });
        if let Some(fixed) = fixed {
            let mut one = ValueSet::default();
            one.add(fixed & ones(bits), fixed & ones(bits));
            return Ok(decide(one));
        }
        match field.and_then(|(at, ty)| self.tested_field((p, s), (v, at), ty)) {
            Some(known) => self.compare_path_outcome(p, s, known, bits, decide),
            None => Ok(kNoId),
        }
    }

    /// A value that some branch on the way over the edge from `p` to `s` tested
    /// and that is the field at `at` of `word`, of the same type as `field`.
    fn tested_field(
        &self,
        (p, s): (BlockId, BlockId),
        (word, at): (Value, u32),
        ty: Type,
    ) -> Option<Value> {
        let body = self.body();
        let cfg = &self.c.cfg;
        let tested = |from: BlockId, to: BlockId| {
            let (condition, _) = Self::edge_condition(body, from, to)?;
            let test = producer(body, condition)?;
            let field = test.ops[0];
            let same = test.op == Opcode::Compare
                && test.r#type == ty
                && word_of(body, field) == Some((word, at));
            same.then_some(field)
        };
        if let Some(field) = tested(p, s) {
            return Some(field);
        }
        let mut block = p;
        for _ in 0..kDominatorFactDepth {
            if let &[from] = cfg.pred.row_slice(block)
                && let Some(field) = tested(from, block)
            {
                return Some(field);
            }
            let above = cfg.idom[block as usize];
            if above == block || above == kNoId {
                break;
            }
            block = above;
        }
        None
    }
}
