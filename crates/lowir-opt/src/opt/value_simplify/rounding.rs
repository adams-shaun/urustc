//! Quotients rounded up, as `n / c + (n % c != 0)`.
use super::super::lowir_types_h::integer_bits as width;
use super::*;

/// The bits of a constant of `ty`, an integer of at most 64 bits.
fn known_bits(body: &FunctionBody, v: Value, ty: Type) -> Option<u64> {
    let bits = width(ty.kind());
    let known = v.is(ValueKind::Integer) && (1..=64).contains(&bits);
    known.then(|| body.literals[v.index as usize].low & (u64::MAX >> (64 - bits)))
}
/// The `n` and `c` of an unsigned `n / c`, which may be a shift.
fn quotient(body: &FunctionBody, v: Value) -> Option<(Type, Value, u64)> {
    let def = Simplifier::producer_view_in(body, v)?;
    let ty = def.r#type;
    if def.op != Opcode::Binary || !matches!(ty.kind(), TypeKind::U32 | TypeKind::I64) {
        return None;
    }
    let by = known_bits(body, def.ops[1], ty)?;
    match BinaryOp(def.sub) {
        BinaryOp::UDiv if by != 0 => Some((ty, def.ops[0], by)),
        BinaryOp::UShr if by < u64::from(width(ty.kind())) => Some((ty, def.ops[0], 1 << by)),
        _ => None,
    }
}
/// The `n` and `c` of `n / c * c`, which is `n & -c` for a power of two.
fn multiple_below(body: &FunctionBody, v: Value) -> Option<(Type, Value, u64)> {
    let def = Simplifier::producer_view_in(body, v)?;
    let ty = def.r#type;
    if def.op != Opcode::Binary || !def.ops[1].is(ValueKind::Integer) {
        return None;
    }
    let known = known_bits(body, def.ops[1], ty)?;
    let factor = match BinaryOp(def.sub) {
        BinaryOp::And if matches!(ty.kind(), TypeKind::U32 | TypeKind::I64) => {
            let low = !known & (u64::MAX >> (64 - width(ty.kind())));
            let power = known != 0 && low != 0 && low & (low + 1) == 0;
            return power.then(|| (ty, def.ops[0], low + 1));
        }
        BinaryOp::Mul => known,
        BinaryOp::Shl if known < 64 => 1 << known,
        _ => return None,
    };
    quotient(body, def.ops[0]).filter(|&(divided, _, by)| divided == ty && by == factor)
}
/// Whether `v` is true just when `n` is no multiple of `by`, or the
/// opposite of that.
fn leaves_rest(body: &FunctionBody, v: Value, ty: Type, n: Value, by: u64) -> Option<bool> {
    let rest = |v: Value| {
        Simplifier::producer_view_in(body, v).is_some_and(|def| {
            def.op == Opcode::Binary
                && def.r#type == ty
                && def.ops[0] == n
                && match (BinaryOp(def.sub), known_bits(body, def.ops[1], ty)) {
                    (BinaryOp::UMod, Some(c)) => c == by,
                    (BinaryOp::And, Some(c)) => by.is_power_of_two() && c == by - 1,
                    _ => false,
                }
        })
    };
    if rest(v) {
        return Some(true);
    }
    let test = Simplifier::producer_view_in(body, v)?;
    if test.op != Opcode::Compare || test.r#type != ty {
        return None;
    }
    let [x, y, _] = test.ops;
    let none = known_bits(body, y, ty) == Some(0) && rest(x);
    let below = |n: Value, multiple| {
        multiple_below(body, multiple).is_some_and(|(_, divided, c)| divided == n && c == by)
    };
    let whole = (x == n && below(n, y)) || (y == n && below(n, x));
    match ComparePredicate(test.sub) {
        ComparePredicate::Ne if none || whole => Some(true),
        ComparePredicate::Eq if none || whole => Some(false),
        ComparePredicate::Ugt if none => Some(true),
        _ => None,
    }
}
/// The `n` and `c` where `select` is `n / c` rounded up: the quotient, and one
/// more if there is a rest.
pub(crate) fn rounded_quotient(
    body: &FunctionBody,
    select: &Instruction,
) -> Option<(Type, Value, u64)> {
    let one_more = |more: Value, quotient: Value| {
        Simplifier::producer_view_in(body, more).is_some_and(|sum| {
            sum.op == Opcode::Binary
                && BinaryOp(sum.sub) == BinaryOp::Add
                && sum.ops[0] == quotient
                && known_bits(body, sum.ops[1], sum.r#type) == Some(1)
        })
    };
    let [test, yes, no] = select.ops;
    let (whole, rounds) = match () {
        _ if select.op != Opcode::Select => return None,
        _ if one_more(yes, no) => (no, true),
        _ if one_more(no, yes) => (yes, false),
        _ => return None,
    };
    let (ty, n, by) = quotient(body, whole)?;
    let found = by != 1 && ty == select.r#type;
    (found && leaves_rest(body, test, ty, n, by) == Some(rounds)).then_some((ty, n, by))
}

impl Simplifier<'_, '_> {
    /// `n == n / c * c` tests the low bits of `n` for a power of two `c`.
    pub(super) fn compare_with_multiple(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let test = *self.inst(id);
        let [x, y, _] = test.ops;
        let equality = matches!(
            ComparePredicate(test.sub),
            ComparePredicate::Eq | ComparePredicate::Ne
        );
        if !equality || !x.is(ValueKind::Temp) || !y.is(ValueKind::Temp) {
            return Ok(false);
        }
        let found = [(x, y), (y, x)].into_iter().find_map(|(n, multiple)| {
            let (ty, divided, by) = multiple_below(self.body(), multiple)?;
            (divided == n && ty == test.r#type && by.is_power_of_two())
                .then_some((ty, n, multiple, by))
        });
        let Some((ty, n, multiple, by)) = found else {
            return Ok(false);
        };
        let rest = self.integer_of(ty, by - 1)?;
        let rest = self.binary_before(block, prev, id, BinaryOp::And, [n, rest])?;
        let zero = self.integer_of(ty, 0)?;
        self.inst_mut(id).ops = [rest, zero, Value::none()];
        self.count_reader(multiple, rest);
        self.count_reader(n, Value::none());
        Ok(true)
    }
    /// `n / c`, and one more if that leaves a rest, is `(n + c - 1) / c` where
    /// the sum does not wrap.
    pub(super) fn round_up_quotient(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let select = *self.inst(id);
        let Some((ty, n, by)) = rounded_quotient(self.body(), &select) else {
            return Ok(false);
        };
        let most = u64::MAX >> (64 - width(ty.kind()));
        if self.upper_bound(n, ty) > most - (by - 1) {
            return Ok(false);
        }
        let more = self.integer_of(ty, by - 1)?;
        let sum = self.binary_before(block, prev, id, BinaryOp::Add, [n, more])?;
        let by = self.integer_of(ty, by)?;
        let slot = self.inst_mut(id);
        slot.op = Opcode::Binary;
        slot.sub = BinaryOp::UDiv.0;
        slot.flags = 0;
        slot.ops = [sum, by, Value::none()];
        for v in select.ops {
            self.count_reader(v, Value::none());
        }
        self.count_reader(Value::none(), sum);
        Ok(true)
    }
    pub(super) fn integer_of(&mut self, ty: Type, low: u64) -> Result<Value, BadAlloc> {
        let bits = normalize_integer(ty, Literal { low, high: 0 });
        self.literal(integer_constant(ty, bits))
    }
    /// A new operation of the type of its operand before `id`, not yet read.
    pub(super) fn binary_before(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        op: BinaryOp,
        [x, y]: [Value; 2],
    ) -> Result<Value, BadAlloc> {
        let mut made = make_instruction(Opcode::Binary, self.inst(id).r#type);
        made.sub = op.0;
        made.ops = [x, y, Value::none()];
        self.operation_before(block, prev, id, made)
    }
    /// The value of a new operation before `id`, not yet read.
    pub(super) fn operation_before(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        mut made: Instruction,
    ) -> Result<Value, BadAlloc> {
        let ty = made.r#type;
        made.location = self.inst(id).location;
        let at = append_instruction(self.body_mut(), made)?;
        let temp = append_temp(self.body_mut(), ty, at)?;
        self.inst_mut(at).result = temp;
        insert_after(self.body_mut(), block, *prev, at);
        *prev = at;
        self.grow_facts()?;
        for v in made.ops {
            self.count_reader(Value::none(), v);
        }
        Ok(Value::temp(temp))
    }
}
