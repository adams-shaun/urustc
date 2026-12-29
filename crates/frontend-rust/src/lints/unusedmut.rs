//! `unused_mut`: a binding that is `mut` for nothing. The ownership proof
//! ([`crate::ownership::Mutables`]) finds what changes after it may have been
//! written, as rustc's borrow check does: a second assignment, one of a part,
//! a mutable borrow, and any of them in a closure that captures the binding.
//! One that nothing reached ever writes is left to other lints, and so is a
//! name with a leading `_`.

use super::nodes::Nodes;
use super::{LResult, Lint, LintError, Linter};
use crate::ownership::Mutables;
use crate::syntax::{Kind, NodeId};

const UNUSED: &str = "variable does not need to be mutable";

/// Whether the bodies' bindings are to be gathered for [`check`].
pub fn asks(linter: &Linter<'_>) -> bool {
    linter.k.hosted && !linter.silent()
}

/// Reports the written bindings that nothing changes.
pub fn check(linter: &mut Linter<'_>, mut found: Mutables) -> LResult<()> {
    let k = linter.k;
    found.changed.sort_unstable();
    found.written.sort_unstable();
    found.written.dedup();
    let mut idle = Vec::new();
    for def in found.written {
        if found.changed.binary_search(&def).is_ok() {
            continue;
        }
        let d = &k.defs[def as usize];
        let source = &k.files[d.file as usize];
        let node = NodeId::from_index(d.node);
        if let Kind::Binding {
            mutable: true,
            by_ref: false,
            name,
            ..
        } = source.ast.node(node).kind
            && !source.text[name.range()].starts_with('_')
        {
            idle.push((d.file, source.ast.node(node).span.lo, node));
        }
    }
    idle.sort_unstable_by_key(|&(file, at, _)| (file, at));
    let mut around = Nodes::default();
    for (file, at, node) in idle {
        let levels = around.levels(linter, file, node)?;
        linter.report(&levels, Lint::UnusedMut, LintError::new(file, at, UNUSED))?;
    }
    Ok(())
}
