//! Branches on the low bit of an integer.
//!
//! A flag is a byte in memory, and a truncation to `i1` keeps its low bit. A
//! branch that has the byte itself and a mask becomes one instruction, which
//! tests the bit where it is, in memory or in a register that stays as it was.

use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_wasm;
use crate::compat::{BadAlloc, vector};

pub static TEST_LOW_BITS: PassFunction = PassFunction { run: test_low_bits };

/// The integer whose low bit `inst` takes, if a register holds all of it.
/// A branch of WebAssembly reads 32 bits, so there a `wide` one is cut first.
fn source(inst: &Instruction, wide: bool) -> Option<Type> {
    let from = convert_source_type(inst);
    let takes = inst.op == Opcode::Convert
        && ConvertOp(inst.sub) == ConvertOp::Trunc
        && inst.r#type.kind() == TypeKind::I1
        && inst.ops[0].is(ValueKind::Temp)
        && from.is_integer()
        && !matches!(from.kind(), TypeKind::I1 | TypeKind::I128)
        && (wide || from.kind() != TypeKind::I64);
    takes.then_some(from)
}

/// Masks the low bit of an integer where only branches read the bit.
fn test_low_bits(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let wide = !is_wasm(context.program().target);
    let body = &mut *context.body;
    // Which temporaries are such a bit that some branch reads.
    let mut bits = Vec::new();
    for &b in &body.layout {
        let branch = &body.instructions[body.blocks[b as usize].last as usize];
        let read = branch.ops[0];
        if branch.op != Opcode::Branch || !read.is(ValueKind::Temp) {
            continue;
        }
        let def = body.temps[read.index as usize].def;
        if (body.instructions.get(def as usize)).is_some_and(|inst| source(inst, wide).is_some()) {
            if bits.is_empty() {
                crate::compat::cpp_try!(vector::assign(&mut bits, body.temps.len(), false));
            }
            bits[read.index as usize] = true;
        }
    }
    if bits.is_empty() {
        return Ok(false);
    }
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            i = inst.next;
            if inst.op == Opcode::Branch {
                continue;
            }
            let Ok(()) = for_each_operand_const(body, inst, |v| {
                if v.is(ValueKind::Temp) {
                    bits[v.index as usize] = false;
                }
                Ok::<(), std::convert::Infallible>(())
            });
        }
    }
    let mut changed = false;
    for (temp, _) in bits.iter().enumerate().filter(|&(_, &bit)| bit) {
        let def = body.temps[temp].def as usize;
        let inst = body.instructions[def];
        let Some(from) = source(&inst, wide) else {
            continue;
        };
        let mut mask = make_instruction(Opcode::Binary, from);
        mask.sub = BinaryOp::And.0;
        mask.ops[0] = inst.ops[0];
        mask.ops[1] = crate::compat::cpp_try!(integer_value(body, Literal { low: 1, high: 0 }));
        mask.result = inst.result;
        mask.location = inst.location;
        mask.next = inst.next;
        body.instructions[def] = mask;
        body.temps[temp].r#type = from;
        changed = true;
    }
    Ok(changed)
}
