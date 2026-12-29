//! Fewer blocks and branches for the same control flow.

use super::wasm_mir_h::{CatchKind, Function, Instruction, Op, ValueType, block_type};
use crate::compat::{BadAlloc, vector};

fn opens(op: Op) -> bool {
    matches!(op, Op::Block | Op::Loop | Op::If | Op::TryTable)
}

/// Whether nothing after `op` in its region runs.
fn leaves(op: Op) -> bool {
    matches!(
        op,
        Op::Br
            | Op::BrTable
            | Op::Return
            | Op::ReturnCallIndirect
            | Op::Throw
            | Op::ThrowRef
            | Op::Unreachable
    )
}

/// Passes over what cannot run, up to the end of the arm.
#[derive(Default)]
struct Dead {
    active: bool,
    nested: u32,
}

impl Dead {
    fn skips(&mut self, op: Op) -> bool {
        if !self.active {
            return false;
        }
        if opens(op) {
            self.nested += 1;
        } else if op == Op::End && self.nested != 0 {
            self.nested -= 1;
        } else if self.nested == 0 && (op == Op::End || op == Op::Else) {
            self.active = false;
            return false;
        }
        true
    }
}

/// Each label among the operands of a branch or `try_table`. The depths of
/// the latter are those outside of it.
fn labels(operands: &mut [u64], inst: &Instruction, mut visit: impl FnMut(&mut u64)) {
    let first = inst.operands.first as usize;
    if inst.op != Op::TryTable {
        let own = &mut operands[first..first + inst.operands.count as usize];
        return own.iter_mut().for_each(visit);
    }
    let mut at = first + 2;
    for _ in 0..operands[first + 1] {
        let kind = CatchKind(operands[at] as u8);
        at += 1 + usize::from(kind == CatchKind::Tag || kind == CatchKind::TagRef);
        visit(&mut operands[at]);
        at += 1;
    }
}

fn branches(op: Op) -> bool {
    matches!(op, Op::Br | Op::BrIf | Op::BrTable | Op::TryTable)
}

struct Region {
    op: Op,
    at: usize,
    void: bool,
    used: bool,
}

struct Tidier<'a> {
    function: &'a mut Function,
    open: Vec<Region>,
    kept: usize,
}

impl Tidier<'_> {
    fn keep(&mut self, inst: Instruction) {
        self.function.instructions[self.kept] = inst;
        self.kept += 1;
    }

    fn depth(&self, inst: &Instruction) -> usize {
        self.function.operands[inst.operands.first as usize] as usize
    }

    /// Whether running on from instruction `next` gets where a branch to
    /// `depth` goes: past the ends of the regions up to that one.
    fn reaches(&self, depth: usize, next: usize) -> bool {
        let Some(target) = self.open.len().checked_sub(depth + 1) else {
            return false;
        };
        let instructions = &self.function.instructions;
        self.open[target].op != Op::Loop
            && self.open[target..].iter().all(|region| region.void)
            && ((next..=next + depth).all(|at| instructions[at].op == Op::End)
                || (depth == 0 && instructions[next].op == Op::Else))
    }

    fn mark(&mut self, inst: &Instruction) {
        let open = &mut self.open;
        labels(&mut self.function.operands, inst, |depth| {
            if let Some(target) = open.len().checked_sub(*depth as usize + 1) {
                open[target].used = true;
            }
        });
    }

    /// Ends a region. True for a block that nothing branches to.
    fn end(&mut self, inst: Instruction) -> Option<usize> {
        let Some(region) = self.open.pop() else {
            self.keep(inst);
            return None;
        };
        if region.op == Op::If && region.void {
            // `if br n end` is a conditional branch.
            let last = self.function.instructions[self.kept - 1];
            if self.kept == region.at + 2 && last.op == Op::Br && self.depth(&last) != 0 {
                self.function.operands[last.operands.first as usize] -= 1;
                self.function.instructions[region.at] = Instruction {
                    op: Op::BrIf,
                    ..last
                };
                self.kept -= 1;
                return None;
            }
        }
        self.keep(inst);
        (region.op == Op::Block && !region.used).then_some(region.at)
    }
}

/// Drops what cannot run, branches to where control gets anyway, and blocks
/// that nothing branches to; tests one condition once where a branch over
/// another one leaves the region.
pub(super) fn tidy_control(function: &mut Function) -> Result<(), BadAlloc> {
    let count = function.instructions.len();
    let mut unused = Vec::new();
    vector::resize(&mut unused, count, false)?;
    let mut any = false;
    let mut dead = Dead::default();
    let mut tidier = Tidier {
        function,
        open: Vec::new(),
        kept: 0,
    };
    let mut i = 0;
    while i < count {
        let mut inst = tidier.function.instructions[i];
        i += 1;
        if dead.skips(inst.op) {
            continue;
        }
        if opens(inst.op) {
            if inst.op == Op::TryTable {
                tidier.mark(&inst);
            }
            let ty = tidier.function.operands[inst.operands.first as usize];
            let region = Region {
                op: inst.op,
                at: tidier.kept,
                void: ty == block_type(ValueType::Void),
                used: false,
            };
            vector::push(&mut tidier.open, region)?;
        } else if inst.op == Op::End {
            if let Some(block) = tidier.end(inst) {
                unused[block] = true;
                unused[tidier.kept - 1] = true;
                any = true;
            }
            continue;
        } else if inst.op == Op::Br {
            if tidier.reaches(tidier.depth(&inst), i) {
                continue;
            }
        } else if inst.op == Op::BrIf {
            let next = tidier.function.instructions[i];
            if next.op == Op::Br && tidier.reaches(tidier.depth(&inst), i + 1) {
                inst.op = Op::I32Eqz;
                inst.operands.count = 0;
                tidier.keep(inst);
                inst = Instruction {
                    op: Op::BrIf,
                    ..next
                };
                i += 1;
            }
        } else if inst.op == Op::Return && tidier.open.is_empty() && i + 1 == count {
            continue;
        }
        if branches(inst.op) && inst.op != Op::TryTable {
            tidier.mark(&inst);
        }
        dead.active = leaves(inst.op);
        tidier.keep(inst);
    }
    let kept = tidier.kept;
    function.instructions.truncate(kept);
    if any {
        drop_blocks(function, &unused)?;
    }
    Ok(())
}

/// Drops the marked blocks with their ends, and what cannot run without them.
fn drop_blocks(function: &mut Function, unused: &[bool]) -> Result<(), BadAlloc> {
    // How many of the regions up to each open one stay, from the function's
    // own label on.
    let mut ranks = Vec::new();
    vector::push(&mut ranks, 0u64)?;
    let mut dead = Dead::default();
    let mut kept = 0;
    for i in 0..function.instructions.len() {
        let inst = function.instructions[i];
        // A dropped block does not end the arm that its body is now in.
        if unused[i] && (!dead.active || dead.nested == 0) {
            if inst.op == Op::End {
                ranks.pop();
            } else {
                if dead.active {
                    dead.skips(inst.op);
                    continue;
                }
                let rank = *ranks.last().unwrap();
                vector::push(&mut ranks, rank)?;
            }
            continue;
        }
        if dead.skips(inst.op) {
            continue;
        }
        if branches(inst.op) {
            let last = ranks.len() - 1;
            labels(&mut function.operands, &inst, |depth| {
                *depth = ranks[last] - ranks[last - *depth as usize];
            });
        }
        if opens(inst.op) {
            let rank = *ranks.last().unwrap() + 1;
            vector::push(&mut ranks, rank)?;
        } else if inst.op == Op::End {
            ranks.pop();
        }
        dead.active = leaves(inst.op);
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
    Ok(())
}
