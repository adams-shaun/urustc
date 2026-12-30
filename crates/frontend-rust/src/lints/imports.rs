//! Three lints of names and imports, both denied by default.
//!
//! `pub_use_of_private_extern_crate`: a public import of a crate whose
//! `extern crate` declaration is private. Any other private item is an error
//! there. The import has its own visibility
//! ([`crate::names::Crate::widens_private_crate`]).
//!
//! `ambiguous_glob_imports`: the use of a name that globs of another crate
//! give several definitions ([`crate::names::Ambiguous::Abroad`]), at the
//! levels of the crate.
//!
//! `proc_macro_derive_resolution_fallback`: a path in a module that a derive
//! generated, to an item beside that module
//! ([`crate::names::Crate::derive_modules`]).

use super::{LResult, Lint, LintError, Linter};
use crate::names::{DefKind, NONE, Ns, Origin};

/// Reports the imports in their order.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    if !k.imported.has_hosted_library() {
        return Ok(());
    }
    if !k.disputed_uses.is_empty() {
        let levels = linter.levels(k.root_def)?;
        let mut uses = k.disputed_uses.clone();
        uses.sort_unstable_by_key(|&(file, offset, _)| (file, offset));
        uses.dedup();
        for (file, offset, name) in uses {
            let message = format!("`{}` is ambiguous", k.name(name));
            let error = LintError::new(file, offset, message);
            linter.report(&levels, Lint::AmbiguousGlobImports, error)?;
        }
    }
    if !k.derive_fallbacks.is_empty() {
        let mut uses = k.derive_fallbacks.clone();
        uses.sort_unstable_by_key(|&(file, offset, _, ns)| (file, offset, ns as u8));
        uses.dedup();
        // The innermost node at each of them has its levels.
        let mut innermost = vec![None; uses.len()];
        super::nodes::visit(linter, |file, node| {
            let span = k.files[file as usize].ast.node(node).span;
            let first = uses.partition_point(|u| (u.0, u.1) < (file, span.lo));
            let end = uses.partition_point(|u| (u.0, u.1) < (file, span.hi));
            innermost[first..end].fill(Some(node));
        });
        let mut nodes = super::nodes::Nodes::default();
        for ((file, offset, name, ns), node) in uses.into_iter().zip(innermost) {
            let node = node.unwrap_or(k.files[file as usize].ast.root());
            let levels = nodes.levels(linter, file, node)?;
            let what = match ns {
                Ns::Type => "type",
                _ => "value",
            };
            let message = format!("cannot find {what} `{}` in this scope", k.name(name));
            let error = LintError::new(file, offset, message);
            linter.report(&levels, Lint::ProcMacroDeriveResolutionFallback, error)?;
        }
    }
    for &at in &k.import_bindings {
        let binding = &k.bindings[at as usize];
        let is_crate = k.defs[binding.def as usize].kind == DefKind::ExternCrate;
        if !is_crate || binding.origin != Origin::Import || binding.import == NONE {
            continue;
        }
        // (The declaration itself, and no import of it.)
        let import = &k.imports[binding.import as usize];
        let (scope, name) = k.import_sources[binding.import as usize];
        let Some(source) = k.binding(scope, Ns::Type, name) else {
            continue;
        };
        if k.widens_private_crate(import, &source) {
            let levels = linter.chain_levels(import.lint);
            let message = format!(
                "extern crate `{}` is private and cannot be re-exported",
                k.name(name)
            );
            let error = LintError::new(import.file, import.offset, message);
            linter.report(&levels, Lint::PubUseOfPrivateExternCrate, error)?;
        }
    }
    Ok(())
}
