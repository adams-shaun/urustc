//! `arithmetic_overflow` and `unconditional_panic`, deny by default: an
//! operation whose operands the body itself makes known, and which
//! overflows (`255u8 + 1`, `-x` of an `x` that is `i8::MIN`, a shift by
//! the operand's width) or panics (a division by zero, an array index past
//! the end) each time it runs. After rustc's `KnownPanicsLint`, which
//! follows the known scalars of functions, methods, closures and
//! associated constants from the entry block:
//!
//! - a block is visited once, in rustc's order, and of a branch on a known
//!   condition only the side it takes;
//! - a local that is assigned once is known wherever that one value is;
//! - one that is assigned again is known only until its block ends. A block
//!   ends at a call, at a branch, where paths meet and at each check that
//!   may panic: an index, a division and, with overflow checks, the
//!   arithmetic;
//! - one that is borrowed or destroyed, or is a union, is not known.
//!
//! Most constants are followed like a body, and one that is computed (by a
//! call, a loop or a match) is not. A body that asks for such a constant
//! waits until lowering has evaluated the constants ([`settle`]).
//!
//! This pass does not look into a side that is not taken: rustc finds
//! `&(1 << 40)` there if the body has another promoted constant that it
//! evaluates.
//!
//! Few bodies hold an operation on values that may be known, and only those
//! are followed. Two filters find them: one asks what the operands are, the
//! other traces them through the locals they were stored in.

use super::unsafeops::{Bodies as Sites, grouped_start, site_levels};
use super::{LResult, Lint, LintError, Linter};
use crate::bodies::{
    Bodies, BodyKind, BodyRecord, Place, ProjKind, Role, Rvalue, Stmt, StmtKind, Term,
};
use crate::configuration::Platform;
use crate::literal::{FloatTy, IntTy, softfloat};
use crate::metadata::Decl;
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::{BinOp, Kind, NodeId};
use crate::types::discr::{compare, int_arith, mask, signed};
use crate::types::foreign::UnsafeLint;
use crate::types::ty::{self, List, TyId, TyKind};
use crate::types::{CastKind, InitKind, Scalar, Typed, const_fn_or_assoc_const};

const OVERFLOWS: &str = "this arithmetic operation will overflow";
const PANICS: &str = "this operation will panic at runtime";

/// The most constants whose initializers are followed into each other.
const DEPTH: u32 = 16;
/// The most fields of an aggregate that is followed.
const FIELDS: u32 = 64;

/// The most values that are traced to tell whether one may be known.
const TRACED: u32 = 8;

/// What is known of a value or local.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Known {
    Nothing,
    /// A scalar's bits at its type's width.
    Scalar(u128),
    /// The aggregate that value makes, whose fields are its operands'.
    Fields(u32),
}

/// How far a local's value is followed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Follow {
    /// Not assigned yet.
    Unset,
    /// Assigned once.
    Anywhere,
    /// Assigned again, or a parameter that is assigned.
    InBlock,
    Never,
}

/// How a command compiles the bodies, which decides what is reported.
#[derive(Clone, Copy, Debug)]
pub struct Compiles {
    /// The program checks its arithmetic.
    pub checks: bool,
    /// The command generates code. (Of a crate that is only checked, as for
    /// a view of it, rustc looks at the bodies that constants may run.)
    pub code: bool,
}

/// A body that asks for constants whose values are not known before they are
/// evaluated.
#[derive(Clone, Debug)]
pub struct Doubtful {
    pub body: u32,
    /// The definition whose levels it is under, with its file and root.
    owner: (u32, (u32, u32)),
    /// The body's values that name the constants.
    pub asked: Vec<u32>,
}

/// Reports every operation of the crate's bodies that overflows or panics
/// whenever it runs, but for the bodies that wait for constants.
pub fn check(
    linter: &mut Linter<'_>,
    typed: &Typed,
    built: &Bodies,
    compiles: Compiles,
) -> LResult<()> {
    if linter.silent() {
        return Ok(());
    }
    let mut found = Vec::new();
    let on = linter.expanded.state.config.platform;
    let mut pass = Pass::new(linter.k, typed, built, on, compiles.checks);
    // An anonymous constant's body is evaluated, not linted.
    let end = (built.checked_only.as_ref()).map_or(built.bodies.len(), |marks| marks.bodies());
    let mut scratch = Scratch::default();
    // A closure is under the levels of the function that holds it.
    let mut owner = None;
    for (at, &record) in built.bodies[..end].iter().enumerate() {
        if record.closure == NONE {
            owner = Some((record.def, record.source));
        }
        let runs = compiles.code || const_fn_or_assoc_const(linter.k, typed, record.def);
        if !runs || !pass.linted(&record) || !pass.may_know(at) {
            continue;
        }
        pass.plan(at, &mut scratch);
        if !pass.traces_known(at, &scratch) {
            continue;
        }
        let first = found.len();
        pass.follow(at, &mut scratch, Some(&mut found));
        let asked = std::mem::take(&mut pass.asked);
        let Some(owner) = owner else {
            continue;
        };
        if !asked.is_empty() {
            found.truncate(first);
            linter.doubtful.push(Doubtful {
                body: at as u32,
                owner,
                asked,
            });
        }
        own(&mut found[first..], owner);
    }
    report(linter, found)
}

/// Places the operations `found` in a body of `owner`.
fn own(found: &mut [(UnsafeLint, Lint)], (def, (file, root)): (u32, (u32, u32))) {
    for (site, _) in found {
        (site.def, site.file, site.root) = (def, file, root);
    }
}

/// The operations of the `doubtful` bodies that overflow or panic whenever
/// they run. Of a body and its value that names a constant, `settled` holds
/// what the constant is, where that is known now.
#[cold]
pub fn settle(
    (k, typed, built): (&Crate, &Typed, &Bodies),
    (on, checks): (Platform, bool),
    doubtful: &[Doubtful],
    settled: FxMap<(u32, u32), u128>,
) -> Found {
    let mut pass = Pass::new(k, typed, built, on, checks);
    pass.settled = settled;
    let mut found = Vec::new();
    let mut scratch = Scratch::default();
    for doubt in doubtful {
        let (at, first) = (doubt.body as usize, found.len());
        pass.plan(at, &mut scratch);
        pass.follow(at, &mut scratch, Some(&mut found));
        own(&mut found[first..], doubt.owner);
    }
    found
}

/// Reports the operations `found` of the bodies that waited, and then the
/// expectations of the crate, which waited for them.
pub fn report_late(linter: &mut Linter<'_>, found: Found) -> LResult<()> {
    if linter.doubtful.is_empty() {
        return Ok(());
    }
    report(linter, found)?;
    linter.report_expectations()
}

/// Reports the operations `found`, each under the levels of its site.
fn report(linter: &mut Linter<'_>, found: Found) -> LResult<()> {
    let mut sites = Sites::default();
    for (site, lint) in found {
        // The operator tells whose text the operation is: a macro's
        // operands are its caller's.
        if linter.is_foreign(lint, (site.file, operator_start(linter.k, &site))) {
            continue;
        }
        let levels = site_levels(linter, &mut sites, &site)?;
        let offset = grouped_start(linter, &sites, &site);
        let message = match lint {
            Lint::ArithmeticOverflow => OVERFLOWS,
            _ => PANICS,
        };
        let error = LintError::new(site.file, offset, message);
        linter.report(&levels, lint, error)?;
    }
    Ok(())
}

/// The first constant that `asked` holds of in the functions of the crate,
/// called or not: rustc evaluates each constant that this walk comes by and
/// that names no parameter. `None` if it comes by none of them.
#[cold]
pub fn first_reached(
    (k, typed, built): (&Crate, &Typed, &Bodies),
    on: Platform,
    compiles: Compiles,
    asked: impl Fn(u32) -> bool,
) -> Option<u32> {
    let mut pass = Pass::new(k, typed, built, on, compiles.checks);
    let mut scratch = Scratch::default();
    for (at, record) in built.bodies.iter().enumerate() {
        let named = |v: u32| match built.values[(record.values + v) as usize].rvalue {
            Rvalue::Constant(def) if asked(def) => Some(def),
            _ => None,
        };
        let [_, values, _, blocks, _] = built.ranges(at);
        let runs = compiles.code || const_fn_or_assoc_const(k, typed, record.def);
        if !(runs && pass.linted(record)) || (0..values.len() as u32).all(|v| named(v).is_none()) {
            continue;
        }
        pass.plan(at, &mut scratch);
        pass.follow(at, &mut scratch, None);
        let reached = built.blocks[blocks].iter().zip(&scratch.visited);
        let first = reached
            .filter(|(_, visited)| **visited)
            .find_map(|(block, _)| {
                let stmts = &built.stmts[block.first as usize..block.end as usize];
                stmts.iter().find_map(|stmt| match stmt.kind {
                    StmtKind::Value(v) => named(v),
                    _ => None,
                })
            });
        if first.is_some() {
            return first;
        }
    }
    None
}

/// Where the operator of the operation at `site` starts.
fn operator_start(k: &Crate, site: &UnsafeLint) -> u32 {
    let source = &k.files[site.file as usize];
    let node = NodeId::from_index(site.node);
    let left = match source.ast.node(node).kind {
        Kind::Binary { left, .. } => left,
        Kind::Index { value, .. } => value,
        _ => return source.ast.node(node).span.lo,
    };
    let start = source.ast.operator_start(node, left);
    let blank = source.text.as_bytes()[start as usize].is_ascii_whitespace();
    start + u32::from(blank)
}

/// The operations found, whose sites name only a node until the body's
/// owner is known.
pub type Found = Vec<(UnsafeLint, Lint)>;

/// Buffers reused across bodies.
#[derive(Default)]
struct Scratch {
    values: Vec<Known>,
    locals: Vec<Known>,
    follow: Vec<Follow>,
    /// Per local that is assigned, the last value in the body's order.
    stored: Vec<u32>,
    /// Per value that reads a local, whether an assignment before it may
    /// be in the same block for rustc.
    near: Vec<bool>,
    /// Per block, how many blocks lead to it.
    entries: Vec<u32>,
    /// Per block, whether a jump leads to it.
    joined: Vec<bool>,
    /// Per local, the last block seen that assigns to it.
    stored_in: Vec<u32>,
    /// Per block that only one side of a branch leads to, the condition
    /// and its outcome there.
    sides: Vec<Option<(u32, bool)>>,
    visited: Vec<bool>,
    stack: Vec<u32>,
    /// The locals known only until the block ends.
    passing: Vec<u32>,
}

struct Pass<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    on: Platform,
    checks: bool,
    /// Per constant with a body, that body.
    initializers: Option<FxMap<u32, u32>>,
    /// The constants asked for, by definition.
    constants: FxMap<u32, Option<u128>>,
    /// How many constants are being followed.
    open: u32,
    /// The values of the body followed that name a constant whose value is
    /// not known.
    asked: Vec<u32>,
    /// What such values are, by body and value, once they are evaluated.
    settled: FxMap<(u32, u32), u128>,
}

impl<'a> Pass<'a> {
    fn new(k: &'a Crate, typed: &'a Typed, b: &'a Bodies, on: Platform, checks: bool) -> Self {
        Pass {
            k,
            typed,
            b,
            on,
            checks,
            initializers: None,
            constants: FxMap::default(),
            open: 0,
            asked: Vec::new(),
            settled: FxMap::default(),
        }
    }

    /// Whether body `record` is a function's, a closure's or an associated
    /// constant's: any other constant is evaluated, and a generated body is
    /// a coroutine's.
    fn linted(&self, record: &BodyRecord) -> bool {
        if record.inline != NONE {
            return false;
        }
        if record.closure != NONE {
            let shape = &self.typed.types.closures[record.closure as usize];
            return shape.generated.is_none() && shape.futures.is_none();
        }
        match record.kind {
            BodyKind::Function { .. } => true,
            BodyKind::Initializer(kind) => {
                kind == InitKind::Const && self.typed.is_assoc_const(self.k, record.def)
            }
        }
    }

    /// Whether body `at` holds an operation that would be reported if the
    /// values it reads were known, and they may be.
    fn may_know(&self, at: usize) -> bool {
        let [_, values, _, _, projections] = self.b.ranges(at);
        let base = values.start;
        let first = projections.start;
        let local = self.b.bodies[at].locals;
        let may = |v: u32| match self.b.values[base + v as usize].rvalue {
            Rvalue::Scalar(_)
            | Rvalue::Constant(_)
            | Rvalue::Assoc { .. }
            | Rvalue::Unary { .. }
            | Rvalue::Binary { .. }
            | Rvalue::Cast { .. } => true,
            Rvalue::Read(Place::Local(l)) => {
                let local = &self.b.locals[(local + l) as usize];
                local.mutable || !matches!(local.role, Role::Parameter(_))
            }
            Rvalue::Read(Place::Projection(p)) => !matches!(
                self.b.projections[first + p as usize].kind,
                ProjKind::Deref { .. }
            ),
            Rvalue::Read(Place::Temporary(_)) => true,
            _ => false,
        };
        self.reports_if(at, may)
    }

    /// Whether body `at` holds an operation that would be reported for some
    /// values of those operands that `may` be known.
    fn reports_if(&self, at: usize, may: impl Fn(u32) -> bool) -> bool {
        let [_, values, _, _, projections] = self.b.ranges(at);
        let value = |v: u32| &self.b.values[values.start + v as usize];
        let int = |v: u32| ty::as_int(value(v).ty);
        // Most divisors, shifts and indexes are literals that are right.
        let literal = |v: u32| match value(v).rvalue {
            Rvalue::Scalar(at) => self.literal(self.b.scalars[at as usize]),
            _ => None,
        };
        let operation = |rvalue: Rvalue| match rvalue {
            Rvalue::Unary {
                negate: true,
                literal: false,
                operand,
            } => int(operand).is_some() && may(operand),
            Rvalue::Binary { op, left, right } => match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul => {
                    int(left).is_some() && may(right) && may(left)
                }
                BinOp::Div | BinOp::Rem => int(left).is_some_and(|int| match literal(right) {
                    Some(by) => by == 0 || (int.is_signed() && by == mask(int, self.on)),
                    None => may(right),
                }),
                BinOp::Shl | BinOp::Shr => int(left).is_some_and(|int| match literal(right) {
                    Some(by) => by >= u128::from(int.bits(self.on)),
                    None => may(right),
                }),
                _ => false,
            },
            _ => false,
        };
        self.b.values[values.clone()]
            .iter()
            .any(|value| operation(value.rvalue))
            || (0..)
                .zip(&self.b.projections[projections])
                .any(|(p, projection)| {
                    let ProjKind::Index(v) = projection.kind else {
                        return false;
                    };
                    match literal(v) {
                        Some(index) => self.length(at, p).is_some_and(|length| index >= length),
                        None => may(v) && self.length(at, p).is_some(),
                    }
                })
    }

    /// Whether an operation of body `at`, whose plan `s` has, reads values
    /// that the assignments of its locals may make known.
    fn traces_known(&self, at: usize, s: &Scratch) -> bool {
        self.reports_if(at, |v| self.traced(at, v, s, 0))
    }

    /// Whether value `v` of body `at` may be known, as the plan in `s` has
    /// it. `depth` values were traced to reach this one.
    fn traced(&self, at: usize, v: u32, s: &Scratch, depth: u32) -> bool {
        if depth == TRACED {
            return true;
        }
        let record = &self.b.bodies[at];
        let known = |v: u32| self.traced(at, v, s, depth + 1);
        match self.b.values[(record.values + v) as usize].rvalue {
            Rvalue::Scalar(_) | Rvalue::Constant(_) | Rvalue::Assoc { .. } => true,
            Rvalue::Unary { operand, .. } => known(operand),
            Rvalue::Cast { value, .. } => known(value),
            Rvalue::Binary { left, right, .. } => known(right) && known(left),
            Rvalue::Read(Place::Temporary(value)) => known(value),
            Rvalue::Read(Place::Local(l)) => match s.follow[l as usize] {
                Follow::Unset | Follow::Never => false,
                Follow::Anywhere => s.stored[l as usize] != NONE && known(s.stored[l as usize]),
                Follow::InBlock => s.near[v as usize],
            },
            Rvalue::Read(place) | Rvalue::IsVariant { place, .. } => {
                self.in_aggregate(at, place, s)
            }
            _ => false,
        }
    }

    /// Whether `place` of body `at` may be a part of an aggregate that the
    /// body makes.
    fn in_aggregate(&self, at: usize, mut place: Place, s: &Scratch) -> bool {
        let record = &self.b.bodies[at];
        let whole = loop {
            match place {
                Place::Projection(p) => {
                    let projection = &self.b.projections[(record.projections + p) as usize];
                    if matches!(projection.kind, ProjKind::Deref { .. }) {
                        return false;
                    }
                    place = projection.base;
                }
                Place::Local(l) => match s.follow[l as usize] {
                    Follow::Unset | Follow::Never => return false,
                    Follow::InBlock => return true,
                    Follow::Anywhere => break s.stored[l as usize],
                },
                Place::Temporary(value) => break value,
                Place::Static(_) => return false,
            }
        };
        whole != NONE
            && match self.b.values[(record.values + whole) as usize].rvalue {
                Rvalue::Read(_) | Rvalue::Aggregate { .. } => true,
                Rvalue::Call { .. } => self.made(at, whole).is_some(),
                _ => false,
            }
    }

    /// Follows the known values of body `at` from its entry, as its plan
    /// in `s` has them, noting what is `found`; what the body returns.
    fn follow(&mut self, at: usize, s: &mut Scratch, mut found: Option<&mut Found>) -> Known {
        let [locals, values, _, blocks, _] = self.b.ranges(at);
        s.values.clear();
        s.values.resize(values.len(), Known::Nothing);
        s.locals.clear();
        s.locals.resize(locals.len(), Known::Nothing);
        s.visited.clear();
        s.visited.resize(blocks.len(), false);
        s.passing.clear();
        s.stack.clear();
        s.stack.push(0);
        let mut returned = Known::Nothing;
        while let Some(at_block) = s.stack.pop() {
            if std::mem::replace(&mut s.visited[at_block as usize], true) {
                continue;
            }
            let block = self.b.blocks[blocks.start + at_block as usize];
            for i in block.first..block.end {
                let stmt = self.b.stmts[i as usize];
                let mut report = |lint| {
                    let Some(found) = found.as_deref_mut() else {
                        return;
                    };
                    let site = UnsafeLint {
                        file: 0,
                        def: NONE,
                        root: 0,
                        node: stmt.source,
                        offset: 0,
                    };
                    found.push((site, lint));
                };
                match stmt.kind {
                    StmtKind::Value(v) => {
                        let (known, ends) = self.value(at, v, s, &mut report);
                        s.values[v as usize] = known;
                        if ends {
                            s.end_block();
                        }
                    }
                    StmtKind::Project(p) => {
                        if self.index(at, p, s) == Some(false) {
                            report(Lint::UnconditionalPanic);
                        }
                        let record = &self.b.bodies[at];
                        let kind = self.b.projections[(record.projections + p) as usize].kind;
                        if matches!(kind, ProjKind::Index(_)) {
                            s.end_block();
                        }
                    }
                    StmtKind::Live(l) | StmtKind::Dead(l) => {
                        s.locals[l as usize] = Known::Nothing;
                    }
                    StmtKind::EndStorage { first, last } => {
                        let mut l = last;
                        while l != NONE {
                            s.locals[l as usize] = Known::Nothing;
                            l = match l == first {
                                true => NONE,
                                false => self.b.locals[locals.start + l as usize].parent,
                            };
                        }
                    }
                    StmtKind::Store { place, value } => match place {
                        Place::Local(l) => s.store(l, s.values[value as usize]),
                        _ => {
                            if let Some(l) = self.root(at, place) {
                                s.locals[l as usize] = Known::Nothing;
                            }
                        }
                    },
                    _ => {}
                }
            }
            if let Term::Return(v) = block.term {
                returned = s.values[v as usize];
            }
            if !self.leave(at, at_block, s) {
                s.end_block();
            }
        }
        returned
    }

    /// Goes on to what follows block `here` of body `at`, the last to be
    /// followed first. Whether it goes on in the same block for rustc.
    fn leave(&self, at: usize, here: u32, s: &mut Scratch) -> bool {
        let first = self.b.bodies[at].blocks;
        match self.b.blocks[(first + here) as usize].term {
            Term::Jump(next) | Term::FalseEdge { real: next, .. } => {
                if let Some(side) = self.decided(at, here, next, s) {
                    s.stack.push(side);
                    return false;
                }
                s.stack.push(next);
                return s.entries[next as usize] == 1;
            }
            Term::Unwind { next, .. } | Term::Cleanup { next, .. } | Term::Suspend { next, .. } => {
                s.stack.push(next);
            }
            Term::Branch { cond, then, els } => match s.values[cond as usize] {
                Known::Scalar(0) => s.stack.push(els),
                Known::Scalar(_) => s.stack.push(then),
                _ => {
                    for (side, holds) in [(then, true), (els, false)] {
                        if s.entries[side as usize] == 1 {
                            s.sides[side as usize] = Some((cond, holds));
                        }
                    }
                    s.stack
                        .extend(match self.rest_first(at, here, cond, els, s) {
                            true => [then, els],
                            false => [els, then],
                        });
                }
            },
            Term::Return(_) | Term::Open | Term::Unreachable | Term::Resume | Term::Cancelled => {}
        }
        false
    }

    /// Where block `next` goes on to from block `here`, when it only asks
    /// for the truth that `here` stored: a condition of `&&` or `||`, whose
    /// operands rustc branches on one by one.
    fn decided(&self, at: usize, here: u32, next: u32, s: &Scratch) -> Option<u32> {
        let record = &self.b.bodies[at];
        let block = |n: u32| self.b.blocks[(record.blocks + n) as usize];
        let rvalue = |v: u32| self.b.values[(record.values + v) as usize].rvalue;
        let Term::Branch { cond, then, els } = block(next).term else {
            return None;
        };
        let (mut asked, mut negated, mut steps) = (cond, false, 1);
        while let Rvalue::Unary {
            negate: false,
            operand,
            ..
        } = rvalue(asked)
        {
            (asked, negated, steps) = (operand, !negated, steps + 1);
        }
        let Rvalue::Read(Place::Local(l)) = rvalue(asked) else {
            return None;
        };
        let statements = |n: u32| &self.b.stmts[block(n).first as usize..block(n).end as usize];
        let own =
            |stmt: &&Stmt| !matches!(stmt.kind, StmtKind::Dead(_) | StmtKind::EndStorage { .. });
        let evaluates = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Value(_));
        let mut left = statements(next).iter().filter(own);
        if !left.all(evaluates) || statements(next).iter().filter(own).count() != steps {
            return None;
        }
        let stored = statements(here)
            .iter()
            .rev()
            .find_map(|stmt| match stmt.kind {
                StmtKind::Store { place, value } if place == Place::Local(l) => Some(value),
                _ => None,
            })?;
        let holds = match (s.sides[here as usize], s.values[stored as usize]) {
            (Some((cond, holds)), _) if cond == stored => holds,
            (_, Known::Scalar(bits)) => bits != 0,
            _ => return None,
        };
        Some(if holds != negated { then } else { els })
    }

    /// Whether rustc follows what remains of a match before the arm that
    /// condition `cond` of block `here` selects. One switch selects among
    /// integers or variants, and its last successor is followed first: the
    /// arm for any other value, then the variants from the last. (The order
    /// shows where one side leaves the scope of a local that the other
    /// reads.)
    fn rest_first(&self, at: usize, here: u32, cond: u32, els: u32, s: &Scratch) -> bool {
        let record = &self.b.bodies[at];
        let block = |n: u32| self.b.blocks[(record.blocks + n) as usize];
        let value = |v: u32| self.b.values[(record.values + v) as usize];
        match value(cond).rvalue {
            Rvalue::IsVariant { variant, .. } => {
                let mut next = els;
                for _ in 0..8 {
                    next = match block(next).term {
                        Term::Jump(next) | Term::FalseEdge { real: next, .. } => next,
                        Term::Branch { cond, .. } => match value(cond).rvalue {
                            Rvalue::IsVariant { variant: other, .. } => return other > variant,
                            _ => return true,
                        },
                        _ => return true,
                    };
                }
                true
            }
            Rvalue::Binary {
                op: BinOp::Eq,
                left,
                right,
            } => {
                let block = block(here);
                let source = self.b.stmts[block.first as usize..block.end as usize]
                    .iter()
                    .rev()
                    .find(|stmt| matches!(stmt.kind, StmtKind::Value(v) if v == cond));
                let ast = &self.k.files[record.source.0 as usize].ast;
                let written = source.is_none_or(|stmt| {
                    let node = ast.node(NodeId::from_index(stmt.source));
                    matches!(node.kind, Kind::Binary { .. })
                });
                match value(left).ty {
                    _ if written => false,
                    ty::BOOL => s.values[right as usize] == Known::Scalar(0),
                    t => t == ty::CHAR || ty::as_int(t).is_some(),
                }
            }
            _ => false,
        }
    }

    /// How far each local of body `at` is followed, what is assigned to it,
    /// and how many blocks lead to each of its blocks.
    fn plan(&self, at: usize, s: &mut Scratch) {
        let [locals, values, _, blocks, _] = self.b.ranges(at);
        s.entries.clear();
        s.entries.resize(blocks.len(), 0);
        s.sides.clear();
        s.sides.resize(blocks.len(), None);
        s.joined.clear();
        s.joined.resize(blocks.len(), false);
        for block in &self.b.blocks[blocks.clone()] {
            if let Term::Jump(next) | Term::FalseEdge { real: next, .. } = block.term {
                s.joined[next as usize] = true;
            }
            let mut enter = |next: u32| s.entries[next as usize] += 1;
            match block.term {
                Term::Jump(next)
                | Term::FalseEdge { real: next, .. }
                | Term::Unwind { next, .. }
                | Term::Cleanup { next, .. }
                | Term::Suspend { next, .. } => enter(next),
                Term::Branch { then, els, .. } => {
                    enter(then);
                    enter(els);
                }
                _ => {}
            }
        }
        s.follow.clear();
        let types = &self.typed.types;
        s.follow.extend(self.b.locals[locals].iter().map(|local| {
            match local.role {
                Role::Parameter(_) => Follow::Anywhere,
                _ if (self.typed.adts.of_ty(types, local.ty))
                    .is_some_and(|adt| self.typed.adts.adts[adt as usize].is_union) =>
                {
                    Follow::Never
                }
                _ => Follow::Unset,
            }
        }));
        for value in &self.b.values[values.clone()] {
            if let Rvalue::Borrow(place) = value.rvalue
                && let Some(l) = self.root(at, place)
            {
                s.follow[l as usize] = Follow::Never;
            }
        }
        s.stored.clear();
        s.stored.resize(s.follow.len(), NONE);
        s.stored_in.clear();
        s.stored_in.resize(s.follow.len(), NONE);
        s.near.clear();
        s.near.resize(values.len(), false);
        for (here, block) in (0..).zip(&self.b.blocks[blocks]) {
            let joined = s.joined[here as usize] && s.entries[here as usize] == 1;
            for stmt in &self.b.stmts[block.first as usize..block.end as usize] {
                match stmt.kind {
                    StmtKind::Value(v) => {
                        let rvalue = self.b.values[values.start + v as usize].rvalue;
                        if let Rvalue::Read(Place::Local(l)) = rvalue {
                            s.near[v as usize] = joined || s.stored_in[l as usize] == here;
                        }
                    }
                    StmtKind::Store { place, value } => {
                        if let Some(l) = self.root(at, place) {
                            if place == Place::Local(l) {
                                s.stored[l as usize] = value;
                                s.stored_in[l as usize] = here;
                            }
                            let follow = &mut s.follow[l as usize];
                            *follow = match *follow {
                                Follow::Unset => Follow::Anywhere,
                                Follow::Anywhere | Follow::InBlock => Follow::InBlock,
                                Follow::Never => Follow::Never,
                            };
                        }
                    }
                    StmtKind::Drop { place, .. } => {
                        if let Some(l) = self.root(at, place) {
                            s.follow[l as usize] = Follow::Never;
                        }
                    }
                    StmtKind::BindView(view) => {
                        if let Some(l) = self.root(at, self.b.view_binds[view as usize].place) {
                            s.follow[l as usize] = Follow::Never;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// The local that holds `place` itself, not through a reference.
    fn root(&self, at: usize, mut place: Place) -> Option<u32> {
        let first = self.b.bodies[at].projections;
        loop {
            match place {
                Place::Local(l) => return Some(l),
                Place::Projection(p) => {
                    let projection = &self.b.projections[(first + p) as usize];
                    if matches!(projection.kind, ProjKind::Deref { .. }) {
                        return None;
                    }
                    place = projection.base;
                }
                _ => return None,
            }
        }
    }

    /// What is known of value `v` of body `at`, evaluated now, and whether
    /// its evaluation ends the block.
    fn value(
        &mut self,
        at: usize,
        v: u32,
        s: &Scratch,
        report: &mut impl FnMut(Lint),
    ) -> (Known, bool) {
        let record = self.b.bodies[at];
        let value = self.b.values[(record.values + v) as usize];
        let ty = value.ty;
        let scalar = |v: u32| match s.values[v as usize] {
            Known::Scalar(bits) => Some(bits),
            _ => None,
        };
        let type_of = |v: u32| self.b.values[(record.values + v) as usize].ty;
        let known = |bits: Option<u128>| bits.map_or(Known::Nothing, Known::Scalar);
        match value.rvalue {
            Rvalue::Scalar(at) => (known(self.literal(self.b.scalars[at as usize])), false),
            Rvalue::Constant(def) => (known(self.named((at, v), Some(def), ty)), false),
            Rvalue::Assoc { def, args } => {
                let mut parts = self.typed.types.list(args).iter();
                let bits = match parts.any(|&part| self.typed.types.has_params(part)) {
                    true => None,
                    false => self.named((at, v), (args == List::EMPTY).then_some(def), ty),
                };
                (known(bits), false)
            }
            Rvalue::Read(place) => (self.read(at, place, s), false),
            Rvalue::Aggregate { args, .. } => match self.b.args[args as usize] {
                0..=FIELDS => (Known::Fields(v), false),
                _ => (Known::Nothing, false),
            },
            Rvalue::IsVariant { variant, place } => {
                let made = match self.read(at, place, s) {
                    Known::Fields(whole) => self.made(at, whole),
                    _ => None,
                };
                let holds = made.map(|(made, _)| u128::from(made == variant));
                (known(holds), false)
            }
            Rvalue::Unary {
                negate,
                literal,
                operand,
            } => {
                let given = scalar(operand);
                if let Some(float) = ty::as_float(ty) {
                    let sign = 1 << (float.bits() - 1);
                    return (known(given.map(|bits| bits ^ sign)), false);
                }
                let Some(int) = ty::as_int(ty) else {
                    let not = given.filter(|_| ty == ty::BOOL && !negate).map(|b| b ^ 1);
                    return (known(not), false);
                };
                let all = mask(int, self.on);
                if !negate {
                    return (known(given.map(|bits| !bits & all)), false);
                }
                let least = 1u128 << (int.bits(self.on) - 1);
                if !literal && given == Some(least) {
                    report(Lint::ArithmeticOverflow);
                    return (Known::Nothing, self.checks);
                }
                let negated = given.map(|bits| bits.wrapping_neg() & all);
                (known(negated), !literal && self.checks)
            }
            Rvalue::Binary { op, left, right } => {
                let operands = (scalar(left), scalar(right));
                self.binary(op, type_of(left), operands, report)
            }
            Rvalue::Cast { kind, value } => {
                let bits = scalar(value).and_then(|bits| self.cast(kind, bits, type_of(value), ty));
                (known(bits), false)
            }
            // (A constructor's call makes its aggregate in place.)
            Rvalue::Call { .. } if self.made(at, v).is_some() => (Known::Fields(v), false),
            Rvalue::Call { .. } => (Known::Nothing, true),
            _ => (Known::Nothing, false),
        }
    }

    /// `left op right` over operands of type `ty` (a shift's left one), and
    /// whether it checks something, which ends the block.
    fn binary(
        &self,
        op: BinOp,
        ty: TyId,
        (left, right): (Option<u128>, Option<u128>),
        report: &mut impl FnMut(Lint),
    ) -> (Known, bool) {
        let truth = |holds: bool| Known::Scalar(u128::from(holds));
        if let Some(float) = ty::as_float(ty) {
            let known = left.zip(right).and_then(|(a, b)| float_op(op, a, b, float));
            return (known.map_or(Known::Nothing, Known::Scalar), false);
        }
        let Some(int) = ty::as_int(ty) else {
            let both = left
                .zip(right)
                .filter(|_| matches!(ty, ty::BOOL | ty::CHAR));
            let known = both.map_or(Known::Nothing, |(a, b)| match (op, compare(op)) {
                (_, Some(holds)) => truth(holds(a.cmp(&b))),
                (BinOp::BitAnd, _) => Known::Scalar(a & b),
                (BinOp::BitOr, _) => Known::Scalar(a | b),
                (BinOp::BitXor, _) => Known::Scalar(a ^ b),
                _ => Known::Nothing,
            });
            return (known, false);
        };
        let width = u128::from(int.bits(self.on));
        match op {
            BinOp::Shl | BinOp::Shr => {
                // The amount's own bits: a negative one is a large one.
                if right.is_some_and(|by| by >= width) {
                    report(Lint::ArithmeticOverflow);
                    return (Known::Nothing, self.checks);
                }
                let known = left.zip(right).map_or(Known::Nothing, |(a, by)| {
                    let bits = match op {
                        BinOp::Shl => a << by,
                        _ if int.is_signed() => (signed(a, int, self.on) >> by) as u128,
                        _ => a >> by,
                    };
                    Known::Scalar(bits & mask(int, self.on))
                });
                (known, self.checks)
            }
            BinOp::Div | BinOp::Rem => {
                let result = left
                    .zip(right)
                    .map(|(a, b)| int_arith(op, a, b, int, self.on));
                match (right, result) {
                    (Some(0), _) | (_, Some(Err(_))) => {
                        report(Lint::UnconditionalPanic);
                        (Known::Nothing, true)
                    }
                    (_, Some(Ok(bits))) => (Known::Scalar(bits), true),
                    _ => (Known::Nothing, true),
                }
            }
            BinOp::Add | BinOp::Sub | BinOp::Mul => {
                let result = left
                    .zip(right)
                    .map(|(a, b)| int_arith(op, a, b, int, self.on));
                match result {
                    Some(Err(_)) => {
                        report(Lint::ArithmeticOverflow);
                        (Known::Nothing, self.checks)
                    }
                    Some(Ok(bits)) => (Known::Scalar(bits), self.checks),
                    None => (Known::Nothing, self.checks),
                }
            }
            _ => {
                let known = left.zip(right).map_or(Known::Nothing, |(a, b)| match op {
                    BinOp::BitAnd => Known::Scalar(a & b),
                    BinOp::BitOr => Known::Scalar(a | b),
                    BinOp::BitXor => Known::Scalar(a ^ b),
                    _ => compare(op).map_or(Known::Nothing, |holds| {
                        truth(holds(match int.is_signed() {
                            true => signed(a, int, self.on).cmp(&signed(b, int, self.on)),
                            false => a.cmp(&b),
                        }))
                    }),
                });
                (known, false)
            }
        }
    }

    /// `bits` of type `from` as type `to`.
    fn cast(&self, kind: CastKind, bits: u128, from: TyId, to: TyId) -> Option<u128> {
        let to_int = || ty::as_int(to).map(|int| mask(int, self.on));
        match kind {
            CastKind::IntegerToInteger => {
                let from: IntTy = ty::as_int(from)?;
                let wide = match from.is_signed() {
                    true => signed(bits, from, self.on) as u128,
                    false => bits,
                };
                Some(wide & to_int()?)
            }
            CastKind::BoolToInteger | CastKind::CharToInteger => Some(bits & to_int()?),
            CastKind::U8ToChar | CastKind::Identity => Some(bits),
            CastKind::IntegerToFloat => {
                let (from, to) = (ty::as_int(from)?, ty::as_float(to)?);
                let value = signed(bits, from, self.on);
                Some(match from.is_signed() && value < 0 {
                    true => softfloat::from_int(value.unsigned_abs(), true, to),
                    false => softfloat::from_int(bits, false, to),
                })
            }
            CastKind::FloatToFloat => Some(softfloat::convert(
                bits,
                ty::as_float(from)?,
                ty::as_float(to)?,
            )),
            // A NaN is zero, and what the type does not hold its nearest.
            CastKind::FloatToInteger => {
                let (from, to) = (ty::as_float(from)?, ty::as_int(to)?);
                let (size, negative) = softfloat::to_int(bits, from).unwrap_or((0, false));
                let all = mask(to, self.on);
                let most = all >> u32::from(to.is_signed());
                Some(match (negative, to.is_signed()) {
                    (false, _) => size.min(most),
                    (true, true) => size.min(most + 1).wrapping_neg() & all,
                    (true, false) => 0,
                })
            }
            _ => None,
        }
    }

    /// What `place` of body `at` holds.
    fn read(&self, at: usize, place: Place, s: &Scratch) -> Known {
        match place {
            Place::Local(l) => s.locals[l as usize],
            Place::Temporary(v) => s.values[v as usize],
            Place::Static(_) => Known::Nothing,
            Place::Projection(p) => {
                let record = &self.b.bodies[at];
                let projection = &self.b.projections[(record.projections + p) as usize];
                let Known::Fields(whole) = self.read(at, projection.base, s) else {
                    return Known::Nothing;
                };
                let Some((variant, args)) = self.made(at, whole) else {
                    return Known::Nothing;
                };
                let field = match projection.kind {
                    // (An enum's field is behind its variant, where rustc
                    // does not look.)
                    ProjKind::Field(field) => (!self.is_enum(variant)).then_some(field),
                    ProjKind::Element(at) => Some(at),
                    ProjKind::Index(v) => match s.values[v as usize] {
                        Known::Scalar(at) => u32::try_from(at).ok(),
                        _ => None,
                    },
                    _ => None,
                };
                let count = self.b.args[args as usize];
                match field.filter(|&field| field < count) {
                    Some(field) => s.values[self.b.args[(args + 1 + field) as usize] as usize],
                    None => Known::Nothing,
                }
            }
        }
    }

    /// The variant ([`NONE`] for a tuple or an array) and the operands of
    /// the aggregate that value `v` of body `at` makes.
    fn made(&self, at: usize, v: u32) -> Option<(u32, u32)> {
        let value = |v: u32| self.b.values[(self.b.bodies[at].values + v) as usize].rvalue;
        match value(v) {
            Rvalue::Aggregate { variant, args } => Some((variant, args)),
            Rvalue::Call { callee, args, .. } => match value(callee) {
                Rvalue::Function(def) => {
                    let adts = &self.typed.adts;
                    let &variant = adts.variant_of.get(&def)?;
                    (adts.variants[variant as usize].ctor == def).then_some((variant, args))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn is_enum(&self, variant: u32) -> bool {
        let adts = &self.typed.adts;
        variant != NONE && adts.adts[adts.variants[variant as usize].adt as usize].is_enum
    }

    /// Whether index projection `p` of an array is within it, if both the
    /// index and the length are known.
    fn index(&self, at: usize, p: u32, s: &Scratch) -> Option<bool> {
        let first = self.b.bodies[at].projections;
        let ProjKind::Index(v) = self.b.projections[(first + p) as usize].kind else {
            return None;
        };
        match s.values[v as usize] {
            Known::Scalar(index) => Some(index < self.length(at, p)?),
            _ => None,
        }
    }

    /// The length of the array that projection `p` of body `at` is of.
    fn length(&self, at: usize, p: u32) -> Option<u128> {
        let record = &self.b.bodies[at];
        let projection = &self.b.projections[(record.projections + p) as usize];
        let base = match projection.base {
            Place::Local(l) => self.b.locals[(record.locals + l) as usize].ty,
            Place::Projection(p) => self.b.projections[(record.projections + p) as usize].ty,
            Place::Temporary(v) => self.b.values[(record.values + v) as usize].ty,
            Place::Static(def) => self.typed.def_type(def)?,
        };
        let TyKind::Array { len_lo, len_hi, .. } = self.typed.types.kind(base) else {
            return None;
        };
        Some(u128::from(len_lo) | u128::from(len_hi) << 32)
    }

    fn literal(&self, scalar: Scalar) -> Option<u128> {
        match scalar {
            Scalar::Integer(bits) => Some(bits.get()),
            Scalar::Bool(b) => Some(u128::from(b)),
            Scalar::Char(c) => Some(u128::from(u32::from(c))),
            Scalar::Float(_, bits) => Some(bits.get()),
        }
    }

    /// What value `v` of body `at` is, which names a constant of type `ty`:
    /// `def`, or one of an impl that is not chosen yet.
    fn named(&mut self, (at, v): (usize, u32), def: Option<u32>, ty: TyId) -> Option<u128> {
        let number = ty::as_int(ty).is_some() || ty::as_float(ty).is_some();
        if !number && !matches!(ty, ty::BOOL | ty::CHAR) {
            return None;
        }
        if let Some(&bits) = self.settled.get(&(at as u32, v)) {
            return Some(bits);
        }
        let known = def.and_then(|def| self.constant(def, ty));
        if known.is_none() && self.open == 0 {
            self.asked.push(v);
        }
        known
    }

    /// The value of constant `def` of scalar type `ty`: what its initializer
    /// here returns, or its provider's.
    fn constant(&mut self, def: u32, ty: TyId) -> Option<u128> {
        if let Some(&known) = self.constants.get(&def) {
            return known;
        }
        let known = match self.k.imported.contains(def) {
            true => self.imported(def, ty),
            false => self.initialized(def),
        };
        self.constants.insert(def, known);
        known
    }

    fn imported(&self, def: u32, ty: TyId) -> Option<u128> {
        let (_, Decl::Const { value, .. }) = self.k.imported.decl(def)? else {
            return None;
        };
        let image = value?;
        let mut word = [0u8; 16];
        let count = image.len().min(16);
        word[..count].copy_from_slice(&image[..count]);
        let bits = u128::from_le_bytes(word);
        Some(ty::as_int(ty).map_or(bits, |int| bits & mask(int, self.on)))
    }

    fn initialized(&mut self, def: u32) -> Option<u128> {
        let b = self.b;
        let bodies = self.initializers.get_or_insert_with(|| {
            let constant = |record: &BodyRecord| {
                record.kind == BodyKind::Initializer(InitKind::Const)
                    && record.closure == NONE
                    && record.inline == NONE
            };
            (0..)
                .zip(&b.bodies)
                .filter(|(_, r)| constant(r))
                .map(|(at, r)| (r.def, at))
                .collect()
        });
        let &at = bodies.get(&def)?;
        if self.open == DEPTH {
            return None;
        }
        // One that needs itself is an error of its own.
        self.constants.insert(def, None);
        self.open += 1;
        let mut scratch = Scratch::default();
        self.plan(at as usize, &mut scratch);
        let returned = self.follow(at as usize, &mut scratch, None);
        self.open -= 1;
        match returned {
            Known::Scalar(bits) => Some(bits),
            _ => None,
        }
    }
}

/// `a op b` over floats of type `ty`: a float, or the truth of a comparison.
fn float_op(op: BinOp, a: u128, b: u128, ty: FloatTy) -> Option<u128> {
    use softfloat::Op;
    let op = match op {
        BinOp::Add => Op::Add,
        BinOp::Sub => Op::Sub,
        BinOp::Mul => Op::Mul,
        BinOp::Div => Op::Div,
        BinOp::Rem => Op::Rem,
        // Nothing but `!=` holds of a NaN.
        _ => {
            let holds = compare(op)?;
            let order = softfloat::compare(a, b, ty);
            return Some(u128::from(order.map_or(op == BinOp::Ne, holds)));
        }
    };
    Some(softfloat::binary(op, a, b, ty))
}

impl Scratch {
    /// Local `l` is assigned `known`.
    fn store(&mut self, l: u32, known: Known) {
        self.locals[l as usize] = match self.follow[l as usize] {
            Follow::Never => Known::Nothing,
            Follow::InBlock => {
                self.passing.push(l);
                known
            }
            Follow::Unset | Follow::Anywhere => known,
        };
    }

    /// Forgets the locals that are known only within a block.
    fn end_block(&mut self) {
        for l in self.passing.drain(..) {
            self.locals[l as usize] = Known::Nothing;
        }
    }
}
