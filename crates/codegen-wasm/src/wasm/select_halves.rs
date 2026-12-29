//! Integers of 64 bits that cross calls as two words.
//!
//! An aggregate of two words is one `i64` in LowIR, and its parameter states
//! the shape `u32x2`. Each half has a parameter in Wasm. Most of them were
//! put together just before the call and are taken apart right behind it, so
//! the halves are passed on without the whole.

use super::{
    lowir_instruction_h::Value,
    lowir_records_h::convert_source_type,
    lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind},
    wasm_abi_h::Passing,
    wasm_mir_h::{Error, Op},
    wasm_selector_h::Selector,
};
use crate::compat::BadAlloc;

/// Where 32 bits of a wider value can be read on their own.
#[derive(Clone, Copy)]
enum Half {
    /// A local of the function: half of a parameter.
    Local(u32),
    /// A value of 32 bits and its type.
    Value(Value, Type),
    Constant(u32),
}

/// How many instructions are looked through for a half.
const DEPTH: u32 = 4;

impl Selector<'_> {
    /// The lower or the upper half of `whole`, if it was never part of one.
    fn half(&self, whole: Value, upper: bool, depth: u32) -> Option<Half> {
        if whole.is(ValueKind::Integer) {
            let bits = self.body_.literals[whole.index as usize].low;
            return Some(Half::Constant((bits >> (32 * u32::from(upper))) as u32));
        }
        if !whole.is(ValueKind::Temp) || depth == 0 {
            return None;
        }
        if whole.index < self.body_.parameter_count {
            let halves = self.boundary_.parameters[whole.index as usize].passing == Passing::Halves;
            let first = self.incoming_[whole.index as usize];
            return halves.then(|| Half::Local(first + u32::from(upper)));
        }
        let temp = &self.body_.temps[whole.index as usize];
        let def = self.body_.instructions.get(temp.def as usize)?;
        if def.op == Opcode::Convert && ConvertOp(def.sub) == ConvertOp::ZExt {
            let from = convert_source_type(def);
            match from.kind() {
                _ if upper => return Some(Half::Constant(0)),
                // A slot may have another value by now.
                TypeKind::I32 | TypeKind::U32 if !def.ops[0].is(ValueKind::Slot) => {
                    return Some(Half::Value(def.ops[0], from));
                }
                _ => {}
            }
        }
        if self.narrow(whole) {
            let local = self.locals_[whole.index as usize];
            return Some(if upper {
                Half::Constant(0)
            } else {
                Half::Local(local)
            });
        }
        if def.op != Opcode::Binary || def.r#type.kind() != TypeKind::I64 {
            return None;
        }
        let by_a_half = def.ops[1].is(ValueKind::Integer)
            && self.body_.literals[def.ops[1].index as usize].low == 32;
        match BinaryOp(def.sub) {
            BinaryOp::Or => {
                let one = self.half(def.ops[0], upper, depth - 1)?;
                let other = self.half(def.ops[1], upper, depth - 1)?;
                match (one, other) {
                    (Half::Constant(0), half) | (half, Half::Constant(0)) => Some(half),
                    _ => None,
                }
            }
            BinaryOp::Shl if by_a_half && upper => self.half(def.ops[0], false, depth - 1),
            BinaryOp::UShr if by_a_half && !upper => self.half(def.ops[0], true, depth - 1),
            BinaryOp::Shl | BinaryOp::UShr if by_a_half => Some(Half::Constant(0)),
            _ => None,
        }
    }

    /// Puts a half of `whole` on the stack if that needs no whole. False if
    /// it does.
    pub(super) fn separate_half(&mut self, whole: Value, upper: bool) -> Result<bool, Error> {
        match self.half(whole, upper, DEPTH) {
            None => return Ok(false),
            Some(Half::Local(local)) => self.out_.emit(Op::LocalGet, &[local.into()])?,
            Some(Half::Constant(bits)) => {
                self.out_
                    .emit(Op::I32Const, &[i64::from(bits as i32) as u64])?;
            }
            Some(Half::Value(value, ty)) => self.value(value, ty)?,
        }
        Ok(true)
    }

    /// Puts both halves of the argument `whole` on the stack.
    pub(super) fn halves(&mut self, whole: Value) -> Result<(), Error> {
        for upper in [false, true] {
            if self.separate_half(whole, upper)? {
                continue;
            }
            self.value(whole, Type::scalar(TypeKind::I64))?;
            if upper {
                self.out_.emit(Op::I64Const, &[32])?;
                self.out_.emit(Op::I64ShrU, &[])?;
            }
            self.out_.emit(Op::I32WrapI64, &[])?;
        }
        Ok(())
    }

    /// Makes the whole of each parameter that came in halves.
    pub(super) fn join_halves(&mut self) -> Result<(), BadAlloc> {
        for i in 0..self.body_.parameter_count as usize {
            if self.boundary_.parameters[i].passing != Passing::Halves {
                continue;
            }
            let first = self.incoming_[i];
            self.out_.emit(Op::LocalGet, &[first.into()])?;
            self.out_.emit(Op::I64ExtendI32U, &[])?;
            self.out_
                .emit(Op::LocalGet, &[first.wrapping_add(1).into()])?;
            self.out_.emit(Op::I64ExtendI32U, &[])?;
            self.out_.emit(Op::I64Const, &[32])?;
            self.out_.emit(Op::I64Shl, &[])?;
            self.out_.emit(Op::I64Or, &[])?;
            self.out_.emit(Op::LocalSet, &[self.locals_[i].into()])?;
        }
        Ok(())
    }
}
