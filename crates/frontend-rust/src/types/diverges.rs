//! Whether control has left a body where typing has got to, and what that
//! leaves unreachable (rustc's `Diverges` and `warn_if_unreachable`).
//!
//! An expression is typed as if control reaches it: the state starts anew
//! and joins that before it once the expression is typed. So an operand
//! after one that left is unreachable, and so is the operation itself, but
//! not what the operand holds. The first of them is reported, and nothing
//! more until control is back: the state remembers that it was.

use super::body::Body;
use super::{SiteLint, TResult};
use crate::names::walk;
use crate::syntax::{Kind, NodeId, UnOp};
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign};

/// Whether control has left the code before a node.
///
/// A sequence of parts leaves if one of them does (`|`), and is reported if
/// one is; alternatives leave if all do (`&`), and are reported if all are.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Diverges(u8);

impl Diverges {
    /// Control may get here.
    pub const MAYBE: Diverges = Diverges(0);
    /// It has left.
    pub const ALWAYS: Diverges = Diverges(1);
    /// It has, and what follows is reported.
    pub(super) const WARNED: Diverges = Diverges(3);

    /// Whether control has left.
    #[inline]
    pub fn is_always(self) -> bool {
        self != Diverges::MAYBE
    }
}

impl BitOr for Diverges {
    type Output = Diverges;

    fn bitor(self, other: Diverges) -> Diverges {
        Diverges(self.0 | other.0)
    }
}

impl BitAnd for Diverges {
    type Output = Diverges;

    fn bitand(self, other: Diverges) -> Diverges {
        Diverges(self.0 & other.0)
    }
}

impl BitOrAssign for Diverges {
    fn bitor_assign(&mut self, other: Diverges) {
        *self = *self | other;
    }
}

impl BitAndAssign for Diverges {
    fn bitand_assign(&mut self, other: Diverges) {
        *self = *self & other;
    }
}

/// What control does not reach, as its report names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreached {
    Statement,
    Expression,
    /// A call whose arguments (or callee) left.
    Call,
    /// The arm of a `match` whose scrutinee left.
    Arm,
    /// The block of an `if` or a `while` whose condition left.
    Body,
}

impl Body<'_, '_> {
    /// Starts the state anew for what follows, which is dead if control has
    /// left: the state until here.
    #[inline]
    pub(super) fn restart(&mut self) -> Diverges {
        let old = std::mem::replace(&mut self.div, Diverges::MAYBE);
        self.dead |= old.is_always();
        old
    }

    /// Reports `node`, the next one control would reach, if control has
    /// left and nothing after that is reported yet.
    #[inline]
    pub(super) fn reach(&mut self, node: NodeId, what: Unreached) -> TResult<()> {
        match self.div == Diverges::ALWAYS {
            true => self.unreached(node, what),
            false => Ok(()),
        }
    }

    /// Reports expression `node`, whose operands are typed, if one of them
    /// left: a block, a branch and a loop report their own parts, and a
    /// cast of what diverges only gives it a type.
    #[inline]
    pub(super) fn reach_operation(&mut self, node: NodeId) -> TResult<()> {
        match self.div == Diverges::ALWAYS {
            true => self.unreached_operation(node),
            false => Ok(()),
        }
    }

    /// Reports argument `next` of `args` if it is a closure: closures are
    /// typed after the other arguments, but reached in their order.
    #[inline]
    pub(super) fn reach_closure(&mut self, args: &[u32], next: usize) -> TResult<()> {
        if self.div == Diverges::ALWAYS
            && let Some(&next) = args.get(next)
            && super::control::closure_argument(self.ast, NodeId::from_index(next))
        {
            return self.unreached(NodeId::from_index(next), Unreached::Expression);
        }
        Ok(())
    }

    #[cold]
    fn unreached(&mut self, node: NodeId, what: Unreached) -> TResult<()> {
        let Some(node) = walk::active(self.ast, self.configured, node) else {
            return Ok(());
        };
        // What a macro call wrote reports itself.
        if matches!(self.ast.node(node).kind, Kind::Expansion { .. }) {
            return Ok(());
        }
        self.unreached_at(node, self.ast.node(node).span.lo, what)
    }

    #[cold]
    fn unreached_operation(&mut self, node: NodeId) -> TResult<()> {
        let ast = self.ast;
        let start = |node: NodeId| ast.node(node).span.lo;
        let (offset, what) = match ast.node(node).kind {
            Kind::Group(_)
            | Kind::Attributed { .. }
            | Kind::Expansion { .. }
            | Kind::Label { .. }
            | Kind::Block { .. }
            | Kind::TryBlock(_)
            | Kind::If { .. }
            | Kind::LetCondition { .. }
            | Kind::Loop(_)
            | Kind::While { .. }
            | Kind::For { .. }
            | Kind::Match { .. }
            | Kind::Cast { .. }
            | Kind::Unary {
                op: UnOp::Await, ..
            } => return Ok(()),
            // Its operators' calls: `Try::branch` and `RangeInclusive::new`.
            Kind::Unary { op: UnOp::Try, .. }
            | Kind::Range {
                start: Some(_),
                end: Some(_),
                inclusive: true,
            } => (start(node), Unreached::Call),
            Kind::Call { callee, .. } => (start(callee), Unreached::Call),
            Kind::MethodCall(call) => (ast.method(call).name.lo, Unreached::Call),
            Kind::GenericMethodCall { method, .. } => (start(method), Unreached::Call),
            _ => (start(node), Unreached::Expression),
        };
        self.unreached_at(node, offset, what)
    }

    fn unreached_at(&mut self, node: NodeId, offset: u32, what: Unreached) -> TResult<()> {
        self.div = Diverges::WARNED;
        if !self.cx.asks_unreachable() {
            return Ok(());
        }
        let (outer, is_statement) = self.reached_as(node);
        let offset = match offset == self.ast.node(node).span.lo {
            true => self.ast.node(outer).span.lo,
            false => offset,
        };
        let what = match what {
            Unreached::Expression if is_statement => Unreached::Statement,
            what => what,
        };
        self.site_lint_at(node, offset, SiteLint::Unreachable(what))
    }

    /// Expression `node` with its label or in the parentheses around it, and
    /// whether it is the last one a macro called as a statement wrote, a
    /// statement too.
    fn reached_as(&mut self, mut node: NodeId) -> (NodeId, bool) {
        let ast = self.ast;
        let parents = self.parents();
        let parent = |node: NodeId| Some(NodeId::from_index(*parents.get(&node.index())?));
        // (Not those around a macro call.)
        while let Some(holder) = parent(node)
            && matches!(ast.node(holder).kind, Kind::Group(_) | Kind::Label { .. })
            && let (span, inner) = (ast.node(holder).span, ast.node(node).span)
            && span.lo <= inner.lo
            && inner.hi <= span.hi
        {
            node = holder;
        }
        let (outer, mut at) = (node, node);
        let mut is_expanded = false;
        while let Some(holder) = parent(at) {
            match ast.node(holder).kind {
                Kind::Expansion { tail, .. } if tail == Some(at) => is_expanded = true,
                Kind::Attributed { .. } => {}
                Kind::Statement { .. } | Kind::Expansion { .. } => return (outer, is_expanded),
                Kind::Block { tail, .. } => return (outer, is_expanded && tail != Some(at)),
                _ => break,
            }
            at = holder;
        }
        (outer, false)
    }
}
