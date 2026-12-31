//! Terms that cancel in a chain of exclusive ors.
//!
//! The order of the terms does not matter, and one that is there twice is gone.
//! A hash function ends that way: `a ^ b ^ c ^ d`, where the last step before
//! made `b` with `^ a`. Then `a` is not needed, nor what was done to it last.
use super::*;

/// How many terms a chain can have.
const TERMS: usize = 8;

impl Simplifier<'_, '_> {
    /// Leaves out the pairs of equal terms of the chain that ends with `id`,
    /// and tells whether there were any.
    pub(super) fn cancel_xor_terms(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let last = *self.inst(id);
        let ty = last.r#type;
        if BinaryOp(last.sub) != BinaryOp::Xor || self.c.level < 2 || !ty.is_integer() {
            return Ok(false);
        }
        // Only values cancel. Constants are for folding: a chain without any
        // term left becomes `0 ^ 0`, and this rule must not take that again.
        // The first `known` of them are terms; the others are not looked at yet.
        let mut terms = [Value::none(); TERMS];
        terms[..2].copy_from_slice(&last.ops[..2]);
        let (mut known, mut n, mut cancelled) = (0, 2, false);
        while known < n {
            let v = terms[known];
            // A step that something else reads as well has to stay.
            let step = self.producer_view(v).filter(|step| {
                step.op == Opcode::Binary
                    && BinaryOp(step.sub) == BinaryOp::Xor
                    && step.r#type == ty
                    && self.uses.get(v.index as usize) == Some(&1)
            });
            if let Some(step) = step
                && n < TERMS
            {
                terms.copy_within(known + 1..n, known + 2);
                terms[known..known + 2].copy_from_slice(&step.ops[..2]);
                n += 1;
            } else if let Some(same) = terms[..known].iter().position(|&term| term == v)
                && v.is(ValueKind::Temp)
            {
                terms.copy_within(known + 1..n, known);
                terms.copy_within(same + 1..n - 1, same);
                (known, n, cancelled) = (known - 1, n - 2, true);
            } else {
                known += 1;
            }
        }
        if !cancelled {
            return Ok(false);
        }
        let zero = self.literal(integer_constant(ty, Literal { low: 0, high: 0 }))?;
        terms[n..].fill(zero);
        let mut sum = terms[0];
        for &term in &terms[1..n.max(2) - 1] {
            sum = self.binary_before(block, prev, id, BinaryOp::Xor, [sum, term])?;
        }
        let ops = [sum, terms[n.max(2) - 1]];
        for (old, new) in last.ops.into_iter().zip(ops) {
            self.count_reader(old, new);
        }
        self.inst_mut(id).ops[..2].copy_from_slice(&ops);
        Ok(true)
    }
}
