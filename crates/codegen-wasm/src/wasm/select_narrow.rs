//! Integers of 64 bits in locals of 32 bits.
//!
//! A comparison is an `i64` in LowIR and an `i32` in Wasm, where branches and
//! selections test one as well. Lengths and indexes are often extended, or
//! the upper half of a pair. A value whose upper half is always zero gets a
//! local of 32 bits, and a use that needs all of it extends it. Where
//! addresses have 64 bits only truth values do: a use as an index would pay.

use super::{
    lowir_instruction_h::{Instruction, Value},
    lowir_records_h::convert_source_type,
    lowir_types_h::{
        BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, ValueKind, integer_bits,
    },
    wasm_mir_h::{Error, Op, ValueType},
    wasm_selector_h::Selector,
};

/// What is known of the upper bits of an integer of 64 bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Width {
    #[default]
    Any,
    /// The upper half is zero.
    Half,
    /// It is zero or one.
    Truth,
}

/// The operations whose result has no bit that is in neither operand.
fn bitwise(op: BinaryOp) -> Option<Op> {
    Some(match op {
        BinaryOp::And => Op::I32And,
        BinaryOp::Or => Op::I32Or,
        BinaryOp::Xor => Op::I32Xor,
        _ => return None,
    })
}

impl Selector<'_> {
    /// Whether `value` is in a local of 32 bits.
    pub(super) fn narrow(&self, value: Value) -> bool {
        value.is(ValueKind::Temp) && self.widths_[value.index as usize] != Width::Any
    }

    pub(super) fn truth(&self, value: Value) -> bool {
        self.width(value) == Width::Truth
    }

    fn width(&self, value: Value) -> Width {
        if value.is(ValueKind::Temp) {
            return self.widths_[value.index as usize];
        }
        if !value.is(ValueKind::Integer) {
            return Width::Any;
        }
        match self.body_.literals[value.index as usize].low {
            0 | 1 => Width::Truth,
            0..=0xffff_ffff => Width::Half,
            _ => Width::Any,
        }
    }

    fn count(&self, inst: &Instruction) -> Option<u64> {
        let by = inst.ops[1];
        (by.is(ValueKind::Integer)).then(|| self.body_.literals[by.index as usize].low)
    }

    /// The width of value `temp`. Those of its operands are known if they
    /// come before it.
    pub(super) fn found_width(&self, temp: usize) -> Width {
        let temp = &self.body_.temps[temp];
        let Some(def) = self.body_.instructions.get(temp.def as usize) else {
            return Width::Any;
        };
        if temp.r#type.kind() != TypeKind::I64 {
            return Width::Any;
        }
        let width = match def.op {
            Opcode::Compare | Opcode::FenvCompare | Opcode::FenvCompareSignal => Width::Truth,
            Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
                match integer_bits(convert_source_type(def).kind()) {
                    1 => Width::Truth,
                    2..=32 => Width::Half,
                    _ => Width::Any,
                }
            }
            Opcode::Binary => {
                let [one, other] = [def.ops[0], def.ops[1]].map(|operand| self.width(operand));
                match BinaryOp(def.sub) {
                    BinaryOp::And => one.max(other),
                    BinaryOp::Or | BinaryOp::Xor => one.min(other),
                    BinaryOp::UShr => match self.count(def) {
                        Some(32..=63) => Width::Half,
                        Some(0..=31) => one.min(Width::Half),
                        _ => Width::Any,
                    },
                    _ => Width::Any,
                }
            }
            _ => Width::Any,
        };
        if width == Width::Half && self.module_.address_type != ValueType::I32 {
            return Width::Any;
        }
        width
    }

    /// Puts the lower half of an `i64` operand on the stack.
    fn lower_half(&mut self, operand: Value) -> Result<(), Error> {
        if self.separate_half(operand, false)? {
            return Ok(());
        }
        self.value(operand, Type::scalar(TypeKind::I64))?;
        self.out_.emit(Op::I32WrapI64, &[])?;
        Ok(())
    }

    /// An operation whose result is narrow, in 32 bits.
    pub(super) fn narrow_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        if let Some(op) = bitwise(BinaryOp(inst.sub)) {
            self.lower_half(inst.ops[0])?;
            self.lower_half(inst.ops[1])?;
            self.out_.emit(op, &[])?;
            return Ok(());
        }
        let mut count = self.count(inst).unwrap_or(0);
        if count < 32 {
            self.lower_half(inst.ops[0])?;
        } else {
            if !self.separate_half(inst.ops[0], true)? {
                self.value(inst.ops[0], Type::scalar(TypeKind::I64))?;
                self.out_.emit(Op::I64Const, &[count])?;
                self.out_.emit(Op::I64ShrU, &[])?;
                self.out_.emit(Op::I32WrapI64, &[])?;
                return Ok(());
            }
            count -= 32;
        }
        if count != 0 {
            self.out_.emit(Op::I32Const, &[count])?;
            self.out_.emit(Op::I32ShrU, &[])?;
        }
        Ok(())
    }

    /// The comparison of two `i64` whose upper halves are zero as one of
    /// their lower halves: their type, and the predicate without the signs.
    pub(super) fn narrow_comparison(
        &self,
        inst: &Instruction,
        predicate: ComparePredicate,
    ) -> Option<(Type, ComparePredicate)> {
        let both = self.width(inst.ops[0]).min(self.width(inst.ops[1]));
        let known = inst.ops[..2].iter().any(|&operand| self.narrow(operand));
        (both != Width::Any && known).then(|| {
            let predicate = match predicate {
                ComparePredicate::Lt => ComparePredicate::Ult,
                ComparePredicate::Le => ComparePredicate::Ule,
                ComparePredicate::Gt => ComparePredicate::Ugt,
                ComparePredicate::Ge => ComparePredicate::Uge,
                other => other,
            };
            (Type::scalar(TypeKind::U32), predicate)
        })
    }

    /// Extends the comparison on the stack if its local has 64 bits.
    pub(super) fn made_truth(&mut self, inst: &Instruction) -> Result<(), Error> {
        if !self.narrow(Value::temp(inst.result)) {
            self.out_.emit(Op::I64ExtendI32U, &[])?;
        }
        Ok(())
    }
}
