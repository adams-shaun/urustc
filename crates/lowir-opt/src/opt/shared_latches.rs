//! One block for the ways back to the start of a loop.
//!
//! `for` advances its iterator before the body runs. So each `continue` hands the
//! same next position to the start of the loop: a move and a jump of its own.
//! With one block for all of them, a test that ends a round leads there directly,
//! the move is there once, and the start of the loop can follow it.
//!
//! A way that hands over something else stays apart. To choose between the values
//! in the new block would take moves, too, and more of them where the loop keeps
//! the value in memory.

use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

pub static SHARE_LATCHES: PassFunction = PassFunction { run: share_latches };

/// The most ways back that are compared with each other.
const kMostLatches: usize = 32;

fn ways<'a>(body: &'a FunctionBody, phi: &Instruction) -> &'a [[Value; 2]] {
    let first = phi.extra_first as usize;
    body.operands[first..first + phi.extra_count as usize]
        .as_chunks()
        .0
}

/// The phis at the start of `block`.
fn phis(body: &FunctionBody, block: BlockId) -> impl Iterator<Item = InstId> {
    let mut i = body.blocks[block as usize].first;
    std::iter::from_fn(move || {
        let phi = (i != kNoId).then(|| &body.instructions[i as usize])?;
        let id = i;
        i = phi.next;
        (phi.op == Opcode::Phi).then_some(id)
    })
}

/// Whether a phi gets one value on several ways. A phi that gets itself needs no
/// move.
fn repeats(body: &FunctionBody, phi: &Instruction) -> bool {
    let mut seen = [kNoId; 8];
    let moved = |value: Value| value.is(ValueKind::Temp) && value.index != phi.result;
    let values = ways(body, phi).iter().map(|way| way[1]);
    for (at, value) in values.filter(|&value| moved(value)).enumerate() {
        if seen.contains(&value.index) {
            return true;
        }
        seen[at % seen.len()] = value.index;
    }
    false
}

/// The ways back that hand over the same as the first of `latches`, that one
/// included, if a move belongs to them.
fn alike(
    body: &FunctionBody,
    header: BlockId,
    latches: &[BlockId],
) -> Result<Vec<BlockId>, BadAlloc> {
    let mut group = Vec::new();
    vector::insert_copy(&mut group, latches)?;
    let mut moves = false;
    for id in phis(body, header) {
        let phi = &body.instructions[id as usize];
        let from = |block| {
            let way = ways(body, phi).iter().find(|way| way[0].index == block);
            way.map(|way| way[1])
        };
        let first = from(latches[0]);
        moves |= first != Some(Value::temp(phi.result));
        group.retain(|&latch| from(latch) == first);
    }
    if !moves {
        group.clear();
    }
    Ok(group)
}

/// Leads the ways in `group` to a new block, which goes on to `header`.
fn gather(body: &mut FunctionBody, header: BlockId, group: &[BlockId]) -> Result<(), BadAlloc> {
    let latch = append_block(body, BlockKind::LoopPreheader)?;
    vector::push(&mut body.layout, latch)?;
    let mut next = body.blocks[header as usize].first;
    while next != kNoId && body.instructions[next as usize].op == Opcode::Phi {
        let phi = body.instructions[next as usize];
        // The list gets shorter: the first of the group becomes the new block.
        let (mut kept, mut met) = (0, false);
        for k in (phi.extra_first..phi.extra_first + phi.extra_count).step_by(2) {
            let [from, value] = [body.operands[k as usize], body.operands[k as usize + 1]];
            let grouped = group.contains(&from.index);
            if grouped && met {
                continue;
            }
            met |= grouped;
            let to = (phi.extra_first + kept) as usize;
            body.operands[to] = if grouped { Value::block(latch) } else { from };
            body.operands[to + 1] = value;
            kept += 2;
        }
        body.instructions[next as usize].extra_count = kept;
        next = phi.next;
    }
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(header);
    let jump = append_instruction(body, jump)?;
    insert_after(body, latch, kNoId, jump);
    for &from in group {
        let last = body.blocks[from as usize].last;
        redirect_successors(body, last, header, latch);
    }
    Ok(())
}

fn share_loop(body: &mut FunctionBody, l: &Loop) -> Result<bool, BadAlloc> {
    let mut any = false;
    let mut rest = Vec::new();
    vector::insert_copy(&mut rest, &l.latches)?;
    while rest.len() >= 2 {
        let group = alike(body, l.header, &rest)?;
        if group.len() >= 2 {
            gather(body, l.header, &group)?;
            any = true;
            rest.retain(|latch| !group.contains(latch));
        } else {
            rest.swap_remove(0);
        }
    }
    Ok(any)
}

fn share_latches(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let body = &context.body;
    let candidate = |&block: &BlockId| {
        phis(body, block).any(|phi| repeats(body, &body.instructions[phi as usize]))
    };
    if !body.layout.iter().any(candidate) {
        return Ok(false);
    }
    context.ensure_cfg()?;
    let mut forest = LoopForest::default();
    find_loops(&context.body, &context.cfg, &mut forest)?;
    let mut any = false;
    for l in &forest.loops {
        if (2..=kMostLatches).contains(&l.latches.len()) {
            any |= share_loop(&mut context.body, l)?;
        }
    }
    if any {
        context.invalidate_cfg();
        context.invalidate_block_of();
        context.invalidate_uses();
    }
    Ok(any)
}
