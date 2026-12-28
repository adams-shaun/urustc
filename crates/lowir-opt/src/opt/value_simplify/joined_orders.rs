//! Tests of a small number that is one of several.
//!
//! An order of two values is a number, `(a > b) - (a < b)`. Whoever compares
//! by a second key where the first ones are equal joins two such numbers and
//! asks whether the result is `-1`. Each input can answer that by itself, and
//! for an order the answer is one comparison. So the join is one of answers,
//! and no number is made.
use super::*;

/// What an input says to a test: a truth of 64 bits that exists, or a
/// comparison to make behind the instruction that defines the input.
#[derive(Clone, Copy)]
enum Answer {
    Known(Value),
    Asked(Type, ComparePredicate, [Value; 2]),
}

/// A test of `x` against the constant `y`.
#[derive(Clone, Copy)]
struct Question {
    ty: Type,
    pred: ComparePredicate,
    y: Constant,
}

/// What a test becomes: an operation, its kind and its operands.
type Operation = (Opcode, u8, [Value; 3]);

/// How many inputs a join may have.
const INPUTS: usize = 8;

impl Simplifier<'_, '_> {
    /// Whether the number that `def` joins or selects may answer the test `id`
    /// ahead of it.
    pub(super) fn may_answer_ahead(&self, id: InstId, def: &Instruction) -> bool {
        let known = match def.op {
            Opcode::Select => self.reads_once(def.result),
            Opcode::Phi => def.extra_count as usize <= 2 * INPUTS,
            _ => false,
        };
        known && def.r#type == self.inst(id).r#type
    }

    fn reads_once(&self, temp: TempId) -> bool {
        self.uses.get(temp as usize) == Some(&1)
    }

    /// Lets the inputs of a number answer the tests that `may_answer_ahead`
    /// found. The walk is over, so instructions may go anywhere.
    pub(super) fn answer_ahead(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for id in mem::take(&mut self.asked) {
            let test = *self.inst(id);
            let gone = |v: &Value| !v.is(ValueKind::None);
            if test.op != Opcode::Compare || self.repl.get(test.result as usize).is_some_and(gone) {
                continue;
            }
            let ty = test.r#type;
            let mut y = integer_constant(ty, integer_literal(0));
            if !self.constant(test.ops[1], ty, &mut y) {
                continue;
            }
            let pred = ComparePredicate(test.sub);
            let question = Question { ty, pred, y };
            let Some(def) = self.producer(test.ops[0]).filter(|def| def.r#type == ty) else {
                continue;
            };
            let answer = match def.op {
                Opcode::Phi => self.answer_join(id, &def, question)?,
                Opcode::Select => self.answer_select(&def, question)?,
                _ => None,
            };
            let Some((op, sub, ops)) = answer else {
                continue;
            };
            let test = self.inst_mut(id);
            test.op = op;
            test.sub = sub;
            // A comparison keeps the type of what it reads.
            if op != Opcode::Compare {
                test.r#type = Type::scalar(TypeKind::I64);
            }
            test.ops = ops;
            changed = true;
        }
        Ok(changed)
    }

    fn answer_join(
        &mut self,
        id: InstId,
        join: &Instruction,
        question: Question,
    ) -> Result<Option<Operation>, BadAlloc> {
        let first = join.extra_first as usize;
        let count = join.extra_count as usize;
        let mut answers = [Answer::Known(Value::none()); INPUTS];
        let mut pairs = [Value::none(); 2 * INPUTS];
        pairs[..count].copy_from_slice(&self.body().operands[first..first + count]);
        for (pair, answer) in pairs[..count].as_chunks::<2>().0.iter().zip(&mut answers) {
            match self.answer(pair[1], question)? {
                Some(found) => *answer = found,
                None => return Ok(None),
            }
        }
        let copy = |truth| Some((Opcode::Copy, 0, [truth, Value::none(), Value::none()]));
        let truth = |answer: &Answer| match *answer {
            Answer::Known(v) if v.is(ValueKind::Integer) => {
                Some((v, self.body().literals[v.index as usize].low))
            }
            _ => None,
        };
        if let Some((all, low)) = truth(&answers[0])
            && answers[..count / 2]
                .iter()
                .all(|a| truth(a).is_some_and(|t| t.1 == low))
        {
            return Ok(copy(all));
        }
        if !self.reads_once(join.result) || self.is_branched_on(id) {
            return Ok(None);
        }
        for k in 0..count / 2 {
            let input = pairs[2 * k + 1];
            pairs[2 * k + 1] = self.give(input, answers[k])?;
        }
        let ty = Type::scalar(TypeKind::I64);
        let mut phi = make_instruction(Opcode::Phi, ty);
        phi.location = join.location;
        phi.extra_first = append_operands(self.body_mut(), &pairs[..count], count as u32)?;
        phi.extra_count = count as u32;
        let number = self.body().temps[join.result as usize].def;
        let block = self.c.block_of[number as usize];
        Ok(copy(self.c.emit_after(block, &mut { kNoId }, phi, ty)?))
    }

    /// Whether only the branch behind it reads the test `id`. Such a test is
    /// left to jump threading, which gives each input its own way.
    fn is_branched_on(&self, id: InstId) -> bool {
        let body = self.body();
        let truth = self.inst(id).result;
        let last = body.blocks[self.c.block_of[id as usize] as usize].last;
        let end = &body.instructions[last as usize];
        self.reads_once(truth) && end.op == Opcode::Branch && end.ops[0] == Value::temp(truth)
    }

    fn answer_select(
        &mut self,
        select: &Instruction,
        question: Question,
    ) -> Result<Option<Operation>, BadAlloc> {
        let [flag, x, y] = select.ops;
        let mut numbers = [question.y; 2];
        if self.constant(x, question.ty, &mut numbers[0])
            && self.constant(y, question.ty, &mut numbers[1])
        {
            return Ok(match self.answer_either(flag, numbers, question)? {
                Some(Answer::Known(v)) => {
                    Some((Opcode::Copy, 0, [v, Value::none(), Value::none()]))
                }
                Some(Answer::Asked(..)) | None => None,
            });
        }
        let (Some(a), Some(b)) = (self.answer(x, question)?, self.answer(y, question)?) else {
            return Ok(None);
        };
        let (a, b) = (self.give(x, a)?, self.give(y, b)?);
        Ok(Some((Opcode::Select, 0, [flag, a, b])))
    }

    /// What `v` says to the question, if at most one comparison tells it.
    fn answer(&mut self, v: Value, question: Question) -> Result<Option<Answer>, BadAlloc> {
        let Question { ty, pred, y } = question;
        let mut x = y;
        if self.constant(v, ty, &mut x) {
            let mut truth = y;
            return Ok(match fold_compare(pred, ty, &x, &y, &mut truth)? {
                true => Some(Answer::Known(self.literal(truth)?)),
                false => None,
            });
        }
        let Some(def) = self.producer(v) else {
            return Ok(None);
        };
        if def.op == Opcode::Convert
            && matches!(ConvertOp(def.sub), ConvertOp::Trunc | ConvertOp::ZExt)
            && def.ops[0].is(ValueKind::Temp)
        {
            let numbers = [1, 0].map(|number| integer_constant(ty, integer_literal(number)));
            if self.boolean(def.ops[0], 0) {
                return self.answer_either(def.ops[0], numbers, question);
            }
        }
        // A comparison is only worth it if the number is not needed any more.
        let once = self.reads_once(def.result);
        if def.op == Opcode::Select && def.r#type == ty && once {
            let mut numbers = [y; 2];
            let known = self.constant(def.ops[1], ty, &mut numbers[0])
                && self.constant(def.ops[2], ty, &mut numbers[1]);
            return match known {
                true => self.answer_either(def.ops[0], numbers, question),
                false => Ok(None),
            };
        }
        Ok(match self.order_test(&def, ty, pred, &y)? {
            Some(OrderTest::Truth(truth)) => {
                Some(Answer::Known(self.literal(truth_constant(truth))?))
            }
            Some(OrderTest::Pair(ty, pred, pair)) if once => Some(Answer::Asked(ty, pred, pair)),
            _ => None,
        })
    }

    /// The answer of one of two numbers, the first one if `flag` is not zero.
    fn answer_either(
        &mut self,
        flag: Value,
        numbers: [Constant; 2],
        Question { ty, pred, y }: Question,
    ) -> Result<Option<Answer>, BadAlloc> {
        let mut truths = [y; 2];
        for (number, truth) in numbers.iter().zip(&mut truths) {
            if !fold_compare(pred, ty, number, &y, truth)? {
                return Ok(None);
            }
        }
        let [a, b] = truths.map(|truth| truth.bits.low != 0);
        if a == b {
            return Ok(Some(Answer::Known(self.literal(truths[0])?)));
        }
        if !flag.is(ValueKind::Temp) {
            return Ok(None);
        }
        let kind = self.body().temps[flag.index as usize].r#type;
        if !kind.is_integer() {
            return Ok(None);
        }
        if a && kind.kind() == TypeKind::I64 && self.boolean(flag, 0) {
            return Ok(Some(Answer::Known(flag)));
        }
        let zero = self.literal(integer_constant(kind, integer_literal(0)))?;
        let differs = match a {
            true => ComparePredicate::Ne,
            false => ComparePredicate::Eq,
        };
        Ok(Some(Answer::Asked(kind, differs, [flag, zero])))
    }

    /// The truth of an answer. A comparison goes right behind the definition
    /// of the input, where its operands are known.
    fn give(&mut self, input: Value, answer: Answer) -> Result<Value, BadAlloc> {
        let (ty, pred, [a, b]) = match answer {
            Answer::Known(truth) => return Ok(truth),
            Answer::Asked(ty, pred, pair) => (ty, pred, pair),
        };
        let def = self.body().temps[input.index as usize].def;
        let block = self.c.block_of[def as usize];
        let mut compare = make_instruction(Opcode::Compare, ty);
        compare.sub = pred.0;
        compare.ops = [a, b, Value::none()];
        compare.location = self.inst(def).location;
        let truth = Type::scalar(TypeKind::I64);
        self.c.emit_after(block, &mut { def }, compare, truth)
    }
}
