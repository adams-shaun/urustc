//! Two lints of names and imports, both denied by default.
//!
//! `pub_use_of_private_extern_crate`: a public import of a crate whose
//! `extern crate` declaration is private. Any other private item is an error
//! there. The import has its own visibility
//! ([`crate::names::Crate::widens_private_crate`]).
//!
//! `ambiguous_glob_imports`: the use of a name that globs of another crate
//! give several definitions ([`crate::names::Ambiguous::Abroad`]), at the
//! levels of the crate.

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
        if k.widens_private_crate(import, source) {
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
