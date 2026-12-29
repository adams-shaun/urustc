//! Values that stay on the operand stack instead of passing through a local.

use super::{
    wasm_mir_h::{
        AtomicForm, Function, Immediate, Instruction, Op, SimdForm, atomic_info, block_type,
        immediate_form, simd_info,
    },
    wasm_module_h::Module,
};
use crate::compat::{BadAlloc, vector};

const NONE: u32 = !0;

fn operand(function: &Function, inst: &Instruction, index: u32) -> u64 {
    function.operands[(inst.operands.first + index) as usize]
}

fn simd_effect(form: SimdForm) -> (u32, u32) {
    match form {
        SimdForm::Constant => (0, 1),
        SimdForm::Store => (2, 0),
        SimdForm::Ternary => (3, 1),
        SimdForm::LoadLane
        | SimdForm::Shift
        | SimdForm::Binary
        | SimdForm::ReplaceI32
        | SimdForm::ReplaceI64
        | SimdForm::ReplaceF32
        | SimdForm::ReplaceF64 => (2, 1),
        _ => (1, 1),
    }
}

fn atomic_effect(form: AtomicForm) -> (u32, u32) {
    match form {
        AtomicForm::Fence => (0, 0),
        AtomicForm::Load => (1, 1),
        AtomicForm::Store => (2, 0),
        AtomicForm::Rmw => (2, 1),
        _ => (3, 1),
    }
}

/// How many values an instruction takes from the operand stack and how many
/// it leaves there; nothing for one that ends or opens a region.
pub(super) fn stack_effect(
    function: &Function,
    module: &Module,
    inst: &Instruction,
) -> Option<(u32, u32)> {
    let boundary = |ty: u32| {
        let signature = &module.signatures[ty as usize];
        (
            signature.parameters.len() as u32,
            signature.results.len() as u32,
        )
    };
    let code = inst.op.0;
    Some(match inst.op {
        Op::Nop => (0, 0),
        Op::LocalGet
        | Op::GlobalGet
        | Op::I32Const
        | Op::I64Const
        | Op::F32Const
        | Op::F64Const
        | Op::RefNull
        | Op::RefFunc
        | Op::MemorySize
        | Op::TableSize => (0, 1),
        Op::LocalSet | Op::GlobalSet | Op::Drop => (1, 0),
        Op::LocalTee | Op::RefIsNull | Op::TableGet | Op::MemoryGrow => (1, 1),
        Op::TableSet => (2, 0),
        Op::TableGrow => (2, 1),
        Op::Select | Op::SelectTyped => (3, 1),
        Op::MemoryCopy | Op::MemoryFill | Op::TableCopy | Op::TableFill => (3, 0),
        Op::Call => boundary(module.definition_types[operand(function, inst, 0) as usize]),
        Op::CallIndirect => {
            let (parameters, results) = boundary(operand(function, inst, 0) as u32);
            (parameters + 1, results)
        }
        _ => match code {
            0x28..=0x35 => (1, 1),
            0x36..=0x3e => (2, 0),
            0x45 | 0x50 => (1, 1),
            0x46..=0x66 => (2, 1),
            0x6a..=0x78 | 0x7c..=0x8a | 0x92..=0x98 | 0xa0..=0xa6 => (2, 1),
            0x67..=0xc4 | 0xfc00..=0xfc07 => (1, 1),
            _ => {
                let simd = simd_info(inst.op).form;
                let atomic = atomic_info(inst.op).form;
                if simd != SimdForm::None {
                    simd_effect(simd)
                } else if atomic != AtomicForm::None {
                    atomic_effect(atomic)
                } else {
                    return None;
                }
            }
        },
    })
}

/// A stored value that a read may still find on the stack.
struct Waiting {
    local: u32,
    at: u32,
    height: u32,
    region: u32,
}

/// Enough for the operands of a call, which wait for one another.
const WAITING: usize = 48;

struct Region {
    height: u32,
    parameters: u32,
    results: u32,
    repeats: bool,
}

struct Heights<'a> {
    module: &'a Module<'a>,
    height: u32,
    regions: Vec<Region>,
    waiting: Vec<Waiting>,
    /// The store of each local that waits.
    stores: Vec<u32>,
}

impl Heights<'_> {
    fn block_shape(&self, ty: i64) -> (u32, u32) {
        if ty >= 0 {
            let signature = &self.module.signatures[ty as usize];
            return (
                signature.parameters.len() as u32,
                signature.results.len() as u32,
            );
        }
        let void = block_type(super::wasm_mir_h::ValueType::Void) as i64;
        (0, u32::from(ty != void))
    }

    /// Takes values: what waited above them is gone.
    fn take(&mut self, count: u32) {
        self.height = self.height.saturating_sub(count);
        while let Some(last) = self.waiting.pop_if(|last| last.height > self.height) {
            self.forget(&last);
        }
    }

    fn forget(&mut self, waiting: &Waiting) {
        let store = &mut self.stores[waiting.local as usize];
        if *store == waiting.at {
            *store = NONE;
        }
    }

    fn end_arm(&mut self) {
        let region = self.regions.len() as u32;
        while let Some(last) = self.waiting.pop_if(|last| last.region == region) {
            self.forget(&last);
        }
    }

    fn open(&mut self, op: Op, ty: i64) -> Result<(), BadAlloc> {
        let (parameters, results) = self.block_shape(ty);
        self.take(parameters);
        vector::push(
            &mut self.regions,
            Region {
                height: self.height,
                parameters,
                results,
                repeats: op == Op::Loop,
            },
        )?;
        self.height += parameters;
        Ok(())
    }

    fn store(&mut self, local: u32, at: u32) -> Result<(), BadAlloc> {
        self.take(1);
        self.stores[local as usize] = at;
        if self.waiting.len() == WAITING {
            let first = self.waiting.remove(0);
            self.forget(&first);
        }
        let waiting = Waiting {
            local,
            at,
            height: self.height,
            region: self.regions.len() as u32,
        };
        vector::push(&mut self.waiting, waiting)
    }

    /// Where the value of `local` waits just below what is on the stack now.
    fn waits(&self, local: u32) -> Option<usize> {
        let at = self.stores[local as usize];
        if at == NONE {
            return None;
        }
        let found = self.waiting.iter().rposition(|one| one.at == at)?;
        let one = &self.waiting[found];
        (one.height == self.height && one.region == self.regions.len() as u32).then_some(found)
    }

    /// Leaves the value there: what came after it lies on top.
    fn leave(&mut self, found: usize) -> u32 {
        let one = self.waiting.remove(found);
        for later in &mut self.waiting[found..] {
            later.height += 1;
        }
        self.stores[one.local as usize] = NONE;
        one.at
    }
}

/// Where a value is stored in a local and read back at the same height of
/// the stack, it can lie there all the while: whatever runs in between does
/// not see it. `reads` counts the reads of each local, and the last one
/// drops the store.
pub(super) fn keep_on_stack(
    function: &mut Function,
    module: &Module,
    reads: &mut [u32],
) -> Result<(), BadAlloc> {
    let mut stores = Vec::new();
    vector::assign(&mut stores, function.locals.len(), NONE)?;
    let mut heights = Heights {
        module,
        height: 0,
        regions: Vec::new(),
        waiting: Vec::new(),
        stores,
    };
    let count = function.instructions.len();
    let mut dead = false;
    let mut nested = 0u32;
    for i in 0..count {
        let inst = function.instructions[i];
        let op = inst.op;
        let opens = immediate_form(op) == Immediate::BlockType || op == Op::TryTable;
        if dead {
            // Up to the end of the arm nothing runs.
            if opens {
                nested += 1;
            } else if op == Op::End && nested != 0 {
                nested -= 1;
            } else if nested == 0 && (op == Op::End || op == Op::Else) {
                dead = false;
            }
            if dead {
                continue;
            }
        }
        match op {
            Op::LocalGet => {
                let local = operand(function, &inst, 0) as u32;
                let Some(found) = heights.waits(local) else {
                    heights.height += 1;
                    continue;
                };
                let store = heights.leave(found) as usize;
                heights.height += 1;
                let read = &mut reads[local as usize];
                *read -= 1;
                function.instructions[store].op = if *read == 0 { Op::Nop } else { Op::LocalTee };
                function.instructions[i].op = Op::Nop;
            }
            Op::LocalSet => heights.store(operand(function, &inst, 0) as u32, i as u32)?,
            Op::LocalTee => {
                heights.take(1);
                heights.height += 1;
                heights.stores[operand(function, &inst, 0) as usize] = NONE;
            }
            Op::Else => {
                heights.end_arm();
                let region = heights.regions.last().unwrap();
                heights.height = region.height + region.parameters;
            }
            Op::End => {
                heights.end_arm();
                let Some(region) = heights.regions.pop() else {
                    break;
                };
                heights.height = region.height + region.results;
            }
            Op::BrIf => {
                heights.take(1);
                let depth = operand(function, &inst, 0) as usize;
                if let Some(target) = heights.regions.len().checked_sub(depth + 1) {
                    let target = &heights.regions[target];
                    let carried = if target.repeats {
                        target.parameters
                    } else {
                        target.results
                    };
                    heights.take(carried);
                    heights.height += carried;
                }
            }
            Op::Br
            | Op::BrTable
            | Op::Return
            | Op::ReturnCallIndirect
            | Op::Throw
            | Op::ThrowRef
            | Op::Unreachable => dead = true,
            _ if opens => {
                heights.take(u32::from(op == Op::If));
                heights.open(op, operand(function, &inst, 0) as i64)?;
            }
            _ => {
                let Some((takes, leaves)) = stack_effect(function, module, &inst) else {
                    // What it does to the stack is unknown: nothing after it
                    // can be placed.
                    break;
                };
                heights.take(takes);
                heights.height += leaves;
            }
        }
    }
    function.instructions.retain(|inst| inst.op != Op::Nop);
    Ok(())
}
