//! Values that no register holds and that are built again where something reads
//! them. An address or a small number takes one or two instructions where a load
//! from the frame takes one, and the store into the frame goes away.

use super::aarch64_logical_immediate_h::logical_immediate;
use super::ir_symbol_model_h::GSM_THREAD_LOCAL;
use super::lowir_instruction_h::{InstId, Instruction, TempId, kNoId};

use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{Opcode, ValueKind, data_alignment, storage_bytes};
use crate::compat::{BadAlloc, vector};

/// How many instructions put `bits` into a register.
fn number_length(bits: u64) -> u64 {
    let halves = || (0..64).step_by(16).map(|shift| bits >> shift & 0xffff);
    let zeros = halves().filter(|&half| half == 0).count() as u64;
    let ones = halves().filter(|&half| half == 0xffff).count() as u64;
    let mut mask = 0;
    if zeros < 3 && ones < 3 && logical_immediate(bits, 64, &mut mask) {
        1
    } else {
        (4 - zeros.max(ones)).max(1)
    }
}

/// How many instructions build the result of `inst` from nothing, if they can.
/// The place of the result may lie in another frame.
fn length(
    program: &Program,
    body: &FunctionBody,
    result_slot: u32,
    inst: &Instruction,
) -> Option<u64> {
    let operand = inst.ops[0];
    match inst.op {
        Opcode::Addr if operand.is(ValueKind::Slot) => {
            let slot = body.slots.get(operand.index as usize)?;
            (operand.index != result_slot && data_alignment(slot.r#type) <= 16).then_some(1)
        }
        Opcode::Addr if operand.is(ValueKind::Symbol) => {
            let symbol = program.symbols.get(operand.index as usize)?;
            (symbol.metadata.facts.storage != GSM_THREAD_LOCAL).then_some(2)
        }
        Opcode::Const | Opcode::Copy
            if operand.is(ValueKind::Integer)
                && (inst.r#type.is_integer() || inst.r#type.is_pointer())
                && storage_bytes(inst.r#type) <= 8 =>
        {
            Some(number_length(
                body.literals.get(operand.index as usize)?.low,
            ))
        }
        _ => None,
    }
}

/// The definitions of the values that are better built again than loaded, by
/// value. `weights` count how often each value is written and read. For these
/// it becomes what a register saves, and a value that is built more often than
/// it is read goes to `rebuilt` at once.
pub(super) fn weigh_rebuilding(
    program: &Program,
    (body, result_slot): (&FunctionBody, u32),
    aliases: &[TempId],
    frequencies: &[u64],
    weights: &mut [u64],
    rebuilt: &mut Vec<InstId>,
) -> Result<Vec<InstId>, BadAlloc> {
    let mut better = Vec::new();
    for &block in &body.layout {
        let often = frequencies[block as usize];
        let mut at = body.blocks[block as usize].first;
        while at != kNoId {
            let inst = &body.instructions[at as usize];
            let id = at;
            at = inst.next;
            let result = inst.result as usize;
            if inst.result == kNoId || aliases.get(result).is_some_and(|&a| a != inst.result) {
                continue;
            }
            let Some(length) = length(program, body, result_slot, inst) else {
                continue;
            };
            let read = weights[result].saturating_sub(often);
            let built = length.saturating_mul(read);
            let loaded = (length + 1).saturating_mul(often).saturating_add(read);
            weights[result] = built
                .min(loaded)
                .saturating_sub(length.saturating_mul(often));
            if built > loaded {
                continue;
            }
            vector::resize(&mut better, body.temps.len(), kNoId)?;
            better[result] = id;
            if read < often {
                vector::resize(rebuilt, body.temps.len(), kNoId)?;
                rebuilt[result] = id;
            }
        }
    }
    Ok(better)
}
