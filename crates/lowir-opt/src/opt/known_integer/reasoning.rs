use super::lowir_instruction_h::Instruction;
use super::{
    lowir_instruction_h::{Literal, Parameter, Value, convert_source_type, kNoId},
    lowir_model_h::is_floating_conversion,
    lowir_program_h::FunctionBody,
    lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, ValueKind, integer_bits},
    scalar_fold_h::{fold_binary, integer_constant, normalize_integer},
};
use crate::compat::{BadAlloc, vector};

fn mask(width: u32) -> u64 {
    if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    }
}

/// What is known of an integer: which of its bits are zero, which are one, and
/// the range that it is in as an unsigned number.
#[derive(Clone, Copy)]
struct Known {
    zero: u64,
    one: u64,
    least: u64,
    most: u64,
}

impl Default for Known {
    fn default() -> Self {
        Self::bits(0, 0)
    }
}

impl Known {
    fn bits(zero: u64, one: u64) -> Self {
        Self {
            zero,
            one,
            least: one,
            most: !zero,
        }
    }

    fn range(least: u64, most: u64) -> Self {
        // All of the range have the bits before the first in which its ends
        // differ.
        let same = !mask(64 - (least ^ most).leading_zeros());
        Self {
            zero: !least & same,
            one: least & same,
            least,
            most,
        }
    }

    /// The numbers from `least` to `most` in `width` bits, if they wrap all or
    /// not at all.
    fn wrapped(least: i128, most: i128, width: u32) -> Self {
        match least >> width == most >> width {
            true => Self::range(least as u64 & mask(width), most as u64 & mask(width)),
            false => Self::default(),
        }
    }

    fn complete(self, width_mask: u64) -> bool {
        ((self.zero | self.one) & width_mask) == width_mask
    }

    /// The same of the low bits.
    fn narrowed(self, width_mask: u64) -> Self {
        let (zero, one) = (self.zero & width_mask, self.one & width_mask);
        let (least, most) = match (self.least ^ self.most) & !width_mask {
            0 => (self.least & width_mask, self.most & width_mask),
            _ => (0, width_mask),
        };
        Self {
            zero,
            one,
            least: least.max(one),
            most: most.min(width_mask & !zero),
        }
    }

    /// The same of a number that is also from `least` to `most`. Code that
    /// never runs may say that there is none.
    fn within(self, least: u64, most: u64) -> Self {
        let (least, most) = (self.least.max(least), self.most.min(most));
        match least <= most {
            true => Self {
                least,
                most,
                ..self
            },
            false => self,
        }
    }

    /// What holds whichever of the two the integer is.
    fn meet(self, other: Self) -> Self {
        Self {
            zero: self.zero & other.zero,
            one: self.one & other.one,
            least: self.least.min(other.least),
            most: self.most.max(other.most),
        }
    }

    /// Whether `n` is another number.
    fn excludes(self, n: u64) -> bool {
        (self.zero & n) | (self.one & !n) != 0 || n < self.least || n > self.most
    }
}

/// A value that a branch on the way tested, in the width that it has, and the
/// unsigned range that it is in since then.
pub type Tested = (u32, (u64, u64));

struct IntegerFacts<'body> {
    body_: &'body FunctionBody,
    /// The function's parameters, for what they say of themselves.
    parameters_: &'body [Parameter],
    /// What holds where the value is read. A phi may have its operands from an
    /// earlier round of a loop, of which that says nothing.
    tested_: &'body [Tested],
    /// The values met so far. Most queries end after a few of them, so a
    /// list is cheaper than a map.
    facts_: Vec<(u32, Known)>,
    /// The first of them that may be read. Those before it rest on `tested_`.
    from_: usize,
    remaining_: u32,
}

impl<'body> IntegerFacts<'body> {
    fn new(
        body: &'body FunctionBody,
        parameters: &'body [Parameter],
        tested: &'body [Tested],
    ) -> Self {
        Self {
            body_: body,
            parameters_: parameters,
            tested_: tested,
            from_: 0,
            facts_: Vec::new(),
            remaining_: 256,
        }
    }

    /// What is known of `value`, read as a `ty`.
    fn get(&mut self, value: Value, ty: Type) -> Result<Known, BadAlloc> {
        let width = integer_bits(ty.kind());
        if width == 0 || width > 64 {
            return Ok(Known::default());
        }
        let mut known = self.all(value)?;
        if value.kind == ValueKind::Temp {
            for &(_, (least, most)) in self.tested_.iter().filter(|t| t.0 == value.index) {
                known = known.within(least, most);
            }
            // Nothing is said about the bits that the value does not have.
            if integer_bits(self.body_.temps[value.index as usize].r#type.kind()) < width {
                known = Known::bits(known.zero, known.one);
            }
        }
        Ok(known.narrowed(mask(width)))
    }

    fn all(&mut self, value: Value) -> Result<Known, BadAlloc> {
        if value.kind == ValueKind::Integer {
            let bits = self.body_.literals[value.index as usize].low;
            return Ok(Known::bits(!bits, bits));
        }
        if value.kind != ValueKind::Temp || self.body_.temps[value.index as usize].def == kNoId {
            let stated = (self.parameters_.get(value.index as usize))
                .filter(|p| value.kind == ValueKind::Temp && p.metadata.below != 0);
            return Ok(
                stated.map_or_else(Known::default, |p| Known::range(0, p.metadata.below - 1))
            );
        }
        let temp = &self.body_.temps[value.index as usize];
        let inst = &self.body_.instructions[temp.def as usize];
        if let Some(limit) = inst.limit() {
            return Ok(Known::range(0, limit - 1));
        }
        if !matches!(
            inst.op,
            Opcode::Compare
                | Opcode::Const
                | Opcode::Copy
                | Opcode::Phi
                | Opcode::Select
                | Opcode::Binary
                | Opcode::Convert
        ) {
            return Ok(Known::default());
        }
        let known = self.facts_[self.from_..].iter();
        if let Some(&(_, existing)) = known.rev().find(|fact| fact.0 == value.index) {
            return Ok(existing);
        }
        let width = integer_bits(temp.r#type.kind());
        if self.remaining_ == 0 || width == 0 || width > 64 {
            return Ok(Known::default());
        }
        self.remaining_ -= 1;
        let outside = (self.tested_, self.from_);
        if inst.op == Opcode::Phi && !self.tested_.is_empty() {
            (self.tested_, self.from_) = (&[], self.facts_.len());
        }
        // A cycle through this value reads that nothing is known about it.
        let at = self.facts_.len();
        vector::push(&mut self.facts_, (value.index, Known::default()))?;
        let result = self.infer_instruction(inst, width)?.narrowed(mask(width));
        self.facts_[at].1 = result;
        (self.tested_, self.from_) = outside;
        Ok(result)
    }

    fn binary(&mut self, inst: &Instruction, width: u32) -> Result<Known, BadAlloc> {
        let a = self.get(inst.ops[0], inst.r#type)?;
        let b = self.get(inst.ops[1], inst.r#type)?;
        let op = BinaryOp(inst.sub);
        let width_mask = mask(width);
        if a.complete(width_mask) && b.complete(width_mask) {
            let lhs = integer_constant(
                inst.r#type,
                Literal {
                    low: a.one,
                    high: 0,
                },
            );
            let rhs = integer_constant(
                inst.r#type,
                Literal {
                    low: b.one,
                    high: 0,
                },
            );
            let mut result = lhs;
            if fold_binary(op, inst.r#type, &lhs, &rhs, &mut result)? {
                return Ok(Known::bits(!result.bits.low, result.bits.low));
            }
        }
        let by = b.one;
        let shifts = b.complete(width_mask) && by < u64::from(width);
        let ends = |n: u64| i128::from(n);
        // Signed operands that are not negative divide as unsigned ones do.
        let sign = 1u64 << (width - 1);
        let natural = (a.most | b.most) & sign == 0;
        Ok(match op {
            BinaryOp::Add => Known::wrapped(
                ends(a.least) + ends(b.least),
                ends(a.most) + ends(b.most),
                width,
            ),
            BinaryOp::Sub => Known::wrapped(
                ends(a.least) - ends(b.most),
                ends(a.most) - ends(b.least),
                width,
            ),
            BinaryOp::Mul => match a.most.checked_mul(b.most) {
                Some(most) if most <= width_mask => Known::range(a.least * b.least, most),
                _ => Known::default(),
            },
            BinaryOp::UDiv | BinaryOp::Div if b.least > 0 && (op == BinaryOp::UDiv || natural) => {
                Known::range(a.least / b.most, a.most / b.least)
            }
            BinaryOp::UMod | BinaryOp::Mod if b.least > 0 && (op == BinaryOp::UMod || natural) => {
                match a.most < b.least {
                    true => a,
                    false => Known::range(0, a.most.min(b.most - 1)),
                }
            }
            BinaryOp::And => Known {
                most: a.most.min(b.most),
                ..Known::bits(a.zero | b.zero, a.one & b.one)
            },
            BinaryOp::Or => Known {
                least: a.least.max(b.least),
                ..Known::bits(a.zero & b.zero, a.one | b.one)
            },
            BinaryOp::Xor => Known::bits(
                (a.zero & b.zero) | (a.one & b.one),
                (a.zero & b.one) | (a.one & b.zero),
            ),
            BinaryOp::Shl if shifts => {
                let shifted = Known::bits((a.zero << by) | mask(by as u32), a.one << by);
                match a.most <= width_mask >> by {
                    true => Known {
                        least: a.least << by,
                        most: a.most << by,
                        ..shifted
                    },
                    false => shifted,
                }
            }
            BinaryOp::UShr if shifts => Known {
                least: a.least >> by,
                most: a.most >> by,
                ..Known::bits(
                    (a.zero >> by) | (width_mask ^ mask(width - by as u32)),
                    a.one >> by,
                )
            },
            _ => Known::default(),
        })
    }

    fn infer_instruction(&mut self, inst: &Instruction, width: u32) -> Result<Known, BadAlloc> {
        Ok(match inst.op {
            Opcode::Compare => Known::bits(!1, 0),
            Opcode::Const | Opcode::Copy => self.get(inst.ops[0], inst.r#type)?,
            Opcode::Phi => {
                let mut result = Known {
                    zero: u64::MAX,
                    one: u64::MAX,
                    least: u64::MAX,
                    most: 0,
                };
                for offset in (1..inst.extra_count).step_by(2) {
                    if self.remaining_ == 0 {
                        return Ok(Known::default());
                    }
                    self.remaining_ -= 1;
                    result = result.meet(self.get(
                        self.body_.operands[(inst.extra_first + offset) as usize],
                        inst.r#type,
                    )?);
                    if result.zero | result.one | result.least == 0 && result.most >= mask(width) {
                        break;
                    }
                }
                if inst.extra_count == 0 {
                    Known::default()
                } else {
                    result
                }
            }
            Opcode::Select => self
                .get(inst.ops[1], inst.r#type)?
                .meet(self.get(inst.ops[2], inst.r#type)?),
            Opcode::Binary => self.binary(inst, width)?,
            Opcode::Convert => {
                let from = convert_source_type(inst);
                let from_width = integer_bits(from.kind());
                let op = ConvertOp(inst.sub);
                if from_width == 0 || from_width > 64 || is_floating_conversion(op) {
                    return Ok(Known::default());
                }
                let mut bits = self.get(inst.ops[0], from)?;
                let sign = 1u64 << (from_width - 1);
                let upper = !mask(from_width);
                if op == ConvertOp::ZExt || (op == ConvertOp::SExt && (bits.zero & sign) != 0) {
                    bits.zero |= upper;
                }
                if op == ConvertOp::SExt && (bits.one & sign) != 0 {
                    bits.one |= upper;
                }
                match bits.zero & upper {
                    0 if from_width < 64 => Known::bits(bits.zero, bits.one),
                    _ => bits,
                }
            }
            _ => Known::default(),
        })
    }
}

pub fn known_integer(
    body: &FunctionBody,
    parameters: &[Parameter],
    value: Value,
    ty: Type,
    result: &mut Literal,
) -> Result<bool, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(false);
    }
    let bits = IntegerFacts::new(body, parameters, &[]).get(value, ty)?;
    if !bits.complete(mask(width)) {
        return Ok(false);
    }
    *result = normalize_integer(
        ty,
        Literal {
            low: bits.one,
            high: 0,
        },
    );
    Ok(true)
}

/// The least and the greatest that `value` can be as an unsigned number, if
/// that says anything.
pub fn unsigned_range(
    body: &FunctionBody,
    parameters: &[Parameter],
    value: Value,
    ty: Type,
    tested: &[Tested],
) -> Result<Option<(u64, u64)>, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(None);
    }
    let known = IntegerFacts::new(body, parameters, tested).get(value, ty)?;
    let range = (known.least, known.most);
    Ok((range != (0, mask(width))).then_some(range))
}

pub fn known_integer_differs(
    body: &FunctionBody,
    parameters: &[Parameter],
    value: Value,
    ty: Type,
    literal: Literal,
) -> Result<bool, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(false);
    }
    let known = IntegerFacts::new(body, parameters, &[]).get(value, ty)?;
    Ok(known.excludes(literal.low & mask(width)))
}

pub fn known_integer_compare(
    body: &FunctionBody,
    parameters: &[Parameter],
    value: Value,
    ty: Type,
    (pred, literal): (ComparePredicate, Literal),
    tested: &[Tested],
) -> Result<Option<bool>, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(None);
    }
    let width_mask = mask(width);
    let val = literal.low & width_mask;
    let known = IntegerFacts::new(body, parameters, tested).get(value, ty)?;
    let sign = 1u64 << (width - 1);
    // With its sign bit turned, a signed number is in the order of unsigned
    // ones. A range on one side of zero stays one.
    let (pred, flip) = match pred {
        ComparePredicate::Lt => (ComparePredicate::Ult, sign),
        ComparePredicate::Le => (ComparePredicate::Ule, sign),
        ComparePredicate::Gt => (ComparePredicate::Ugt, sign),
        ComparePredicate::Ge => (ComparePredicate::Uge, sign),
        _ => (pred, 0),
    };
    if (known.least ^ known.most) & flip != 0 {
        return Ok(None);
    }
    let (least, most, limit) = (known.least ^ flip, known.most ^ flip, val ^ flip);
    // What holds of both ends holds of all.
    let ends = |first: bool, last: bool| (first == last).then_some(first);
    Ok(match pred {
        ComparePredicate::Eq | ComparePredicate::Ne => {
            if known.excludes(val) {
                Some(pred == ComparePredicate::Ne)
            } else if known.complete(width_mask) {
                Some(pred == ComparePredicate::Eq)
            } else {
                None
            }
        }
        ComparePredicate::Ult => ends(least < limit, most < limit),
        ComparePredicate::Ule => ends(least <= limit, most <= limit),
        ComparePredicate::Ugt => ends(least > limit, most > limit),
        ComparePredicate::Uge => ends(least >= limit, most >= limit),
        _ => None,
    })
}
