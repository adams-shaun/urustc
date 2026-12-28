//! Places of type `!` that no expression reads.
//!
//! An expression of type `!` has diverged, but naming a place does not
//! read it: `let _ = *p;` and `&raw const *p` with `p: *const !` go on.
//! Such a place neither ends its block nor coerces to another type
//! (rustc's `expr_guaranteed_to_constitute_read_for_never`).
//!
//! The parents are searched only for a place found to have type `!`.

use super::body::Body;
use super::infer::T;
use crate::syntax::{Ast, BinOp, Kind, NodeId, PatFlavor, UnOp};

impl Body<'_, '_> {
    /// Whether `node` of type `t` is known to have diverged: its type is
    /// `!`, and it is a value or a place its parent reads.
    pub(super) fn diverges(&mut self, node: NodeId, t: T) -> bool {
        self.is_never(t) && self.reads_never(node)
    }

    /// Whether evaluating `node`, of type `!`, yields its value.
    pub(super) fn reads_never(&mut self, node: NodeId) -> bool {
        let inner = self.ungrouped(node);
        !self.is_place(inner) || reads(self.ast, inner)
    }
}

/// Whether the parent of place `node` reads it.
pub(super) fn reads(ast: &Ast, mut node: NodeId) -> bool {
    // A parent follows its operands, but for one that stands in a macro
    // call's node.
    let nodes = ast.nodes();
    let mut left = nodes.len();
    let mut at = node.index() as usize;
    while left > 0 {
        left -= 1;
        at = if at + 1 == nodes.len() { 0 } else { at + 1 };
        let holder = NodeId::from_index(at as u32);
        match nodes[at].kind {
            Kind::Group(inner) | Kind::Attributed { owned: inner, .. } if inner == node => {
                node = holder;
                left = nodes.len();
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
