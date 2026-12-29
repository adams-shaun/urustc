//! Which points of a body control reaches, by the types of its values and
//! by the statements that leave.

use super::Walk;
use crate::syntax::{Kind, NodeId, UnOp};

/// Whether control reaches a point of the body.
///
/// [`Graph::dead`]: crate::regions::graph::Graph::dead
#[derive(Clone, Copy)]
pub(super) struct Flow {
    /// By the types: a value of type `!` ends it.
    pub(super) reachable: bool,
    /// By the statements that leave ([`Graph::dead`]): a place of type `!`
    /// that nothing reads does not end it.
    pub(super) dead: bool,
}

impl Flow {
    /// Where no branch has ended yet.
    pub(super) const NONE: Flow = Flow {
        reachable: false,
        dead: true,
    };

    /// Where either ends.
    pub(super) fn join(&mut self, other: Flow) {
        self.reachable |= other.reachable;
        self.dead &= other.dead;
    }
}

impl Walk<'_, '_> {
    /// Calls `requires` for path `node`: what a type that the path writes
    /// needs is required of code that is never run too (rustc's user type
    /// annotations, which no block holds).
    pub(super) fn as_written<R>(
        &mut self,
        node: NodeId,
        requires: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let dead = self.rx.g.dead;
        if dead && self.writes_types(node) {
            self.rx.g.dead = false;
        }
        let out = requires(self);
        self.rx.g.dead = dead;
        out
    }

    /// Whether type or value path `node` writes a type or an argument.
    pub(super) fn writes_types(&self, node: NodeId) -> bool {
        match self.ast.node(node).kind {
            Kind::Path { segments, .. } => {
                let mut segments = self.ast.list(segments).iter();
                segments.any(|&s| self.writes_types(NodeId::from_index(s)))
            }
            Kind::Applied { .. } | Kind::Qualified { .. } | Kind::GenericMethodCall { .. } => true,
            _ => false,
        }
    }

    pub(super) fn flow(&self) -> Flow {
        Flow {
            reachable: self.reachable,
            dead: self.rx.g.dead,
        }
    }

    /// Goes on from a point that `flow` states.
    pub(super) fn resume(&mut self, flow: Flow) {
        self.reachable = flow.reachable;
        self.rx.g.dead = flow.dead;
    }

    /// Goes on after the call at `node` of `kind`: nothing runs after one
    /// that cannot return. The value of a `?` or an `.await` is not its
    /// call's: what follows one that has none is still checked.
    pub(super) fn after_call(&mut self, node: NodeId, kind: Kind) {
        if let Kind::Unary {
            op: UnOp::Try | UnOp::Await,
            ..
        } = kind
        {
            return;
        }
        let typed = self.rx.typed;
        let returns = crate::regions::node_type(typed, self.file, node)
            .zip(self.owner)
            .is_none_or(|(ty, owner)| typed.call_returns(self.rx.k, owner, ty));
        self.reachable &= returns;
        if !returns {
            self.rx.g.stop();
        }
    }
}
