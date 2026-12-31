//! One register for a constant that Arm builds from three or four parts.
//!
//! An instruction of Arm holds 16 bits of a constant, so a hash multiplier
//! takes four of them each time it is needed. If one use of such a constant
//! lies on every way to another one, the first builds it and the other reads
//! the register. No way builds a constant that it does not need. A call takes
//! away most registers, and to save one costs as much as to build the constant
//! again, so nothing is kept across calls.

use super::aarch64_logical_immediate_h::logical_immediate;
use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_aarch64;
use crate::compat::{BadAlloc, vector};

pub static SHARE_LITERALS: PassFunction = PassFunction {
    run: share_literals,
};

/// Fewer instructions than this are not worth a register.
const kParts: u32 = 3;
/// How many blocks up from a use the constant is looked for.
const kBlocks: usize = 16;
/// The most uses that one function looks at.
const kUses: usize = 256;

/// An operand that reads a wide constant.
#[derive(Clone, Copy)]
struct Use {
    raw: u64,
    r#type: Type,
    block: BlockId,
    inst: InstId,
    operand: usize,
    /// How many calls of the block come before it.
    calls: u32,
}

/// How many instructions build `raw`.
fn parts(raw: u64) -> u32 {
    let halves = |skipped: u64| {
        let used = |shift: &u32| (raw >> shift) & 0xffff != skipped;
        [0, 16, 32, 48].iter().filter(|&shift| used(shift)).count() as u32
    };
    if logical_immediate(raw, 64, &mut 0) {
        1
    } else {
        halves(0).min(halves(0xffff)).max(1)
    }
}

/// The constant that operand `k` of `inst` reads from a register.
fn wide_literal(body: &FunctionBody, inst: &Instruction, k: usize) -> Option<u64> {
    let v = inst.ops[k];
    let read = match inst.op {
        Opcode::Compare => k < 2,
        Opcode::Select => k == 1 || k == 2,
        // A loop before or after may hold it already.
        Opcode::Copy => k == 0,
        Opcode::Binary => {
            k < 2
                && matches!(
                    BinaryOp(inst.sub),
                    BinaryOp::Add
                        | BinaryOp::Sub
                        | BinaryOp::Mul
                        | BinaryOp::And
                        | BinaryOp::Or
                        | BinaryOp::Xor
                )
        }
        _ => false,
    };
    if !read || !v.is(ValueKind::Integer) || inst.r#type.kind() != TypeKind::I64 {
        return None;
    }
    let raw = body.literals[v.index as usize].low;
    (parts(raw) >= kParts).then_some(raw)
}

struct Sharer<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    uses: Vec<Use>,
    /// How many calls each block makes.
    calls: Vec<u32>,
}

impl Sharer<'_, '_> {
    fn find(&mut self) -> Result<(), BadAlloc> {
        let body = &*self.c.body;
        for &block in &self.c.cfg.rpo {
            let mut id = body.blocks[block as usize].first;
            let mut calls = 0;
            while id != kNoId {
                let inst = &body.instructions[id as usize];
                calls += u32::from(inst.op == Opcode::Call);
                for operand in 0..3 {
                    let Some(raw) = wide_literal(body, inst, operand) else {
                        continue;
                    };
                    if self.uses.len() == kUses {
                        return Ok(());
                    }
                    vector::push(
                        &mut self.uses,
                        Use {
                            raw,
                            r#type: inst.r#type,
                            block,
                            inst: id,
                            operand,
                            calls,
                        },
                    )?;
                }
                id = inst.next;
            }
            self.calls[block as usize] = calls;
        }
        Ok(())
    }

    /// Whether `from` comes before `to` on every way there, and no block that
    /// all of these ways share makes a call in between.
    fn reaches(&self, from: &Use, to: &Use) -> bool {
        if from.block == to.block {
            return from.calls == to.calls;
        }
        let cfg = &self.c.cfg;
        if !cfg.dominates(from.block, to.block)
            || to.calls != 0
            || self.calls[from.block as usize] != from.calls
        {
            return false;
        }
        let mut block = cfg.idom[to.block as usize];
        for _ in 0..kBlocks {
            if block == from.block {
                return true;
            }
            if block == kNoId || self.calls[block as usize] != 0 {
                return false;
            }
            block = cfg.idom[block as usize];
        }
        false
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        self.c.ensure_dom()?;
        let blocks = self.c.body.blocks.len();
        vector::assign(&mut self.calls, blocks, 0)?;
        self.find()?;
        let mut changed = false;
        for first in 0..self.uses.len() {
            let from = self.uses[first];
            if from.inst == kNoId {
                continue;
            }
            let mut held = Value::none();
            for k in first + 1..self.uses.len() {
                let to = self.uses[k];
                if to.inst == kNoId
                    || to.raw != from.raw
                    || to.r#type != from.r#type
                    || !self.reaches(&from, &to)
                {
                    continue;
                }
                let body = &mut *self.c.body;
                let source = body.instructions[from.inst as usize];
                if source.op == Opcode::Copy {
                    held = Value::temp(source.result);
                } else if !held.is(ValueKind::Temp) {
                    let mut copy = make_instruction(Opcode::Copy, from.r#type);
                    copy.ops[0] = source.ops[from.operand];
                    let id = append_instruction(body, copy)?;
                    let result = append_temp(body, from.r#type, id)?;
                    body.instructions[id as usize].result = result;
                    let before = previous_in_block(body, from.block, from.inst);
                    insert_after(body, from.block, before, id);
                    held = Value::temp(result);
                    body.instructions[from.inst as usize].ops[from.operand] = held;
                }
                body.instructions[to.inst as usize].ops[to.operand] = held;
                self.uses[k].inst = kNoId;
                changed = true;
            }
        }
        Ok(changed)
    }
}

fn share_literals(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let body = &*context.body;
    let wide = |inst: &Instruction| (0..3).any(|k| wide_literal(body, inst, k).is_some());
    if !is_aarch64(context.program().target)
        || body
            .instructions
            .iter()
            .filter(|inst| wide(inst))
            .take(2)
            .count()
            < 2
    {
        return Ok(false);
    }
    Sharer {
        c: context,
        uses: Vec::new(),
        calls: Vec::new(),
    }
    .run()
}
