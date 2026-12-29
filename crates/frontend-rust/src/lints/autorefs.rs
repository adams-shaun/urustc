//! `dangerous_implicit_autorefs`, after rustc_lint's
//! `ImplicitAutorefs`, deny by default: an implicit borrow of a place
//! that, through field and index projections, dereferences a raw
//! pointer. The borrow (rustc's `has_implicit_borrow` after
//! `peel_derefs_adjustments`) is one of
//!
//! - a field expression's last autoderef step when it is an overloaded
//!   `Deref`: the node's `Method` fact with no references dereferenced after
//!   it ([`crate::types::derefsource`]);
//! - an overloaded index's borrow of its base;
//! - the operand's borrow in `&raw const *operand`, whose `*` is overloaded;
//! - the receiver's in the call of a method that its library marks with
//!   `#[rustc_no_implicit_autorefs]`, such as `<[T]>::len`, but not if an
//!   array becomes a slice after it.
//!
//! Each finding is reported at that expression, in the late lint pass
//! with the call lints ([`super::staticrefs::check_call_lints`]).

use super::Linter;
use super::nullargs::ungrouped;
use crate::metadata::NO_AUTOREF;
use crate::names::{NONE, node_key};
use crate::syntax::{Ast, Kind, NodeId, UnOp};
use crate::types::ty::{TyId, TyKind};
use crate::types::{Fact, Typed};

pub const AUTOREF: &str =
    "implicit autoref creates a reference to the dereference of a raw pointer";

/// The implicit autorefs of raw pointer places: `(node_key(file, node),
/// report offset)`.
pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Vec<(u64, u32)> {
    let k = linter.k;
    let facts = &typed.facts;
    let mut found = Vec::new();
    let marked = |callee: TyId| {
        let TyKind::FnItem { def, .. } = typed.types.kind(callee) else {
            return false;
        };
        let written = linter.coherence.get(&def);
        written.is_some_and(|marks| marks & NO_AUTOREF != 0) || k.imported.takes_no_autoref(def)
    };
    for &(key, fact) in facts {
        let Fact::Method { callee, unsize, .. } = fact else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, key as u32);
        let ast = &k.files[file as usize].ast;
        let node = NodeId::from_index(node);
        let base = match ast.node(node).kind {
            Kind::Field { value, .. } => {
                let lo = facts.partition_point(|f| f.0 < key);
                let hi = facts.partition_point(|f| f.0 <= key);
                // References dereferenced after the overloaded step.
                if facts[lo..hi]
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::AutoDeref(n) if n > 0))
                {
                    continue;
                }
                value
            }
            Kind::Index { value, .. } => value,
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => operand,
            Kind::MethodCall(id) if !unsize => ast.method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } if !unsize => receiver,
            _ => continue,
        };
        if !raw_place(ast, typed, file, base) {
            continue;
        }
        let node = match ast.node(node).kind {
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. } if !marked(callee) => continue,
            Kind::Unary { .. } => match raw_borrow(ast, node) {
                Some(borrow) => borrow,
                None => continue,
            },
            _ => node,
        };
        found.push((node_key(file, node.index()), ast.node(node).span.lo));
    }
    found
}

/// The `&raw const` or `&raw mut` of place `node`.
fn raw_borrow(ast: &Ast, node: NodeId) -> Option<NodeId> {
    let borrows = |kind| match kind {
        Kind::Unary {
            op: UnOp::RawConst | UnOp::RawMut,
            operand,
        } => ungrouped(ast, operand) == node,
        _ => false,
    };
    let at = ast.nodes().iter().position(|n| borrows(n.kind))?;
    Some(NodeId::from_index(at as u32))
}

/// Whether `node`, through field and index projections (rustc's
/// `peel_place_mappers`), dereferences a raw pointer.
fn raw_place(ast: &Ast, typed: &Typed, file: u32, mut node: NodeId) -> bool {
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            Kind::Field { value, .. } | Kind::Index { value, .. } => node = value,
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => {
                let operand = ungrouped(ast, operand);
                let types = &typed.node_types[file as usize];
                return types.get(operand.index() as usize).is_some_and(|&t| {
                    t != NONE && matches!(typed.types.kind(t), TyKind::Pointer { .. })
                });
            }
            _ => return false,
        }
    }
}
