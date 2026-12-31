//! Comparisons of two values, one of which is a constant on some edge.
//!
//! A loop over the bytes of a word asks whether 4 bytes fit, then 2, then 1.
//! Where 4 did, the place is 4 from there on, and the other two tests ask
//! something of the end alone. What is known of it on that way may answer them.

use super::word_fields::producer;
use super::*;
use std::cell::Cell;

/// How many ways into a phi are looked at.
const WAYS: u32 = 4;

/// Nothing is known.
const ANY: ValueSet = ValueSet {
    ranges: [Interval { lo: 0, hi: 0 }; 4],
    n: 0,
    lost: true,
};

/// The bits of a value of type `ty` in a set. A Boolean is 0 or 1 in a byte, as
/// for the other tests of this pass: `value_bits` has no width for it.
fn width(ty: Type) -> u32 {
    match ty.kind() {
        TypeKind::I1 => 8,
        _ => value_bits(ty),
    }
}

/// What both `a` and `b` allow.
fn both(a: ValueSet, b: ValueSet) -> ValueSet {
    if a.lost {
        return b;
    }
    if b.lost {
        return a;
    }
    let mut r = ValueSet::default();
    for x in a.intervals() {
        for y in b.intervals() {
            r.add(x.lo.max(y.lo), x.hi.min(y.hi));
        }
    }
    r
}

fn only(k: u64) -> ValueSet {
    let mut one = ValueSet::default();
    one.add(k, k);
    one
}

fn constant_of(body: &FunctionBody, v: Value, bits: u32) -> Option<u64> {
    let mut k = EMPTY;
    (literal_constant(body, v, &mut k) && k.kind == ValueKind::Integer)
        .then(|| k.bits.low & ones(bits))
}

/// The values of `v` where the test `cond` had the answer `taken`.
fn after_test(body: &FunctionBody, v: Value, (cond, taken): (Value, bool), ty: Type) -> ValueSet {
    let fact = cond
        .is(ValueKind::Temp)
        .then(|| JumpThreading::edge_comparison(body, cond, taken, ty));
    if let Some((a, b, pred)) = fact.flatten()
        && a == v
        && let Some(k) = constant_of(body, b, width(ty))
        && (ty.kind() != TypeKind::I1
            || matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne))
    {
        return admitted(pred, k, width(ty));
    }
    ANY
}

/// The block that `from` leads to and that has `phi` among its phis.
fn block_of_phi(body: &FunctionBody, from: BlockId, phi: InstId) -> Result<BlockId, BadAlloc> {
    let mut found = kNoId;
    let last = body.blocks[from as usize].last;
    let Some(end) = body.instructions.get(last as usize) else {
        return Ok(found);
    };
    crate::compat::cpp_try!(for_each_successor_const(
        body,
        end,
        |to| -> Result<(), BadAlloc> {
            let mut i = body.blocks[to as usize].first;
            while let Some(inst) = body.instructions.get(i as usize)
                && inst.op == Opcode::Phi
            {
                if i == phi {
                    found = to;
                }
                i = inst.next;
            }
            Ok(())
        }
    ));
    Ok(found)
}

/// The phi and the constant of which `x` is the sum, if the block that starts
/// with `first` makes it so.
fn place_after_a_phi(body: &FunctionBody, first: InstId, x: Value) -> Option<(Value, u64)> {
    let sum = producer(body, x)?;
    let bits = value_bits(sum.r#type);
    if sum.op != Opcode::Binary || BinaryOp(sum.sub) != BinaryOp::Add || bits == 0 {
        return None;
    }
    let more = constant_of(body, sum.ops[1], bits)?;
    let mut i = first;
    while let Some(phi) = body.instructions.get(i as usize)
        && phi.op == Opcode::Phi
    {
        if Value::temp(phi.result) == sum.ops[0] {
            return Some((sum.ops[0], more));
        }
        i = phi.next;
    }
    None
}

impl JumpThreading<'_, '_> {
    /// Lets a comparison ask about a phi of the block that starts with `first`
    /// if one side is that and a constant, and returns the constant. The phi
    /// comes first then. The block makes `copied` values before it compares.
    pub(super) fn ask_the_phi(
        &self,
        (first, copied): (InstId, u32),
        x: &mut Value,
        y: &mut Value,
        pred: &mut ComparePredicate,
    ) -> u64 {
        if self.c.level < 3 || copied == 0 || y.is(ValueKind::None) {
            return 0;
        }
        let body = self.body();
        if place_after_a_phi(body, first, *x).is_none() {
            if place_after_a_phi(body, first, *y).is_none() {
                return 0;
            }
            mem::swap(x, y);
            *pred = swapped(*pred);
        }
        let Some((phi, more)) = place_after_a_phi(body, first, *x) else {
            return 0;
        };
        *x = phi;
        more
    }

    /// Whether an edge into `s` closes a loop.
    pub(super) fn heads_a_loop(&self, s: BlockId) -> bool {
        let cfg = &self.c.cfg;
        let mut from = cfg.pred.row_slice(s).iter();
        from.any(|&p| p == s || (cfg.reachable(p) && cfg.dominates(s, p)))
    }

    /// Where a comparison of two values leads if `edge` is taken: as an earlier
    /// one of the same values did, or because one is a constant there. The
    /// first test of a loop is left to the passes that turn loops.
    pub(super) fn pair_outcome(
        &mut self,
        edge: (BlockId, BlockId),
        (x, more, y): (Value, u64, Value),
        (ty, pred): (Type, ComparePredicate),
        targets: (BlockId, BlockId),
    ) -> Result<BlockId, BadAlloc> {
        if more == 0 {
            let outcome = self.pair_path_outcome(edge.0, edge.1, (x, y, ty, pred), targets);
            if outcome != kNoId {
                return Ok(outcome);
            }
        }
        if x.is(ValueKind::Temp) && y.is(ValueKind::Temp) || self.heads_a_loop(edge.1) {
            return Ok(kNoId);
        }
        self.constant_side(edge, (x, more, y), (ty, pred), targets)
    }

    /// The values that `v` can have by the way it is made: the smaller one of a
    /// value and 8 is at most 8, be it a choice or a phi.
    fn made_within(&mut self, v: Value, ty: Type) -> Result<ValueSet, BadAlloc> {
        let bits = width(ty);
        let body = self.body();
        let Some(made) = producer(body, v) else {
            return Ok(ANY);
        };
        let mut all = ValueSet::default();
        let mut add = |part: ValueSet| {
            all.lost |= part.lost;
            for range in part.intervals() {
                all.add(range.lo, range.hi);
            }
        };
        if made.op == Opcode::Select {
            for (arm, taken) in [(made.ops[1], true), (made.ops[2], false)] {
                add(match constant_of(body, arm, bits) {
                    Some(k) => only(k),
                    None => after_test(body, arm, (made.ops[0], taken), ty),
                });
            }
            return Ok(all);
        }
        if made.op != Opcode::Phi || made.extra_count > 2 * WAYS {
            return Ok(ANY);
        }
        let (phi, first) = (body.temps[v.index as usize].def, made.extra_first as usize);
        for way in (first..first + made.extra_count as usize).step_by(2) {
            let body = self.body();
            let (from, value) = (body.operands[way].index, body.operands[way + 1]);
            if let Some(k) = constant_of(body, value, bits) {
                add(only(k));
                continue;
            }
            let into = crate::compat::cpp_try!(block_of_phi(body, from, phi));
            if into == kNoId || value == v {
                return Ok(ANY);
            }
            // Every fact on the way counts, not the first that decides.
            let known = Cell::new(ANY);
            crate::compat::cpp_try!(self.compare_path_outcome(from, into, value, bits, &|fact| {
                known.set(both(known.get(), fact));
                kNoId
            }));
            add(known.get());
        }
        Ok(all)
    }

    /// Where a comparison in the block `into` leads if it is entered from `p`
    /// and `x`, with `more` added, or `y` is a constant there.
    fn constant_side(
        &mut self,
        (p, into): (BlockId, BlockId),
        (x, more, y): (Value, u64, Value),
        (ty, pred): (Type, ComparePredicate),
        (on_true, on_false): (BlockId, BlockId),
    ) -> Result<BlockId, BadAlloc> {
        let bits = width(ty);
        let body = self.body();
        let to = |answer: i32| match answer {
            -1 => kNoId,
            0 => on_false,
            _ => on_true,
        };
        let x_is = constant_of(body, x, bits).map(|k| k.wrapping_add(more) & ones(bits));
        let y_is = constant_of(body, y, bits);
        let (asked, query) = match (x_is, y_is) {
            (Some(x), Some(y)) => return Ok(to(decided_by(only(x), admitted(pred, y, bits)))),
            (Some(k), None) => (y, admitted(swapped(pred), k, bits)),
            (None, Some(k)) if more == 0 => (x, admitted(pred, k, bits)),
            _ => return Ok(kNoId),
        };
        let mut within = crate::compat::cpp_try!(self.made_within(asked, ty));
        if ty.kind() == TypeKind::I1 {
            let mut truth = ValueSet::default();
            truth.add(0, 1);
            within = both(within, truth);
        }
        let answer = to(decided_by(within, query));
        if answer != kNoId {
            return Ok(answer);
        }
        self.compare_path_outcome(p, into, asked, bits, &|known| {
            to(decided_by(both(known, within), query))
        })
    }
}
