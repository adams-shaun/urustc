//! Ranges of values that several paths join.
//!
//! A branch may tell on each path what a number is at most, and the paths then
//! meet in a phi. The number is in the range that covers all of them, wherever
//! the phi is read.
use super::super::lowir_types_h::integer_bits;
use super::bounds::range_of;
use super::*;

/// How many blocks up from an edge a branch may be.
const kBlocksUp: usize = 3;
/// A phi of more paths than this has no range from its edges.
const kPaths: u32 = 4;

impl Simplifier<'_, '_> {
    /// Records the ranges of the integers that meet in `block`.
    pub(super) fn bound_phis(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        let mut at = self.body().blocks[block as usize].first;
        while let Some(phi) = self.body().instructions.get(at as usize) {
            if phi.op != Opcode::Phi {
                break;
            }
            let (next, result) = (phi.next, phi.result);
            if let Some(range) = self.range_of_phi(block, phi) {
                vector::push(&mut self.bounds, (result, range))?;
            }
            at = next;
        }
        Ok(())
    }

    /// The range of `phi` if a branch bounds all of its values that are not
    /// constants.
    fn range_of_phi(&self, block: BlockId, phi: &Instruction) -> Option<(u64, u64)> {
        let bits = integer_bits(phi.r#type.kind());
        if !phi.r#type.is_integer() || !(8..=64).contains(&bits) || phi.extra_count > 2 * kPaths {
            return None;
        }
        let body = self.body();
        let first = phi.extra_first as usize;
        let row = &body.operands[first..first + (phi.extra_count & !1) as usize];
        let all = u64::MAX >> (64 - bits);
        let (mut least, mut most, mut tested) = (all, 0, false);
        for pair in row.as_chunks::<2>().0 {
            let range = match pair[1].kind {
                ValueKind::Integer => {
                    let n = body.literals[pair[1].index as usize].low & all;
                    (n, n)
                }
                ValueKind::Temp => {
                    tested = true;
                    self.range_at_edge(pair[0].index, block, pair[1], bits)?
                }
                _ => return None,
            };
            (least, most) = (least.min(range.0), most.max(range.1));
        }
        (tested && (least, most) != (0, all)).then_some((least, most))
    }

    /// The range of `value` where `from` goes on to `to`, by the nearest branch
    /// that tests it on the only way there.
    fn range_at_edge(
        &self,
        mut from: BlockId,
        mut to: BlockId,
        value: Value,
        bits: u32,
    ) -> Option<(u64, u64)> {
        let (body, cfg) = (self.body(), &self.c.cfg);
        for _ in 0..kBlocksUp {
            let end = &body.instructions[body.blocks.get(from as usize)?.last as usize];
            if end.op == Opcode::Branch
                && end.ops[1].index != end.ops[2].index
                && let Some(test) = self.producer_view(end.ops[0])
                && test.op == Opcode::Compare
                && test.ops[0] == value
                && test.ops[1].is(ValueKind::Integer)
                && integer_bits(test.r#type.kind()) == bits
            {
                let pred = ComparePredicate(test.sub);
                let pred = match end.ops[1].index == to {
                    true => pred,
                    false => inverted(pred),
                };
                let limit = body.literals[test.ops[1].index as usize].low;
                if let Some(range) = range_of(pred, limit, bits) {
                    return Some(range);
                }
            }
            let [only] = cfg.pred.row_slice(from) else {
                return None;
            };
            (from, to) = (*only, from);
        }
        None
    }

    /// The bits that `x` can have if it is a sum or a difference with a value
    /// that a branch bounds. Its range tells more than the bits it is made of.
    pub(super) fn bits_of_sum(&self, x: Value, ty: Type) -> Result<u64, BadAlloc> {
        let bounded = |v: Value| {
            v.is(ValueKind::Temp) && self.tested().iter().any(|bound| bound.0 == v.index)
        };
        let sums = self.producer_view(x).is_some_and(|def| {
            def.op == Opcode::Binary
                && matches!(BinaryOp(def.sub), BinaryOp::Add | BinaryOp::Sub)
                && (bounded(def.ops[0]) || bounded(def.ops[1]))
        });
        if !sums {
            return Ok(u64::MAX);
        }
        let range = unsigned_range(self.body(), self.parameters(), x, ty, self.tested())?;
        Ok(range.map_or(u64::MAX, |(_, most)| match most {
            0 => 0,
            _ => u64::MAX >> most.leading_zeros(),
        }))
    }

    /// `x - (x & 7)` is `x & ~7`, which says more: how far it can go.
    pub(super) fn clear_rest(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let whole = *self.inst(id);
        let Some(rest) = self.producer_view(whole.ops[1]) else {
            return Ok(false);
        };
        if rest.op != Opcode::Binary
            || BinaryOp(rest.sub) != BinaryOp::And
            || rest.r#type != whole.r#type
            || rest.ops[0] != whole.ops[0]
            || !rest.ops[1].is(ValueKind::Integer)
            || whole.r#type.kind() == TypeKind::I128
        {
            return Ok(false);
        }
        let mask = self.body().literals[rest.ops[1].index as usize].low;
        let others = normalize_integer(
            whole.r#type,
            Literal {
                low: !mask,
                high: 0,
            },
        );
        let others = self.literal(integer_constant(whole.r#type, others))?;
        let slot = self.inst_mut(id);
        slot.sub = BinaryOp::And.0;
        slot.ops[1] = others;
        slot.flags = 0;
        self.count_reader(whole.ops[1], others);
        Ok(true)
    }

    /// The answer of the test `x pred y` at the end of a loop of one block, if
    /// the first round already leaves. There is no other round then.
    pub(super) fn leaves_at_once(
        &self,
        test: &Instruction,
        (pred, x, y): (ComparePredicate, Value, Value),
    ) -> Result<Option<bool>, BadAlloc> {
        let block = self.current_block;
        let body = self.body();
        let end = &body.instructions[body.blocks[block as usize].last as usize];
        if end.op != Opcode::Branch
            || end.ops[0] != Value::temp(test.result)
            || (end.ops[1].index == block) == (end.ops[2].index == block)
        {
            return Ok(None);
        }
        let leaves = end.ops[2].index == block;
        let (x, y) = match (
            self.range_in_first_round(x, test.r#type)?,
            self.range_in_first_round(y, test.r#type)?,
        ) {
            (Some(x), Some(y)) => (x, y),
            _ => return Ok(None),
        };
        let truth = match pred {
            ComparePredicate::Ult if x.0 >= y.1 => false,
            ComparePredicate::Ult if x.1 < y.0 => true,
            ComparePredicate::Ule if x.0 > y.1 => false,
            ComparePredicate::Ule if x.1 <= y.0 => true,
            ComparePredicate::Ugt if x.1 <= y.0 => false,
            ComparePredicate::Ugt if x.0 > y.1 => true,
            ComparePredicate::Uge if x.1 < y.0 => false,
            ComparePredicate::Uge if x.0 >= y.1 => true,
            _ => return Ok(None),
        };
        Ok((truth == leaves).then_some(truth))
    }

    /// The range of `v` in the first round of the loop that the current block
    /// is: that of a value from outside, or of a step from the value that the
    /// loop starts with.
    fn range_in_first_round(&self, v: Value, ty: Type) -> Result<Option<(u64, u64)>, BadAlloc> {
        let range = |v| unsigned_range(self.body(), self.parameters(), v, ty, self.tested());
        let Some(def) = self.producer_view(v) else {
            return range(v);
        };
        let here = |v: Value| {
            let def = self.body().temps[v.index as usize].def as usize;
            self.c.block_of.get(def) == Some(&self.current_block)
        };
        if !here(v) {
            return range(v);
        }
        if def.op != Opcode::Binary
            || BinaryOp(def.sub) != BinaryOp::Add
            || def.r#type != ty
            || !def.ops[0].is(ValueKind::Temp)
            || !def.ops[1].is(ValueKind::Integer)
            || !here(def.ops[0])
        {
            return Ok(None);
        }
        let Some(phi) = self
            .producer_view(def.ops[0])
            .filter(|phi| phi.op == Opcode::Phi && phi.extra_count == 4)
        else {
            return Ok(None);
        };
        let row = &self.body().operands[phi.extra_first as usize..][..4];
        let start = match row[0].index == self.current_block {
            true => row[3],
            false => row[1],
        };
        let Some((least, most)) = range(start)? else {
            return Ok(None);
        };
        let by = self.body().literals[def.ops[1].index as usize].low;
        let all = u64::MAX >> (64 - integer_bits(ty.kind()));
        Ok(most
            .checked_add(by & all)
            .filter(|&most| most <= all)
            .map(|most| (least + (by & all), most)))
    }
}
