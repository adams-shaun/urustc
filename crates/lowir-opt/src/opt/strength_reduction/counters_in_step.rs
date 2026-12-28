//! Two counters of a loop that move by the same amount.
//!
//! What one of them is follows from the other one, so a counter that is only
//! compared with an end can go, if the other one is needed anyway.

use super::super::function_ir_h::*;
use super::super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::super::lowir_instruction_h::*;
use super::super::lowir_program_h::FunctionBody;
use super::super::lowir_types_h::*;
use super::{Counter, StrengthReduction};
use crate::compat::BadAlloc;

/// The only reader of a counter beside its step: `==`, `!=`, or a branch, which
/// asks whether it is zero.
#[derive(Clone, Copy)]
struct Test {
    id: InstId,
    /// Where the counter stands in it.
    side: usize,
    is_branch: bool,
    /// Whether it reads the counter after the step.
    stepped: bool,
}

impl StrengthReduction<'_, '_> {
    /// Whether two numbers go around the loop at `header`.
    pub(super) fn has_two_counters(&self, header: BlockId) -> bool {
        let body = &*self.c.body;
        let mut count = 0;
        let mut i = body.blocks[header as usize].first;
        while let Some(phi) = body.instructions.get(i as usize)
            && phi.op == Opcode::Phi
        {
            let kind = phi.r#type.kind();
            count += u32::from(
                phi.extra_count == 4
                    && matches!(kind, TypeKind::I32 | TypeKind::U32 | TypeKind::I64),
            );
            i = phi.next;
        }
        count >= 2
    }

    /// Lets a counter that only ends the loop go, and compares another one that
    /// moves in step with it. Wasm has no test in its subtraction, so the
    /// counter takes a step, a comparison and a local.
    pub(super) fn join_counters(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        if !self.has_two_counters(self.forest.loops[loop_id as usize].header) {
            return Ok(());
        }
        self.read_counters(loop_id, true)?;
        if self.changed {
            self.read_uses()?;
        }
        let mut k = 0;
        while k < self.counters.len() {
            if self.join_counter(loop_id, k)? {
                self.counters.remove(k);
                self.record_shift();
            } else {
                k += 1;
            }
        }
        Ok(())
    }

    fn join_counter(&mut self, loop_id: u32, k: usize) -> Result<bool, BadAlloc> {
        let counter = self.counters[k];
        let Some(test) = self.only_test(&counter) else {
            return Ok(false);
        };
        for other in 0..self.counters.len() {
            if other != k
                && let Some(stepped) = self.in_step_with(&counter, other, test)
                && self.compare_other(loop_id, &counter, test, (other, stepped))?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn only_test(&self, counter: &Counter) -> Option<Test> {
        if !counter.stride.is(ValueKind::None) || counter.by == 0 {
            return None;
        }
        let body = &*self.c.body;
        // One of the two has the test as its second reader.
        let count = |t: TempId| self.uses.get(t as usize).copied();
        let (read, usual) = match (count(counter.phi)?, count(counter.next)?) {
            (1, 2) => (counter.next, body.temps[counter.phi as usize].def),
            (2, 1) => (counter.phi, counter.step),
            _ => return None,
        };
        let id = if self.first_reader[read as usize] == usual {
            self.reader[read as usize]
        } else {
            self.first_reader[read as usize]
        };
        let test = &body.instructions[id as usize];
        let side = usize::from(test.ops[0] != Value::temp(read));
        let is_branch = test.op == Opcode::Branch;
        let compares = test.op == Opcode::Compare
            && (test.sub == ComparePredicate::Eq.0 || test.sub == ComparePredicate::Ne.0)
            && test.ops[1 - side] != Value::temp(read);
        (test.ops[side] == Value::temp(read) && (is_branch || compares)).then_some(Test {
            id,
            side,
            is_branch,
            stepped: read == counter.next,
        })
    }

    /// Whether another counter steps by the same amount, up or down, and is
    /// read by something else. If so, whether it has made its step at the test.
    fn in_step_with(&self, counter: &Counter, other: usize, test: Test) -> Option<bool> {
        let other = &self.counters[other];
        let kind = |t: TempId| self.c.body.temps[t as usize].r#type.kind();
        if !other.stride.is(ValueKind::None)
            || (other.by != counter.by && other.by != counter.by.wrapping_neg())
            || kind(other.phi) != kind(counter.phi)
            || self.only_test(other).is_some()
        {
            return None;
        }
        let from = self.c.block_of[other.step as usize];
        let to = self.c.block_of[test.id as usize];
        Some(if from == to {
            self.comes_before(from, other.step, test.id)
        } else {
            self.c.cfg.dominates(from, to)
        })
    }

    fn comes_before(&self, block: BlockId, first: InstId, second: InstId) -> bool {
        let body = &*self.c.body;
        let mut i = body.blocks[block as usize].first;
        while i != kNoId && i != first && i != second {
            i = body.instructions[i as usize].next;
        }
        i == first
    }

    /// Finds the value of `kept` at which `counter` is what the test compares
    /// it with. In opposite directions their sum stays the same, otherwise
    /// their difference does. Up to two instructions in front of the loop
    /// tell it.
    fn compare_other(
        &mut self,
        loop_id: u32,
        counter: &Counter,
        test: Test,
        (kept, stepped): (usize, bool),
    ) -> Result<bool, BadAlloc> {
        let kept = self.counters[kept];
        let kind = self.c.body.temps[counter.phi as usize].r#type.kind();
        let number = |body: &FunctionBody, v: Value| {
            v.is(ValueKind::Integer)
                .then(|| body.literals[v.index as usize].low as i64)
        };
        // Both are taken before their step, or both after it.
        let late = match (stepped, test.stepped) {
            (true, false) => counter.by,
            (false, true) => counter.by.wrapping_neg(),
            _ => 0,
        };
        let mut end = Value::none();
        let mut last = Some(late);
        if !test.is_branch {
            end = self.c.body.instructions[test.id as usize].ops[1 - test.side];
            if !self.outside(loop_id, end) {
                return Ok(false);
            }
            last = number(&self.c.body, end).map(|end| end.wrapping_add(late));
            if last.is_none() && late != 0 {
                return Ok(false);
            }
        }
        let opposite = kept.by != counter.by;
        // `kept` ends this far from where it starts.
        let (more, less) = match opposite {
            true => (
                (counter.start, number(&self.c.body, counter.start)),
                (end, last),
            ),
            false => (
                (end, last),
                (counter.start, number(&self.c.body, counter.start)),
            ),
        };
        let bound = match (more, less) {
            ((_, Some(more)), (_, Some(less))) => {
                let passes = more.wrapping_sub(less);
                let wide = kind == TypeKind::I64;
                let passes = if wide {
                    passes
                } else {
                    i64::from(passes as i32)
                };
                let passes = integer_value(&mut self.c.body, integer_literal(passes))?;
                self.sum_ahead(loop_id, kept.start, passes, kind)?
            }
            ((more, None), (_, Some(0))) => match self.whole_of(more, kept.start, kind) {
                Some(whole) => whole,
                None => self.sum_ahead(loop_id, kept.start, more, kind)?,
            },
            ((more, _), (less, _)) if more.is(ValueKind::Temp) && less.is(ValueKind::Temp) => {
                let passes = self.emit_ahead(loop_id, BinaryOp::Sub, [more, less], kind)?;
                self.sum_ahead(loop_id, kept.start, passes, kind)?
            }
            _ => return Ok(false),
        };
        let read = Value::temp(if stepped { kept.next } else { kept.phi });
        if test.is_branch {
            let mut compare = make_instruction(Opcode::Compare, Type::scalar(kind));
            compare.sub = ComparePredicate::Ne.0;
            compare.ops = [read, bound, Value::none()];
            let block = self.c.block_of[test.id as usize];
            let mut at = previous_in_block(&self.c.body, block, test.id);
            let truth = Type::scalar(TypeKind::I64);
            let result = self.c.emit_after(block, &mut at, compare, truth)?;
            self.c.body.instructions[test.id as usize].ops[0] = result;
        } else {
            let compare = &mut self.c.body.instructions[test.id as usize];
            compare.ops[test.side] = read;
            compare.ops[1 - test.side] = bound;
        }
        Ok(true)
    }

    /// `whole` of the difference `whole - part`, if `v` is one.
    fn whole_of(&self, v: Value, part: Value, kind: TypeKind) -> Option<Value> {
        let body = &*self.c.body;
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return None;
        }
        let made = &body.instructions[body.temps[v.index as usize].def as usize];
        (made.op == Opcode::Binary
            && made.sub == BinaryOp::Sub.0
            && made.ops[1] == part
            && made.r#type.kind() == kind)
            .then_some(made.ops[0])
    }

    fn sum_ahead(
        &mut self,
        loop_id: u32,
        from: Value,
        passes: Value,
        kind: TypeKind,
    ) -> Result<Value, BadAlloc> {
        let zero =
            from.is(ValueKind::Integer) && self.c.body.literals[from.index as usize].low == 0;
        if zero {
            return Ok(passes);
        }
        self.emit_ahead(loop_id, BinaryOp::Add, [from, passes], kind)
    }

    /// Emits an instruction at the end of the block in front of the loop.
    fn emit_ahead(
        &mut self,
        loop_id: u32,
        op: BinaryOp,
        [a, b]: [Value; 2],
        kind: TypeKind,
    ) -> Result<Value, BadAlloc> {
        let preheader = self.forest.loops[loop_id as usize].preheader;
        let mut inst = make_instruction(Opcode::Binary, Type::scalar(kind));
        inst.sub = op.0;
        inst.ops = [a, b, Value::none()];
        let last = self.c.body.blocks[preheader as usize].last;
        let mut at = previous_in_block(&self.c.body, preheader, last);
        self.c
            .emit_after(preheader, &mut at, inst, Type::scalar(kind))
    }
}
