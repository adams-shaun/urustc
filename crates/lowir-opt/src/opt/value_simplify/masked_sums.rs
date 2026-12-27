//! Sums of which a mask keeps the lowest bits only.
//!
//! No carry goes down, so these bits depend on the same bits of the terms. A
//! constant term without any of them is left out, and `c - x` where `c` has all
//! of them has the bits of `x` inverted.
use super::*;

/// How many sums below one another are looked at.
const DEPTH: u32 = 3;

/// Where new operations go: before instruction `id` of `block`.
type Place<'a> = (BlockId, &'a mut InstId, InstId);

impl Simplifier<'_, '_> {
    /// Simplifies the sum that the mask `id` reads, and tells whether it did.
    pub(super) fn simplify_masked_sum(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let mask = *self.inst(id);
        let ty = mask.r#type;
        if BinaryOp(mask.sub) != BinaryOp::And
            || self.c.level < 3
            || !ty.is_integer()
            || ty.kind() == TypeKind::I128
            || !mask.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        // The bits up to the highest one that the mask keeps.
        let low = match self.body().literals[mask.ops[1].index as usize].low {
            0 => return Ok(false),
            kept => u64::MAX >> kept.leading_zeros(),
        };
        let Some(sum) = self.low_bits_of(&mut (block, prev, id), mask.ops[0], (ty, low), DEPTH)?
        else {
            return Ok(false);
        };
        self.inst_mut(id).ops[0] = sum;
        self.count_reader(mask.ops[0], sum);
        Ok(true)
    }

    /// A cheaper value with the bits `low` of `v`, which has one reader.
    fn low_bits_of(
        &mut self,
        place: &mut Place<'_>,
        v: Value,
        (ty, low): (Type, u64),
        depth: u32,
    ) -> Result<Option<Value>, BadAlloc> {
        let Some(sum) = self.producer_view(v).copied() else {
            return Ok(None);
        };
        let op = BinaryOp(sum.sub);
        if depth == 0
            || sum.op != Opcode::Binary
            || sum.r#type != ty
            || !matches!(op, BinaryOp::Add | BinaryOp::Sub)
            || self.uses.get(v.index as usize) != Some(&1)
        {
            return Ok(None);
        }
        let literal = |v: Value| {
            v.is(ValueKind::Integer)
                .then(|| self.body().literals[v.index as usize].low)
        };
        let [a, b, _] = sum.ops;
        let terms = match (literal(a), literal(b)) {
            (_, Some(more)) if more & low == 0 => {
                let rest = self.low_bits_of(place, a, (ty, low), depth - 1)?;
                return Ok(Some(rest.unwrap_or(a)));
            }
            (Some(from), None) if op == BinaryOp::Sub && from & low == low => {
                let (block, prev, id) = place;
                return self
                    .binary_before(*block, prev, *id, BinaryOp::Xor, [b, a])
                    .map(Some);
            }
            _ => {
                let a = self.low_bits_of(place, a, (ty, low), depth - 1)?;
                (a, self.low_bits_of(place, b, (ty, low), depth - 1)?)
            }
        };
        if terms == (None, None) {
            return Ok(None);
        }
        let terms = [terms.0.unwrap_or(a), terms.1.unwrap_or(b)];
        let (block, prev, id) = place;
        self.binary_before(*block, prev, *id, op, terms).map(Some)
    }
}
