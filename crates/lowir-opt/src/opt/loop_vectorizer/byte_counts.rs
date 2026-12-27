//! Counting the bytes that a test holds for.
//!
//! A counter is four or eight bytes wide, and lanes of that width would take
//! only four or two bytes of the text at once. The test itself needs lanes of
//! one byte. So sixteen bytes are tested together, the lanes that hold keep
//! what one byte adds, and `psadbw` adds those up to one sum for each half of
//! the register. These are the lanes of the counter while the loop runs.
use super::*;

/// A sum that adds a small constant for each byte that passes a test.
#[derive(Clone, Copy)]
pub(super) struct ByteCount {
    /// The comparison of a byte.
    test: InstId,
    /// The value between the comparison and the sum: the comparison as an
    /// integer of the sum's type, or the sum with the constant added.
    between: TempId,
    /// What a byte adds, and whether it does so where the comparison holds.
    by: i64,
    holds: bool,
}

impl LoopVectorizer<'_, '_> {
    /// Reads the reductions as counts of bytes if all of them are.
    pub(super) fn read_byte_counts(&mut self) -> Result<(), BadAlloc> {
        self.counts.clear();
        if is_wasm(self.c.program().target)
            || is_aarch64(self.c.program().target)
            || !self.lane_cells.is_empty()
        {
            return Ok(());
        }
        for k in 0..self.reductions.len() {
            let Some(count) = self.byte_count(&self.reductions[k]) else {
                self.counts.clear();
                return Ok(());
            };
            vector::push(&mut self.counts, count)?;
        }
        Ok(())
    }

    fn byte_count(&self, r: &Reduction) -> Option<ByteCount> {
        let p = self.body();
        if r.op != BinaryOp::Add
            || !matches!(
                r.r#type.kind(),
                TypeKind::I32 | TypeKind::U32 | TypeKind::I64
            )
            || r.load != kNoId
            || r.store != kNoId
        {
            return None;
        }
        let made = |v: Value| self.in_body(v).then(|| r!(p, temps, v.index).def);
        let next = r!(p, instructions, r!(p, temps, r.next).def);
        let (tested, between, by, holds) = if r.conditional {
            let left = next.ops[1] == Value::temp(r.phi);
            let by = (r.operand.is(ValueKind::Integer))
                .then(|| r!(p, literals, r.operand.index).low as i64)?;
            (next.ops[0], next.ops[1 + usize::from(left)], by, !left)
        } else {
            let part = r!(p, instructions, made(r.operand)?);
            let converts = part.op == Opcode::Convert
                && matches!(ConvertOp(part.sub), ConvertOp::ZExt | ConvertOp::Trunc);
            let tested = if converts { part.ops[0] } else { r.operand };
            (tested, r.operand, 1, true)
        };
        let id = made(tested)?;
        let test = r!(p, instructions, id);
        if test.op != Opcode::Compare
            || lane_bytes(test.r#type) != 1
            || !test.r#type.is_integer()
            || !(1..=0xff).contains(&by)
        {
            return None;
        }
        // Nothing else in the loop reads a step of the sum.
        let steps = [r.phi, r.next, tested.index, between.index];
        let step = |v: &Value| v.is(ValueKind::Temp) && steps.contains(&v.index);
        let own = |id: InstId| steps[1..].contains(&r!(p, instructions, id).result);
        let read = |&id: &InstId| !own(id) && r!(p, instructions, id).ops.iter().any(step);
        (!self.code.iter().any(read)).then_some(ByteCount {
            test: id,
            between: between.index,
            by,
            holds,
        })
    }

    /// Marks what the step `inst` of a count needs. False if it is none.
    pub(super) fn mark_byte_count(&mut self, id: InstId) -> bool {
        let made = r!(self.body(), instructions, id).result;
        for k in 0..self.counts.len() {
            let count = self.counts[k];
            if id == count.test {
                let test = r!(self.body(), instructions, id);
                self.mark(test.ops[0], true);
                self.mark(test.ops[1], true);
                return true;
            }
            if made == self.reductions[k].next || made == count.between {
                return true;
            }
        }
        false
    }

    pub(super) fn counts_into(&self, sum: TempId) -> Option<usize> {
        (0..self.counts.len()).find(|&k| self.reductions[k].next == sum)
    }

    /// Adds the lanes that pass the test of count `k` to its two sums.
    pub(super) fn widen_byte_count(&mut self, k: usize) -> Result<(), BadAlloc> {
        let (count, r) = (self.counts[k], self.reductions[k]);
        let test = r!(self.body(), instructions, count.test);
        let mut swapped = false;
        let mask = self.widen_mask(&test, &mut swapped)?;
        let by = self.literal(count.by)?;
        let by = self.broadcast(by, Type::scalar(TypeKind::U8))?;
        let keep = match count.holds != swapped {
            true => VectorOp::Pand,
            false => VectorOp::Pandn,
        };
        let kept = self.vector(keep, mask, by, -1)?;
        let zero = self.literal(0)?;
        let zero = self.broadcast(zero, Type::scalar(TypeKind::I32))?;
        let added = self.vector(VectorOp::Psadbw, kept, zero, -1)?;
        let sum = self.wides[r.phi as usize];
        self.wides[r.next as usize] = self.vector(VectorOp::Paddq, sum, added, -1)?;
        Ok(())
    }

    /// The sum of both halves, as far as the counter's type keeps it.
    pub(super) fn total_count(&mut self, r: &Reduction) -> Result<Value, BadAlloc> {
        let sums = self.wides[r.next as usize];
        let upper = self.vector(VectorOp::Pshufd, sums, Value::none(), 0x4e)?;
        let sum = self.vector(VectorOp::Paddq, sums, upper, -1)?;
        let whole = lane_bytes(r.r#type) == 8;
        let taken = match whole {
            true => VectorOp::Toi64,
            false => VectorOp::Toi32,
        };
        let total = self.vector(taken, sum, Value::none(), -1)?;
        if r.r#type.kind() != TypeKind::U32 {
            return Ok(total);
        }
        let mut copy = make_instruction(Opcode::Copy, r.r#type);
        copy.ops[0] = total;
        self.emit(copy, r.r#type)
    }
}
