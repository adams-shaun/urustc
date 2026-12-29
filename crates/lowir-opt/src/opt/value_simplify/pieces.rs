//! A test of one integer that is written as arithmetic on it.
//!
//! The index of an enum's variant is read out of a niche. Where the niche `x`
//! holds one of the values that stand for the other variants, the index is `x`
//! moved by a constant. Where it does not, the index is a constant. A mask makes
//! that choice: `(x - a) & -(x - b < n)`. So the index is a function of `x` in a
//! few pieces, and a test of it holds in some of them. Where those are one value
//! of `x`, or all on one side of a bound, it is a test of `x` itself.
//!
//! A `select` makes such a choice as well. A result that is one number has its
//! tag in the low half, and turning it into another one selects both halves by
//! that tag. What the upper half holds does not matter to a test of the new tag.

use super::bounds::range_of;
use super::*;

/// The values that are looked at for one test.
const STEPS: u32 = 24;
/// The most pieces of a function: an index has three, its test five.
const PIECES: usize = 8;

/// What a function is in one piece.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// `(x + add) ^ flip`.
    Moved {
        add: u64,
        flip: u64,
    },
    Fixed(u64),
    /// Nothing that is known.
    Other,
}

/// A function of an unsigned integer: each piece starts at a value and goes on
/// to the next piece.
#[derive(Clone, Copy)]
struct Pieces {
    list: [(u64, Form); PIECES],
    count: usize,
}

impl Pieces {
    fn one(form: Form) -> Self {
        Self {
            list: [(0, form); PIECES],
            count: 1,
        }
    }
    fn all(&self) -> &[(u64, Form)] {
        &self.list[..self.count]
    }
    /// Starts a piece at `first`, unless it goes on like the one before.
    fn start(&mut self, first: u64, form: Form) -> Option<()> {
        if self.count != 0 {
            let last = self.list[self.count - 1];
            if last.1 == form {
                return Some(());
            }
            if last.0 == first {
                self.count -= 1;
                return self.start(first, form);
            }
        }
        *self.list.get_mut(self.count)? = (first, form);
        self.count += 1;
        Some(())
    }
    /// The function that is `join` of this one and `other` everywhere.
    fn join(&self, other: &Self, join: impl Fn(Form, Form) -> Option<Form>) -> Option<Self> {
        let mut joined = Self { count: 0, ..*self };
        let (mut a, mut b) = (0, 0);
        loop {
            let first = self.list[a].0.max(other.list[b].0);
            joined.start(first, join(self.list[a].1, other.list[b].1)?)?;
            let next = |side: &Self, at: usize| side.all().get(at + 1).map(|piece| piece.0);
            match (next(self, a), next(other, b)) {
                (None, None) => return Some(joined),
                (Some(m), Some(n)) => {
                    a += usize::from(m <= n);
                    b += usize::from(n <= m);
                }
                (Some(_), None) => a += 1,
                (None, Some(_)) => b += 1,
            }
        }
    }
    /// Whether this function is within `range`, or outside of it, of integers
    /// up to `most`.
    fn test(&self, range: (u64, u64), inside: bool, most: u64) -> Option<Self> {
        let mut tested = Self { count: 0, ..*self };
        let answer = |held: bool| Form::Fixed(u64::from(held == inside));
        for (i, &(first, form)) in self.all().iter().enumerate() {
            let last = self.all().get(i + 1).map_or(most, |next| next.0 - 1);
            let (add, flip) = match form {
                Form::Fixed(v) => {
                    tested.start(first, answer((range.0..=range.1).contains(&v)))?;
                    continue;
                }
                Form::Moved { add, flip } => (add, flip),
                Form::Other => return None,
            };
            if flip != 0 && range.0 != range.1 {
                return None;
            }
            // Where the range of the result is wrapped, it is the outside of
            // another one.
            let from = (range.0 ^ flip).wrapping_sub(add) & most;
            let to = (range.1 ^ flip).wrapping_sub(add) & most;
            let wrapped = from > to;
            let (from, to) = match wrapped {
                true => (to + 1, from.wrapping_sub(1)),
                false => (from, to),
            };
            if from > last || to < first || from > to {
                tested.start(first, answer(wrapped))?;
                continue;
            }
            if from > first {
                tested.start(first, answer(wrapped))?;
            }
            tested.start(from.max(first), answer(!wrapped))?;
            if to < last {
                tested.start(to + 1, answer(wrapped))?;
            }
        }
        Some(tested)
    }
}

/// The integer that all of a test depends on.
struct Subject {
    value: Value,
    bits: u32,
    /// A value that is the subject and a constant that was added to it.
    moved: (Value, u64),
    steps: u32,
}

pub(super) fn most_of(ty: Type) -> Option<u64> {
    (ty.is_integer() && !matches!(ty.kind(), TypeKind::I1 | TypeKind::I128))
        .then(|| u64::MAX >> (64 - super::super::lowir_types_h::integer_bits(ty.kind())))
}

impl Simplifier<'_, '_> {
    /// Tests an integer instead of a function of it that chooses with a mask.
    pub(super) fn test_of_pieces(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let test = *self.inst(id);
        if !test.ops[1].is(ValueKind::Integer) || !self.masked_choice(test.ops[0]) {
            return Ok(false);
        }
        let mut subject = Subject {
            value: Value::none(),
            bits: 0,
            moved: (Value::none(), 0),
            steps: STEPS,
        };
        let tested = self.test_pieces(&test, &mut subject);
        let Some(tested) = tested.filter(|_| subject.value.is(ValueKind::Temp)) else {
            return Ok(false);
        };
        let ty = self.body().temps[subject.value.index as usize].r#type;
        let most = u64::MAX >> (64 - subject.bits);
        let (value, pred, limit) = match *tested.all() {
            [(_, Form::Fixed(held))] => {
                let held = Literal { low: held, high: 0 };
                let held = integer_value(self.body_mut(), held)?;
                let of = self.body().temps[test.result as usize].r#type;
                let slot = self.inst_mut(id);
                slot.op = Opcode::Copy;
                slot.sub = 0;
                slot.flags = 0;
                slot.immediate = 0;
                slot.r#type = of;
                slot.ops[0] = held;
                slot.ops[1] = Value::none();
                self.count_reader(test.ops[0], Value::none());
                return Ok(true);
            }
            [(_, Form::Fixed(below)), (first, _)] => {
                let (pred, limit) = match (below != 0, first) {
                    (true, 1) => (ComparePredicate::Eq, 0),
                    (false, 1) => (ComparePredicate::Ne, 0),
                    (true, _) => (ComparePredicate::Ult, first),
                    (false, _) => (ComparePredicate::Uge, first),
                };
                (subject.value, pred, limit)
            }
            [(_, Form::Fixed(outside)), (first, _), (after, _)] => {
                let count = after - first;
                let (one, some) = match outside != 0 {
                    true => (ComparePredicate::Ne, ComparePredicate::Uge),
                    false => (ComparePredicate::Eq, ComparePredicate::Ult),
                };
                let (moved, add) = subject.moved;
                if count == 1 {
                    (subject.value, one, first)
                } else if moved.is(ValueKind::Temp) && first.wrapping_add(add) & most == 0 {
                    (moved, some, count)
                } else {
                    return Ok(false);
                }
            }
            _ => return Ok(false),
        };
        let limit = normalize_integer(
            ty,
            Literal {
                low: limit,
                high: 0,
            },
        );
        // It may compare just that already.
        if value == test.ops[0] && test.sub == pred.0 && test.r#type == ty {
            let held = &self.body().literals[test.ops[1].index as usize];
            if (held.low, held.high) == (limit.low, limit.high) {
                return Ok(false);
            }
        }
        let limit = integer_value(self.body_mut(), limit)?;
        let slot = self.inst_mut(id);
        slot.sub = pred.0;
        slot.r#type = ty;
        slot.ops[0] = value;
        slot.ops[1] = limit;
        self.count_reader(test.ops[0], value);
        Ok(true)
    }

    /// Whether `v` is an `and` of two values, or the `xor` of one with a
    /// constant, or a `select` with a constant or the low bits of one. Most
    /// tests are of something else.
    fn masked_choice(&self, v: Value) -> bool {
        let Some(mut def) = self.producer_view(v) else {
            return false;
        };
        if def.op == Opcode::Convert && ConvertOp(def.sub) == ConvertOp::Trunc {
            let Some(wide) = self.producer_view(def.ops[0]) else {
                return false;
            };
            def = wide;
        }
        if def.op == Opcode::Select {
            return def.ops[1..].iter().any(|v| v.is(ValueKind::Integer));
        }
        let binary = |v: Value, op: BinaryOp| {
            self.producer_view(v)
                .filter(|def| def.op == Opcode::Binary && BinaryOp(def.sub) == op)
        };
        let choice = match binary(v, BinaryOp::Xor) {
            Some(flipped) if flipped.ops[1].is(ValueKind::Integer) => flipped.ops[0],
            _ => v,
        };
        binary(choice, BinaryOp::And)
            .is_some_and(|and| and.ops[..2].iter().all(|v| v.is(ValueKind::Temp)))
    }

    /// `v`, of an integer type with values up to `most`, as a function of the
    /// subject. A value that is no such function may be the subject.
    fn pieces_of(&self, v: Value, most: u64, subject: &mut Subject) -> Option<Pieces> {
        if v.is(ValueKind::Integer) {
            let bits = self.body().literals[v.index as usize].low;
            return Some(Pieces::one(Form::Fixed(bits & most)));
        }
        if !v.is(ValueKind::Temp) {
            return None;
        }
        subject.steps = subject.steps.checked_sub(1)?;
        let itself = Form::Moved { add: 0, flip: 0 };
        if v == subject.value {
            return Some(Pieces::one(itself));
        }
        let before = (subject.value, subject.bits, subject.moved);
        if let Some(def) = self.producer(v)
            && let Some(pieces) = self.pieces_from(&def, most, subject)
        {
            if let [(_, Form::Moved { add, flip: 0 })] = *pieces.all() {
                subject.moved = (v, add);
            }
            return Some(pieces);
        }
        (subject.value, subject.bits, subject.moved) = before;
        let ty = self.body().temps[v.index as usize].r#type;
        if !subject.value.is(ValueKind::None) || most_of(ty) != Some(most) {
            return None;
        }
        subject.value = v;
        subject.bits = most.count_ones();
        Some(Pieces::one(itself))
    }

    fn pieces_from(&self, def: &Instruction, most: u64, subject: &mut Subject) -> Option<Pieces> {
        use Form::{Fixed, Moved};
        match def.op {
            Opcode::Compare => self.test_pieces(def, subject),
            Opcode::Unary if UnaryOp(def.sub) == UnaryOp::Neg && most_of(def.r#type)? == most => {
                let of = self.pieces_of(def.ops[0], most, subject)?;
                of.join(&of, |v, _| match v {
                    Fixed(v) => Some(Fixed(v.wrapping_neg() & most)),
                    _ => None,
                })
            }
            // The mask is made of a test, which is zero or one in any type.
            Opcode::Convert if matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc) => {
                let from = most_of(convert_source_type(def))?;
                let before = (subject.value, subject.bits, subject.moved);
                if ConvertOp(def.sub) == ConvertOp::Trunc
                    && let Some(low) = self.low_pieces(def.ops[0], most, subject)
                {
                    return Some(low);
                }
                (subject.value, subject.bits, subject.moved) = before;
                let of = self.pieces_of(def.ops[0], from, subject)?;
                of.join(&of, |v, _| match v {
                    Fixed(v) => Some(Fixed(v & most)),
                    _ => None,
                })
            }
            Opcode::Select if most_of(def.r#type)? == most => {
                self.choice(def, subject, |v, subject| self.pieces_of(v, most, subject))
            }
            Opcode::Binary if most_of(def.r#type)? == most => {
                let op = BinaryOp(def.sub);
                if !matches!(
                    op,
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::And | BinaryOp::Xor
                ) {
                    return None;
                }
                let a = self.pieces_of(def.ops[0], most, subject)?;
                let b = self.pieces_of(def.ops[1], most, subject)?;
                a.join(&b, |a, b| match (op, a, b) {
                    (BinaryOp::Add, Fixed(a), Fixed(b)) => Some(Fixed(a.wrapping_add(b) & most)),
                    (BinaryOp::Sub, Fixed(a), Fixed(b)) => Some(Fixed(a.wrapping_sub(b) & most)),
                    (BinaryOp::And, Fixed(a), Fixed(b)) => Some(Fixed(a & b)),
                    (BinaryOp::Xor, Fixed(a), Fixed(b)) => Some(Fixed(a ^ b)),
                    (BinaryOp::Add, Moved { add, flip: 0 }, Fixed(n))
                    | (BinaryOp::Add, Fixed(n), Moved { add, flip: 0 }) => Some(Moved {
                        add: add.wrapping_add(n) & most,
                        flip: 0,
                    }),
                    (BinaryOp::Sub, Moved { add, flip: 0 }, Fixed(n)) => Some(Moved {
                        add: add.wrapping_sub(n) & most,
                        flip: 0,
                    }),
                    (BinaryOp::Xor, Moved { add, flip }, Fixed(n))
                    | (BinaryOp::Xor, Fixed(n), Moved { add, flip }) => Some(Moved {
                        add,
                        flip: flip ^ n,
                    }),
                    (BinaryOp::And, Moved { .. }, Fixed(0))
                    | (BinaryOp::And, Fixed(0), Moved { .. }) => Some(Fixed(0)),
                    (BinaryOp::And, kept, Fixed(n)) | (BinaryOp::And, Fixed(n), kept)
                        if n == most =>
                    {
                        Some(kept)
                    }
                    _ => None,
                })
            }
            _ => None,
        }
    }

    /// What a `select` is, where its condition is a function of the subject.
    fn choice(
        &self,
        def: &Instruction,
        subject: &mut Subject,
        arm: impl Fn(Value, &mut Subject) -> Option<Pieces>,
    ) -> Option<Pieces> {
        subject.steps = subject.steps.checked_sub(1)?;
        let test = self.producer(def.ops[0])?;
        if test.op != Opcode::Compare {
            return None;
        }
        let first = self.test_pieces(&test, subject)?;
        // `v` where the condition is `held`.
        let mut taken = |v: Value, held: bool| {
            let before = (subject.value, subject.bits, subject.moved);
            let v = arm(v, subject).unwrap_or_else(|| {
                (subject.value, subject.bits, subject.moved) = before;
                Pieces::one(Form::Other)
            });
            first.join(&v, |first, v| match first {
                Form::Fixed(first) if (first != 0) == held => Some(v),
                Form::Fixed(_) => Some(Form::Other),
                _ => None,
            })
        };
        let (a, b) = (taken(def.ops[1], true)?, taken(def.ops[2], false)?);
        a.join(&b, |a, b| Some(if a == Form::Other { b } else { a }))
    }

    /// The low bits of the wider `v`, up to `most`.
    fn low_pieces(&self, v: Value, most: u64, subject: &mut Subject) -> Option<Pieces> {
        if v.is(ValueKind::Integer) {
            return self.pieces_of(v, most, subject);
        }
        subject.steps = subject.steps.checked_sub(1)?;
        let def = self.producer(v)?;
        match def.op {
            Opcode::Select => self.choice(&def, subject, |v, subject| {
                self.low_pieces(v, most, subject)
            }),
            Opcode::Binary if BinaryOp(def.sub) == BinaryOp::Shl => {
                let above =
                    u64::from(most.count_ones())..u64::from(most_of(def.r#type)?.count_ones());
                let count = def.ops[1].is(ValueKind::Integer);
                let count = count.then(|| self.body().literals[def.ops[1].index as usize].low)?;
                above.contains(&count).then(|| Pieces::one(Form::Fixed(0)))
            }
            Opcode::Binary if BinaryOp(def.sub) == BinaryOp::Or => {
                let a = self.low_pieces(def.ops[0], most, subject)?;
                let b = self.low_pieces(def.ops[1], most, subject)?;
                a.join(&b, |a, b| match (a, b) {
                    (Form::Fixed(a), Form::Fixed(b)) => Some(Form::Fixed(a | b)),
                    (v, Form::Fixed(0)) | (Form::Fixed(0), v) => Some(v),
                    _ => None,
                })
            }
            Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
                let same = most_of(convert_source_type(&def))? == most;
                same.then(|| self.pieces_of(def.ops[0], most, subject))?
            }
            _ => None,
        }
    }

    /// The test `def` of a function against a constant.
    fn test_pieces(&self, def: &Instruction, subject: &mut Subject) -> Option<Pieces> {
        let most = most_of(def.r#type)?;
        if !def.ops[1].is(ValueKind::Integer) {
            return None;
        }
        let limit = self.body().literals[def.ops[1].index as usize].low;
        let of = self.pieces_of(def.ops[0], most, subject)?;
        let (pred, inside) = match ComparePredicate(def.sub) {
            ComparePredicate::Ne => (ComparePredicate::Eq, false),
            pred => (pred, true),
        };
        of.test(range_of(pred, limit, most.count_ones())?, inside, most)
    }
}
