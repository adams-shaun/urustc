use super::function_ir_h::*;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

/// Which parameters each pointer of a function can be based on. While the
/// function runs, the object behind an exclusive parameter is reached only
/// through pointers that are based on it: those that are computed from it,
/// and, once it was stored or passed to a function that may keep it, any that is
/// read from memory or returned by a call.
#[derive(Default)]
pub struct Borrowed {
    /// A bit for each exclusive parameter that a value can be based on. Most
    /// questions are about two steps from one parameter and do not need it.
    based: std::cell::OnceCell<Vec<u64>>,
}

/// How far back a pointer is followed to its parameter. Code that nothing
/// reaches may compute one from itself.
const kSteps: u32 = 64;

/// Whether an instruction only computes its result from its operands.
fn computes(op: Opcode) -> bool {
    matches!(
        op,
        Opcode::Copy
            | Opcode::Phi
            | Opcode::Addr
            | Opcode::Index
            | Opcode::Unary
            | Opcode::Binary
            | Opcode::FusedMultiplyAdd
            | Opcode::Select
            | Opcode::Convert
            | Opcode::Vector
    )
}

/// Whether an instruction neither keeps its operands nor has a result that
/// could be based on them.
fn forgets(op: Opcode) -> bool {
    matches!(
        op,
        Opcode::Compare
            | Opcode::CopyObject
            | Opcode::ZeroInit
            | Opcode::Jump
            | Opcode::Branch
            | Opcode::Switch
            | Opcode::Return
    )
}

impl Borrowed {
    fn flow(program: &Program, body: &FunctionBody, exclusive: u64) -> Result<Vec<u64>, BadAlloc> {
        // A pass can ask while it replaces values. One that it took out of the
        // body has users left, and nothing here says what it was.
        let mut based = Vec::new();
        vector::assign(&mut based, body.temps.len(), exclusive)?;
        for k in 0..body.parameter_count {
            based[k as usize] = if k < 64 { exclusive & 1 << k } else { 0 };
        }
        for &b in &body.layout {
            let mut id = body.blocks[b as usize].first;
            while id != kNoId {
                let inst = &body.instructions[id as usize];
                id = inst.next;
                if let Some(result) = based.get_mut(inst.result as usize) {
                    *result = 0;
                }
            }
        }
        // What may have been kept somewhere before a block starts.
        let mut before = Vec::new();
        vector::assign(&mut before, body.blocks.len(), exclusive)?;
        if let Some(&entry) = body.layout.first() {
            before[entry as usize] = 0;
        }
        for &b in &body.layout {
            let last = &body.instructions[body.blocks[b as usize].last as usize];
            let Ok(()) = for_each_successor_const(body, last, |s| {
                before[s as usize] = 0;
                Ok::<(), std::convert::Infallible>(())
            });
        }
        let mut done = Vec::new();
        vector::assign(&mut done, body.blocks.len(), 0u8)?;
        loop {
            done.fill(0);
            let (mut changed, mut back) = (false, false);
            for &b in &body.layout {
                done[b as usize] = 1;
                let mut kept = before[b as usize];
                let mut id = body.blocks[b as usize].first;
                while id != kNoId {
                    let inst = &body.instructions[id as usize];
                    id = inst.next;
                    if forgets(inst.op) {
                        continue;
                    }
                    let of = |v: Value| {
                        if v.is(ValueKind::Temp) {
                            based[v.index as usize]
                        } else {
                            0
                        }
                    };
                    let mut from = 0;
                    if matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup)
                        && inst.ops[0].is(ValueKind::Block)
                    {
                        // Any call of the region can lead to the handler.
                        let handler = inst.ops[0].index as usize;
                        let known = std::mem::replace(&mut before[handler], exclusive);
                        if done[handler] != 0 {
                            back = true;
                            changed |= known != exclusive;
                        }
                        continue;
                    }
                    if inst.op == Opcode::Store {
                        kept |= of(inst.ops[0]);
                        continue;
                    }
                    if inst.op != Opcode::Load {
                        let Ok(()) = for_each_operand_const(body, inst, |v| {
                            from |= of(*v);
                            Ok::<(), std::convert::Infallible>(())
                        });
                    }
                    if inst.op == Opcode::Call {
                        // A function that only reads keeps no pointer, but it
                        // can return one.
                        if call_may_write_memory(program, inst) {
                            kept |= of(inst.ops[0]);
                            for k in 0..inst.extra_count {
                                let v = body.operands[(inst.extra_first + k) as usize];
                                if of(v) != 0 && !unkept_argument(program, inst, k) {
                                    kept |= of(v);
                                }
                            }
                        }
                        from |= kept;
                    } else if !computes(inst.op) {
                        if inst.op != Opcode::Load {
                            kept |= from;
                        }
                        from |= kept;
                    }
                    let Some(result) = based.get_mut(inst.result as usize) else {
                        continue;
                    };
                    changed |= from & !*result != 0;
                    *result |= from;
                }
                let last = &body.instructions[body.blocks[b as usize].last as usize];
                let Ok(()) = for_each_successor_const(body, last, |s| {
                    let start = &mut before[s as usize];
                    if done[s as usize] != 0 {
                        back = true;
                        changed |= kept & !*start != 0;
                    }
                    *start |= kept;
                    Ok::<(), std::convert::Infallible>(())
                });
            }
            if !back || !changed {
                return Ok(based);
            }
        }
    }

    /// One more than the exclusive parameter that `v` is certainly a step
    /// from, or zero.
    fn root(body: &FunctionBody, exclusive: u64, mut v: Value) -> u32 {
        for _ in 0..kSteps {
            if !v.is(ValueKind::Temp) {
                return 0;
            }
            if v.index < body.parameter_count {
                let known = v.index < 64 && exclusive >> v.index & 1 != 0;
                return if known { v.index + 1 } else { 0 };
            }
            let def = body.temps[v.index as usize].def;
            v = match body.instructions.get(def as usize) {
                Some(inst) if matches!(inst.op, Opcode::Copy | Opcode::Addr | Opcode::Index) => {
                    inst.ops[0]
                }
                _ => return 0,
            };
        }
        0
    }

    /// Whether the addresses `a` and `b`, one of which is written, are in
    /// different objects because one is based on an exclusive parameter and
    /// the other is not.
    pub fn apart(
        &self,
        program: &Program,
        body: &FunctionBody,
        exclusive: u64,
        a: Value,
        b: Value,
    ) -> bool {
        let [x, y] = [a, b].map(|v| Self::root(body, exclusive, v));
        if x == y {
            return false;
        }
        // Whether `v` cannot be based on parameter `k`.
        let foreign = |v: Value, k: u32| match v.kind {
            ValueKind::Slot | ValueKind::Symbol => true,
            ValueKind::Temp => {
                let based = (self.based)
                    .get_or_init(|| Self::flow(program, body, exclusive).unwrap_or_default());
                (based.get(v.index as usize)).is_some_and(|based| based >> k & 1 == 0)
            }
            _ => false,
        };
        (x != 0 && foreign(b, x - 1)) || (y != 0 && foreign(a, y - 1))
    }
}
