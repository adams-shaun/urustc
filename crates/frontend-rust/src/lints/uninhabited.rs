//! `uninhabited_static`, deny by default: a static of a type without
//! values, itself or a foreign one. No initializer can make its value, and
//! no program can read it.

use super::{LResult, Lint, LintError, Linter};
use crate::names::{DefKind, NONE};
use crate::syntax::NodeId;
use crate::types::Typed;

const MESSAGE: &str = "static of uninhabited type";

/// Reports each such static of the crate, in definition order.
pub fn check(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let k = linter.k;
    for def in k.own_defs() {
        let d = &k.defs[def as usize];
        if d.kind != DefKind::Static || d.file == NONE {
            continue;
        }
        let ty = typed.def_ty[def as usize];
        if ty == NONE || typed.layouts.get(ty).is_inhabited() {
            continue;
        }
        let node = NodeId::from_index(d.node);
        let offset = k.files[d.file as usize].ast.node(node).span.lo;
        let levels = linter.levels(def)?;
        let error = LintError::new(d.file, offset, MESSAGE);
        linter.report(&levels, Lint::UninhabitedStatic, error)?;
    }
    Ok(())
}
