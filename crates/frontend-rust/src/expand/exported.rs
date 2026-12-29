//! Exported macros that a macro defines. `#[macro_export]` puts a
//! `macro_rules!` macro at the crate root, but resolution cannot wait there
//! for the definitions that no expansion has made yet, so rustc wants such
//! a macro named by itself, and no path through a module, as `crate::made!`
//! (`macro_expanded_macro_exports_accessed_by_absolute_paths`, a lint that
//! only the crate's own levels decide). An import has its place, so a path to
//! `pub use made as other;` is fine.

use super::{Pending, Session, State};
use crate::lexer::Span;
use crate::lints::Lint;
use crate::names::imports::ImportKind;
use crate::names::intern::NameId;
use crate::names::{Crate, Ns, Origin};

const BY_PATH: &str = "macro-expanded `macro_export` macros from the current crate cannot be \
                       referred to by absolute paths";

impl State {
    /// Records exported macro `mac` of a crate if text that no file holds
    /// defines it, at `lo` of unit `file`.
    pub(super) fn note_made_export(&mut self, mac: u32, file: u32, lo: u32) {
        if self.config.session.is_some() && lo >= self.files[file as usize].src_len {
            self.made_exports.push(mac);
        }
    }

    /// Whether `name` is itself such a macro at the root, and no import of
    /// one.
    fn made_at_root(&self, k: &Crate, name: NameId) -> bool {
        k.binding(k.modules[0].scope, Ns::Macro, name)
            .filter(|binding| binding.origin == Origin::Direct)
            .and_then(|binding| self.rec_of_def.get(&binding.def))
            .is_some_and(|mac| self.made_exports.contains(mac))
    }

    /// Reports the path at `site` that names one of these macros at the
    /// root, under lint chain link `link`.
    fn exported_by_path(&mut self, k: &Crate, link: u32, site: (u32, u32)) {
        let link = self.crate_link(k, link);
        let lint = Lint::MacroExpandedMacroExportsAccessedByAbsolutePaths;
        self.hold_lint(link, lint, site, BY_PATH.into());
    }
}

impl Session<'_> {
    /// Reports macro `mac`, which path `segments` of unit `file` names from
    /// module and scope `start`, if a macro made it an export.
    pub(super) fn check_export_path(
        &mut self,
        (file, link): (u32, u32),
        start: (u32, u32),
        (absolute, segments): (bool, &[(Span, bool)]),
        mac: u32,
    ) {
        if !self.state().made_exports.contains(&mac) {
            return;
        }
        let Some((&(last, _), prefix)) = segments.split_last() else {
            return;
        };
        let name = self.intern_span(file, last);
        let module = self.rooted_path_module(file, start, absolute, prefix, &mut false);
        let (k, state) = self.parts();
        let rooted = module.is_some_and(|(scope, _)| scope == k.modules[0].scope);
        if rooted && state.made_at_root(k, name) {
            state.exported_by_path(k, link, (file, segments[0].0.lo));
        }
    }

    /// Reports the macro `name` that invocation `p` from a
    /// `local_inner_macros` body names in the root scope `scope` of its crate.
    pub(super) fn check_export_at(&mut self, p: &Pending, scope: u32, name: NameId) {
        let (k, state) = self.parts();
        if scope == k.modules[0].scope && state.made_at_root(k, name) {
            let lo = k.files[p.ctx.file as usize].ast.node(p.node).span.lo;
            state.exported_by_path(k, p.ctx.lint, (p.ctx.file, lo));
        }
    }

    /// Reports the resolved imports of such macros.
    pub(super) fn check_export_imports(&mut self) {
        let (k, state) = self.parts();
        if state.made_exports.is_empty() {
            return;
        }
        for (id, import) in k.imports.iter().enumerate() {
            // (A name without a path is found in scope.)
            if import.kind != ImportKind::Single || import.segs.1 < 2 && !import.starts_at_root() {
                continue;
            }
            let Some(&(scope, name)) = k.import_sources.get(id) else {
                continue;
            };
            if scope == k.modules[0].scope && state.made_at_root(k, name) {
                state.exported_by_path(k, import.lint, (import.file, import.offset));
            }
        }
    }
}
