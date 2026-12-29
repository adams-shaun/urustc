//! The offsets of `index` on a target whose pointers have 32 bits.
//!
//! Address arithmetic wraps, so 4294967280 and -16 are one offset there. The
//! passes compare offsets and add them as 64-bit numbers, which only holds if
//! each offset has one spelling: the signed number of bytes that a pointer
//! moves. Frontends write either one, and folding `0 - 16` in `u32` makes the
//! other.
//!
//! An offset that is not constant needs its lower 32 bits only. C++ computes it
//! in the 64 bits of its widest pointer difference.

use super::function_ir_cpp::{append_instruction, append_temp, insert_after, integer_value};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{
    BlockId, InstId, Instruction, Literal, Value, convert_source_type, kNoId,
};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind, storage_bytes};
use super::scalar_fold_cpp::normalize_integer;
use crate::compat::BadAlloc;

/// Whether the constant offsets of `body` have two spellings.
#[inline]
pub fn wrap(body: &FunctionBody) -> bool {
    body.pointer_bytes == 4
}

/// Spells the constant offset of instruction `id`, if it has one.
pub fn sign_offset(body: &mut FunctionBody, id: InstId) -> Result<(), BadAlloc> {
    let inst = &body.instructions[id as usize];
    let size = storage_bytes(inst.r#type) as i64;
    if inst.op != Opcode::Index || !inst.ops[1].is(ValueKind::Integer) || size == 0 {
        return Ok(());
    }
    let stated = body.literals[inst.ops[1].index as usize];
    let bytes = i64::from((stated.low as i64).wrapping_mul(size) as i32);
    let whole = bytes % size == 0;
    let offset = if whole { bytes / size } else { bytes };
    if whole && stated.low == offset as u64 && stated.high == (offset >> 63) as u64 {
        return Ok(());
    }
    let value = integer_value(
        body,
        Literal {
            low: offset as u64,
            high: (offset >> 63) as u64,
        },
    )?;
    let inst = &mut body.instructions[id as usize];
    inst.ops[1] = value;
    if !whole {
        inst.r#type = Type::scalar(TypeKind::I8);
    }
    Ok(())
}

/// Spells every constant offset of `body`.
pub fn sign_offsets(body: &mut FunctionBody) -> Result<(), BadAlloc> {
    if wrap(body) {
        for id in 0..body.instructions.len() as InstId {
            sign_offset(body, id)?;
        }
    }
    Ok(())
}

/// The instruction that makes `v`.
fn producer(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return None;
    }
    body.instructions
        .get(body.temps[v.index as usize].def as usize)
}

/// What `v` was before it was extended from 32 to 64 bits.
fn extended(body: &FunctionBody, v: Value) -> Option<Value> {
    let inst = producer(body, v)?;
    let from = convert_source_type(inst).kind();
    (inst.op == Opcode::Convert
        && matches!(ConvertOp(inst.sub), ConvertOp::SExt | ConvertOp::ZExt)
        && inst.r#type.kind() == TypeKind::I64
        && matches!(from, TypeKind::I32 | TypeKind::U32)
        && inst.ops[0].is(ValueKind::Temp))
    .then_some(inst.ops[0])
}

/// Computes the offsets of `body` in 32 bits that are numbers of 32 bits and
/// were extended, or multiples of one.
pub fn shorten_offsets(body: &mut FunctionBody) -> Result<(), BadAlloc> {
    if !wrap(body) {
        return Ok(());
    }
    for block in 0..body.blocks.len() as BlockId {
        let (mut prev, mut id) = (kNoId, body.blocks[block as usize].first);
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Index && inst.ops[1].is(ValueKind::Temp) {
                shorten_offset(body, block, prev, id)?;
            }
            prev = id;
            id = body.instructions[id as usize].next;
        }
    }
    Ok(())
}

/// The same for the `index` that is instruction `id`, after `prev`.
fn shorten_offset(
    body: &mut FunctionBody,
    block: BlockId,
    prev: InstId,
    id: InstId,
) -> Result<(), BadAlloc> {
    let inst = body.instructions[id as usize];
    if let Some(short) = extended(body, inst.ops[1]) {
        body.instructions[id as usize].ops[1] = short;
        return Ok(());
    }
    let Some(product) = producer(body, inst.ops[1]).copied() else {
        return Ok(());
    };
    if product.op != Opcode::Binary
        || product.r#type.kind() != TypeKind::I64
        || !product.ops[1].is(ValueKind::Integer)
    {
        return Ok(());
    }
    let by = body.literals[product.ops[1].index as usize].low;
    let factor = match BinaryOp(product.sub) {
        BinaryOp::Mul => by as u32,
        BinaryOp::Shl if by < 32 => 1 << by,
        _ => return Ok(()),
    };
    let Some(short) = extended(body, product.ops[0]) else {
        return Ok(());
    };
    // The size of an element can say the factor.
    let element = match u64::from(factor).wrapping_mul(storage_bytes(inst.r#type)) {
        1 => Some(TypeKind::I8),
        2 => Some(TypeKind::I16),
        4 => Some(TypeKind::I32),
        8 => Some(TypeKind::I64),
        _ => None,
    };
    if let Some(kind) = element {
        let index = &mut body.instructions[id as usize];
        index.r#type = Type::scalar(kind);
        index.ops[1] = short;
        return Ok(());
    }
    let ty = body.temps[short.index as usize].r#type;
    let factor = normalize_integer(
        ty,
        Literal {
            low: u64::from(factor),
            high: 0,
        },
    );
    let mut multiply = make_instruction(Opcode::Binary, ty);
    multiply.sub = BinaryOp::Mul.0;
    multiply.location = product.location;
    multiply.ops[0] = short;
    multiply.ops[1] = integer_value(body, factor)?;
    let at = append_instruction(body, multiply)?;
    let temp = append_temp(body, ty, at)?;
    body.instructions[at as usize].result = temp;
    insert_after(body, block, prev, at);
    body.instructions[id as usize].ops[1] = Value::temp(temp);
    Ok(())
}
