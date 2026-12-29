//! Stores of a constant to a local that holds it already.
//!
//! The copies for the next block's phis lie before a conditional branch. Of a
//! row of tests that each leave with the same constant, the first store is
//! enough. A local that nothing has stored to yet holds zero.

use super::wasm_mir_h::{Function, Op};
use crate::compat::{BadAlloc, vector};

/// The constant that a local got last, and in which stretch.
#[derive(Clone, Copy)]
struct Held {
    value: u64,
    stretch: u32,
}

const UNKNOWN: u32 = u32::MAX;

/// The stretches of code that control has gone through whole to get here. A
/// region begins one, and at its end those within it may have been passed by.
struct Passed {
    known: Vec<u32>,
    open: Vec<u32>,
    next: u32,
}

impl Passed {
    fn begin(&mut self) -> Result<u32, BadAlloc> {
        let stretch = self.next;
        self.next += 1;
        vector::push(&mut self.known, stretch)?;
        Ok(stretch)
    }

    fn enter(&mut self, op: Op) -> Result<(), BadAlloc> {
        if op == Op::Loop {
            // Any local may have changed in the round before.
            self.known.clear();
        }
        let first = self.begin()?;
        vector::push(&mut self.open, first << 1 | u32::from(op == Op::Loop))
    }

    fn leave_arm(&mut self, region: u32) -> Result<(), BadAlloc> {
        // Control gets to the end of a loop only straight on.
        if region & 1 == 0 {
            while self.known.last().is_some_and(|&last| last >= region >> 1) {
                self.known.pop();
            }
            self.begin()?;
        }
        Ok(())
    }

    fn holds(&self, held: Held) -> bool {
        self.known.binary_search(&held.stretch).is_ok()
    }
}

pub(super) fn drop_held_constants(function: &mut Function) -> Result<(), BadAlloc> {
    let mut relocated = Vec::new();
    if !function.relocations.is_empty() {
        vector::assign(&mut relocated, function.operands.len(), false)?;
        for relocation in &function.relocations {
            relocated[relocation.offset as usize] = true;
        }
    }
    let mut passed = Passed {
        known: Vec::new(),
        open: Vec::new(),
        next: 0,
    };
    let start = passed.begin()?;
    let zero = Held {
        value: 0,
        stretch: start,
    };
    let mut locals = Vec::new();
    vector::assign(&mut locals, function.locals.len(), zero)?;
    for parameter in &mut locals[..function.parameter_count as usize] {
        parameter.stretch = UNKNOWN;
    }
    let mut kept = 0;
    for i in 0..function.instructions.len() {
        let inst = function.instructions[i];
        let first = inst.operands.first as usize;
        match inst.op {
            Op::Block | Op::Loop | Op::If | Op::TryTable => passed.enter(inst.op)?,
            Op::Else => {
                if let Some(&region) = passed.open.last() {
                    passed.leave_arm(region)?;
                }
            }
            Op::End => {
                if let Some(region) = passed.open.pop() {
                    passed.leave_arm(region)?;
                }
            }
            Op::LocalSet | Op::LocalTee => {
                let held = &mut locals[function.operands[first] as usize];
                let from = (kept != 0).then(|| function.instructions[kept - 1]);
                let value = from.and_then(|from| {
                    let at = from.operands.first as usize;
                    let constant = matches!(
                        from.op,
                        Op::I32Const | Op::I64Const | Op::F32Const | Op::F64Const
                    );
                    (constant && relocated.get(at) != Some(&true)).then(|| function.operands[at])
                });
                match value {
                    Some(value) if held.value == value && passed.holds(*held) => {
                        kept -= usize::from(inst.op == Op::LocalSet);
                        continue;
                    }
                    Some(value) => {
                        held.value = value;
                        held.stretch = *passed.known.last().unwrap();
                    }
                    None => held.stretch = UNKNOWN,
                }
            }
            _ => {}
        }
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
    Ok(())
}
