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
pub struct Borrowed {
    /// A bit for each exclusive parameter that a value can be based on. Most
    /// questions are about two steps from one parameter and do not need it.
    based: std::cell::OnceCell<Vec<u64>>,
    /// The last addresses asked about, one as `a` and one as `b`, and what
    /// they are certainly steps from. A write is compared with many reads.
    roots: [std::cell::Cell<(Value, Value)>; 2],
}

impl Default for Borrowed {
    fn default() -> Self {
        let none = std::cell::Cell::new((Value::none(), Value::none()));
        Self {
            based: std::cell::OnceCell::new(),
            roots: [none.clone(), none],
        }
    }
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

    /// What `v` is certainly a step from.
    fn root(body: &FunctionBody, mut v: Value) -> Value {
        for _ in 0..kSteps {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                break;
            }
            let def = body.temps[v.index as usize].def;
            v = match body.instructions.get(def as usize) {
                Some(inst) if matches!(inst.op, Opcode::Copy | Opcode::Addr | Opcode::Index) => {
                    inst.ops[0]
                }
                _ => break,
            };
        }
        v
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
        let root = |v: Value, last: &std::cell::Cell<(Value, Value)>| {
            if last.get().0 != v {
                last.set((v, Self::root(body, v)));
            }
            last.get().1
        };
        let (x, y) = (root(a, &self.roots[0]), root(b, &self.roots[1]));
        if x == y {
            return false;
        }
        let parameter = |v: Value| v.is(ValueKind::Temp) && v.index < body.parameter_count;
        let lent = |v: Value| parameter(v) && v.index < 64 && exclusive >> v.index & 1 != 0;
        // Whether `v` cannot be based on the parameter `of`.
        let foreign = |v: Value, of: Value| match v.kind {
            ValueKind::Slot | ValueKind::Symbol => true,
            ValueKind::Temp if parameter(v) => true,
            ValueKind::Temp => {
                let based = (self.based)
                    .get_or_init(|| Self::flow(program, body, exclusive).unwrap_or_default());
                (based.get(v.index as usize)).is_some_and(|based| based >> of.index & 1 == 0)
            }
            _ => false,
        };
        (lent(x) && foreign(y, x)) || (lent(y) && foreign(x, y))
    }
}
