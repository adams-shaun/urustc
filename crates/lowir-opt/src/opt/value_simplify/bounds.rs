//! Tests of an integer against constants: what an edge proves an integer at
//! most, a test of a product as a test of its factor, and a test that the next
//! one makes needless.
use super::*;

/// The unsigned integers of `bits` bits for which `value pred limit` holds,
/// where they are one range.
pub(super) fn range_of(pred: ComparePredicate, limit: u64, bits: u32) -> Option<(u64, u64)> {
    let most = u64::MAX >> (64 - bits);
    let limit = limit & most;
    match pred {
        ComparePredicate::Eq => Some((limit, limit)),
        ComparePredicate::Ne if limit == 0 => Some((1, most)),
        ComparePredicate::Ne if limit == most => Some((0, most - 1)),
        ComparePredicate::Ult if limit > 0 => Some((0, limit - 1)),
        ComparePredicate::Ule => Some((0, limit)),
        ComparePredicate::Ugt if limit < most => Some((limit + 1, most)),
        ComparePredicate::Uge => Some((limit, most)),
        _ => None,
    }
}

impl Simplifier<'_, '_> {
    /// Records the range that the edge into the current block says `value` is in.
    pub(super) fn bound_at_edge(
        &mut self,
        ty: Type,
        pred: ComparePredicate,
        value: Value,
        limit: u64,
    ) -> Result<(), BadAlloc> {
        let bits = super::super::lowir_types_h::integer_bits(ty.kind());
        if !(1..=64).contains(&bits) || !self.has_width(value, bits) {
            return Ok(());
        }
        match range_of(pred, limit, bits) {
            Some(range) => vector::push(&mut self.bounds, (value.index, range)),
            None => Ok(()),
        }
    }
    /// Records what the edge says where the branch tests two comparisons at
    /// once: `a & b` holds with both, and `a | b` fails with both.
    pub(super) fn bounds_of_both(&mut self, test: Value, taken: bool) -> Result<(), BadAlloc> {
        let joined = if taken { BinaryOp::And } else { BinaryOp::Or };
        let Some(both) = self
            .producer_view(test)
            .filter(|def| def.op == Opcode::Binary && BinaryOp(def.sub) == joined)
        else {
            return Ok(());
        };
        for part in [both.ops[0], both.ops[1]] {
            let Some(test) = self
                .producer_view(part)
                .filter(|def| def.op == Opcode::Compare && def.ops[1].is(ValueKind::Integer))
                .copied()
            else {
                continue;
            };
            let pred = ComparePredicate(test.sub);
            let pred = if taken { pred } else { inverted(pred) };
            let limit = self.body().literals[test.ops[1].index as usize].low;
            self.bound_at_edge(test.r#type, pred, test.ops[0], limit)?;
        }
        Ok(())
    }
    /// The most `v` can be in the current block.
    pub(super) fn upper_bound(&self, v: Value, r#type: Type) -> u64 {
        let own = self.has_width(v, super::super::lowir_types_h::integer_bits(r#type.kind()));
        let tested = self.tested().iter();
        tested
            .filter(|bound| own && bound.0 == v.index)
            .fold(self.possible_bits(v, r#type, 0), |most, bound| {
                most.min(bound.1.1)
            })
    }
    /// Whether `v` is a computed integer of `bits` bits, and not one of another
    /// width that is read as such.
    fn has_width(&self, v: Value, bits: u32) -> bool {
        v.is(ValueKind::Temp) && {
            let ty = self.body().temps[v.index as usize].r#type;
            super::super::lowir_types_h::integer_bits(ty.kind()) == bits
        }
    }
    /// What the innermost edges to the current block say.
    pub(super) fn tested(&self) -> &[Tested] {
        &self.bounds[self.bounds.len().saturating_sub(kBounds)..]
    }
    /// Whether `v * factor` keeps its bits in the current block, read as
    /// unsigned numbers.
    pub(super) fn product_fits(&self, v: Value, r#type: Type, factor: u64) -> bool {
        let bits = super::super::lowir_types_h::integer_bits(r#type.kind());
        self.upper_bound(v, r#type) <= (u64::MAX >> (64 - bits)) / factor
    }
    /// Whether the facts of `product` say that it keeps its bits, read as
    /// unsigned numbers.
    fn stated_to_fit(product: &Instruction) -> bool {
        product.flags & IF_EXACT.0 != 0
            || (product.flags & IF_NO_WRAP.0 != 0 && is_unsigned(product.r#type.kind()))
    }
    /// `n * c / d` is `n * (c / d)` where the product does not wrap and `d`
    /// divides `c`; so is a shift.
    pub(super) fn undo_scaling(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let divide = self.inst(id);
        let (ty, op) = (divide.r#type, BinaryOp(divide.sub));
        // The distance of two pointers is a pointer's bits.
        let address = 8 * self.body().pointer_type().pointer_bytes();
        let distance = |def: &&Instruction| {
            def.op == Opcode::Copy
                && def.r#type.is_pointer()
                && super::super::lowir_types_h::integer_bits(ty.kind()) == address
        };
        let mut scaled = self.producer_view(divide.ops[0]);
        if let Some(copied) = scaled.filter(distance) {
            scaled = self.producer_view(copied.ops[0]);
        }
        let Some(product) = scaled else {
            return Ok(false);
        };
        if product.op != Opcode::Binary
            || BinaryOp(product.sub) != BinaryOp::Mul
            || product.r#type != ty
            || ty.kind() == TypeKind::I128
            || !product.ops[0].is(ValueKind::Temp)
            || !product.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let (divide, product) = (*divide, *product);
        let bits = super::super::lowir_types_h::integer_bits(ty.kind());
        let literal = |v: Value| self.body().literals[v.index as usize].low;
        let (by, factor) = (literal(divide.ops[1]), literal(product.ops[1]));
        let shifts = matches!(op, BinaryOp::Shr | BinaryOp::UShr);
        let by = match shifts {
            true if by < u64::from(bits) - 1 => 1u64 << by,
            true => return Ok(false),
            false => by,
        };
        // Both are positive at either signedness of the type.
        if by == 0 || factor == 0 || (by | factor) >> (bits - 1) != 0 || factor % by != 0 {
            return Ok(false);
        }
        let unsigned = matches!(op, BinaryOp::UDiv | BinaryOp::UShr);
        let fits = product.flags & IF_NO_WRAP.0 != 0 && unsigned == is_unsigned(ty.kind());
        let within = unsigned
            && (Self::stated_to_fit(&product) || self.product_fits(product.ops[0], ty, factor));
        if !(fits || within) {
            return Ok(false);
        }
        let less = Literal {
            low: factor / by,
            high: 0,
        };
        let less = self.literal(integer_constant(ty, less))?;
        let slot = self.inst_mut(id);
        slot.ops[0] = product.ops[0];
        // A smaller part of a product keeps its bits as well.
        slot.flags = product.flags & IF_EXACT.0 | if fits { IF_NO_WRAP.0 } else { 0 };
        if factor == by {
            slot.op = Opcode::Copy;
            slot.sub = 0;
            slot.flags = 0;
            slot.ops[1] = Value::none();
        } else {
            slot.sub = BinaryOp::Mul.0;
            slot.ops[1] = less;
        }
        self.count_reader(divide.ops[0], product.ops[0]);
        Ok(true)
    }
    /// A test of `n * c`, which does not wrap here, is a test of `n`.
    pub(super) fn unscale_comparison(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let test = self.inst(id);
        let ty = test.r#type;
        let same = matches!(
            ComparePredicate(test.sub),
            ComparePredicate::Eq | ComparePredicate::Ne
        );
        // The order of an `i32` and a limit is often half of a clamp, which
        // needs the number that it goes on with.
        let kind = match ty.kind() {
            TypeKind::I32 => same,
            kind => matches!(kind, TypeKind::U32 | TypeKind::I64),
        };
        if !kind || !test.ops[1].is(ValueKind::Integer) {
            return Ok(false);
        }
        let Some(product) = self.producer_view(test.ops[0]) else {
            return Ok(false);
        };
        if product.op != Opcode::Binary || BinaryOp(product.sub) != BinaryOp::Mul {
            return Ok(false);
        }
        let (test, product) = (*test, *product);
        if product.r#type != ty
            || !product.ops[0].is(ValueKind::Temp)
            || !product.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let bits = super::super::lowir_types_h::integer_bits(ty.kind());
        let literal =
            |v: Value| self.body().literals[v.index as usize].low & (u64::MAX >> (64 - bits));
        let (limit, factor) = (literal(test.ops[1]), literal(product.ops[1]));
        // A signed product that fits is in order with `n` as far as a limit
        // that is not negative.
        let signed = product.flags & IF_NO_WRAP.0 != 0
            && !is_unsigned(ty.kind())
            && (factor | limit) >> (bits - 1) == 0;
        let fits = signed || Self::stated_to_fit(&product);
        if factor == 0 || !(fits || self.product_fits(product.ops[0], ty, factor)) {
            return Ok(false);
        }
        let limit = match ComparePredicate(test.sub) {
            ComparePredicate::Ule | ComparePredicate::Ugt => limit / factor,
            ComparePredicate::Ult | ComparePredicate::Uge => limit.div_ceil(factor),
            ComparePredicate::Le | ComparePredicate::Gt if signed => limit / factor,
            ComparePredicate::Lt | ComparePredicate::Ge if signed => limit.div_ceil(factor),
            ComparePredicate::Eq | ComparePredicate::Ne if limit.is_multiple_of(factor) => {
                limit / factor
            }
            _ => return Ok(false),
        };
        let bits = normalize_integer(
            ty,
            Literal {
                low: limit,
                high: 0,
            },
        );
        let limit = self.literal(integer_constant(ty, bits))?;
        let slot = self.inst_mut(id);
        slot.ops[0] = product.ops[0];
        slot.ops[1] = limit;
        self.count_reader(test.ops[0], product.ops[0]);
        self.changed = true;
        Ok(true)
    }
    /// A reader of `old` reads `new` instead.
    pub(super) fn count_reader(&mut self, old: Value, new: Value) {
        for (v, more) in [(old, false), (new, true)] {
            if v.is(ValueKind::Temp)
                && let Some(count) = self.uses.get_mut(v.index as usize)
                && *count != kManyReaders
            {
                *count = match more {
                    true => count.wrapping_add(1),
                    false => count.saturating_sub(1),
                };
            }
        }
    }
    /// The high half of `n * c` is not zero just when `n` exceeds how often `c`
    /// goes into the low half. The result is `n` and that limit when `cut`
    /// takes such a high half.
    pub(super) fn overflow_limit(
        &mut self,
        cut: &Instruction,
    ) -> Result<Option<(Value, Value)>, BadAlloc> {
        let word = Type::scalar(TypeKind::I64);
        if cut.r#type != word || convert_source_type(cut).kind() != TypeKind::I128 {
            return Ok(None);
        }
        let step = |v: Value, op: BinaryOp| {
            let def = self.producer_view(v)?;
            let known = def.ops[1].is(ValueKind::Integer);
            (def.op == Opcode::Binary && def.sub == op.0 && known)
                .then(|| (def.ops[0], self.body().literals[def.ops[1].index as usize]))
        };
        let product = step(cut.ops[0], BinaryOp::UShr)
            .filter(|(_, by)| by.low == 64 && by.high == 0)
            .and_then(|(shifted, _)| step(shifted, BinaryOp::Mul))
            .filter(|(_, factor)| factor.low != 0 && factor.high == 0);
        let Some((wide, factor)) = product else {
            return Ok(None);
        };
        let Some(wide) = self.producer(wide).filter(|wide| {
            wide.op == Opcode::Convert
                && ConvertOp(wide.sub) == ConvertOp::ZExt
                && convert_source_type(wide).kind() == TypeKind::I64
        }) else {
            return Ok(None);
        };
        let limit = Literal {
            low: u64::MAX / factor.low,
            high: 0,
        };
        let limit = self.literal(integer_constant(word, normalize_integer(word, limit)))?;
        Ok(Some((wide.ops[0], limit)))
    }
    /// The branch `id` on such a high half becomes one on `n`.
    pub(super) fn test_overflow(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        cut: &Instruction,
    ) -> Result<bool, BadAlloc> {
        let Some((count, limit)) = self.overflow_limit(cut)? else {
            return Ok(false);
        };
        let mut test = make_instruction(Opcode::Compare, cut.r#type);
        test.sub = ComparePredicate::Ugt.0;
        test.ops = [count, limit, Value::none()];
        test.location = cut.location;
        let at = append_instruction(self.body_mut(), test)?;
        let temp = append_temp(self.body_mut(), cut.r#type, at)?;
        self.inst_mut(at).result = temp;
        insert_after(self.body_mut(), block, *prev, at);
        *prev = at;
        self.inst_mut(id).ops[0] = Value::temp(temp);
        self.grow_facts()?;
        self.count_reader(Value::temp(cut.result), count);
        self.uses[temp as usize] = 1;
        self.changed = true;
        Ok(true)
    }
    /// The value a branch tests against a constant, and the range of it that
    /// leaves through the successor `side`.
    fn leaving_range(&self, branch: &Instruction, side: usize) -> Option<(Value, (u64, u64))> {
        let test = self.producer_view(branch.ops[0])?;
        if test.op != Opcode::Compare
            || !test.r#type.is_integer()
            || !test.ops[0].is(ValueKind::Temp)
            || !test.ops[1].is(ValueKind::Integer)
        {
            return None;
        }
        let bits = super::super::lowir_types_h::integer_bits(test.r#type.kind());
        if !(1..=64).contains(&bits) {
            return None;
        }
        let pred = ComparePredicate(test.sub);
        let pred = if side == 1 { pred } else { inverted(pred) };
        let limit = self.body().literals[test.ops[1].index as usize].low;
        Some((test.ops[0], range_of(pred, limit, bits)?))
    }
    /// `if x > 9 { exit } if x > 5 { exit }` needs only the second test. The
    /// branch that ends `block` always goes on to `next` when all that `next`
    /// does is to send at least the same values to the same place.
    pub(super) fn drop_covered_test(
        &mut self,
        block: BlockId,
        next: BlockId,
        taken: bool,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let after = &body.blocks[next as usize];
        let test = &body.instructions[after.first as usize];
        if test.next != after.last || test.next == kNoId || test.op != Opcode::Compare {
            return Ok(false);
        }
        let id = body.blocks[block as usize].last;
        let (first, second) = (
            &body.instructions[id as usize],
            &body.instructions[after.last as usize],
        );
        let side = if taken { 2 } else { 1 };
        let exit = first.ops[side].index;
        if second.op != Opcode::Branch || second.ops[0] != Value::temp(test.result) {
            return Ok(false);
        }
        let other = match exit {
            _ if second.ops[1].index == second.ops[2].index => return Ok(false),
            _ if second.ops[1].index == exit => 1,
            _ if second.ops[2].index == exit => 2,
            _ => return Ok(false),
        };
        let covered = self
            .leaving_range(first, side)
            .zip(self.leaving_range(second, other))
            .is_some_and(|((x, few), (y, more))| x == y && more.0 <= few.0 && few.1 <= more.1);
        if !covered || !phi_same_for_succ(body, exit, block, next) {
            return Ok(false);
        }
        let (old, taken) = (first.ops[0], u64::from(taken));
        let always = integer_value(
            &mut self.c.body,
            Literal {
                low: taken,
                high: 0,
            },
        )?;
        self.inst_mut(id).ops[0] = always;
        self.count_reader(old, always);
        self.changed = true;
        Ok(true)
    }
}
