//! Places of type `!` that no expression reads.
//!
//! An expression of type `!` has diverged, but naming a place does not
//! read it: `let _ = *p;` and `&raw const *p` with `p: *const !` go on.
//! Such a place neither ends its block nor coerces to another type
//! (rustc's `expr_guaranteed_to_constitute_read_for_never`).
//!
//! The body's parents are listed once a place is found to have type `!`.

use super::body::Body;
use super::infer::T;
use crate::names::FxMap;
use crate::names::walk;
use crate::syntax::{Ast, BinOp, Kind, NodeId, PatFlavor, UnOp};

impl Body<'_, '_> {
    /// Whether `node` of type `t` is known to have diverged: its type is
    /// `!`, and it is a value or a place its parent reads.
    #[inline]
    pub(super) fn diverges(&mut self, node: NodeId, t: T) -> bool {
        self.is_never(t) && self.reads_never(node)
    }

    /// Whether evaluating `node`, of type `!`, yields its value.
    pub(super) fn reads_never(&mut self, node: NodeId) -> bool {
        let inner = self.ungrouped(node);
        if !self.is_place(inner) {
            return true;
        }
        let (ast, root) = (self.ast, self.root);
        let parents = (self.sem.parents).get_or_insert_with(|| walk::parents(ast, root));
        reads(ast, parents, inner)
    }
}

/// Whether the parent of place `node` reads it, by the `parents` of the
/// body's nodes.
fn reads(ast: &Ast, parents: &FxMap<u32, u32>, mut node: NodeId) -> bool {
    while let Some(&parent) = parents.get(&node.index()) {
        let parent = NodeId::from_index(parent);
        match ast.node(parent).kind {
            Kind::Group(_) | Kind::Attributed { .. } => {
                node = parent;
                continue;
            }
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
                operand,
            } if operand == node => return false,
            Kind::Field { value, .. } if value == node => return false,
            Kind::Binary {
                op: BinOp::Assign,
                left,
                right,
            } => {
                if left == node {
                    return false;
                }
                if right == node {
                    return !matches!(ast.node(left).kind, Kind::Wildcard);
                }
            }
            Kind::Match { scrutinee, arms } if scrutinee == node => {
                return ast.list(arms).iter().all(|&arm| {
                    match ast.node(owned(ast, NodeId::from_index(arm))).kind {
                        Kind::Arm { pat, .. } => pattern_reads(ast, pat),
                        _ => true,
                    }
                });
            }
            Kind::LetCondition { pat, value } if value == node => return pattern_reads(ast, pat),
            Kind::Let(id) if ast.let_stmt(id).init == Some(node) => {
                return pattern_reads(ast, ast.let_stmt(id).pat);
            }
            _ => {}
        }
        break;
    }
    true
}

/// `node` inside its attributes and parentheses.
fn owned(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Attributed { owned: inner, .. } | Kind::Group(inner) = ast.node(node).kind {
        node = inner;
    }
    node
}

/// Whether matching a place of type `!` against `pat` reads it, whichever
/// alternative matches: all but `_` does.
fn pattern_reads(ast: &Ast, pat: NodeId) -> bool {
    match ast.node(owned(ast, pat)).kind {
        Kind::Wildcard => false,
        Kind::Pattern {
            flavor: PatFlavor::Or,
            children,
            ..
        } => (ast.list(children).iter()).all(|&pat| pattern_reads(ast, NodeId::from_index(pat))),
        _ => true,
    }
}
