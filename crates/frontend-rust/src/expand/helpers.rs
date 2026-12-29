//! A derive's helper attribute that stands before the derive on its item
//! (`#[helper] #[derive(Entry)] struct S;`, `legacy_derive_helpers`): the
//! helpers are in scope from the derive on, but rustc also takes one there
//! that no attribute macro is, with a lint denied by default.

use super::attrs::{AttrWork, Owner};
use super::derive::unwrapped_entry;
use super::procedural::interface::EntryKind;
use super::{ExpandError, MacroKind, Resolved, Session};
use crate::attr::{Attr, AttrKind};
use crate::lexer::Span;
use crate::lints::Lint;
use crate::names::{NONE, NameError};
use crate::syntax::Kind;

const EARLY: &str = "derive helper attribute is used before it is introduced";
const AMBIGUOUS: &str = "attribute is ambiguous between a macro in scope and a derive's helper";

impl Session<'_> {
    /// What candidate `w`, one name at `name`, is if a derive after it on
    /// its item has that helper attribute; `found`, the attribute macro of
    /// that name in scope, makes it ambiguous.
    pub(super) fn early_helper(
        &mut self,
        w: &AttrWork,
        name: Span,
        found: bool,
    ) -> Result<Option<Resolved>, ExpandError> {
        let Some(derive) = self.derive_with_helper(w, name) else {
            return Ok(None);
        };
        if found {
            let error = NameError::new(w.ctx.file, w.attr.span.lo, AMBIGUOUS);
            return Err(self.name_error(error));
        }
        Ok(Some(Resolved::Helper(derive)))
    }

    /// The derive entry with the helper attribute at `name` that a `derive`
    /// after candidate `w` names.
    fn derive_with_helper(&mut self, w: &AttrWork, name: Span) -> Option<u32> {
        // (Only a crate of a rustc command line has other crates' derives.)
        if self.procedural.crates.is_empty() || w.owner != Owner::Other {
            return None;
        }
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let (ast, text) = (&source.ast, &source.text);
        let state = self.c.pa8.as_ref().expect("expansion state");
        let effects = state.effective_attrs(ast, text, file, w.outer).ok()?;
        let attrs = effects.iter().map(|effect| effect.attr);
        let later = attrs.skip_while(|attr| attr.span != w.attr.span);
        let is_derive = |attr: &Attr| {
            matches!(attr.kind, AttrKind::Normal(item)
                if item.path.is_word(ast.attr_forest(), text, "derive"))
        };
        let derives: Vec<AttrWork> = (later.skip(1).filter(is_derive))
            .map(|attr| AttrWork { attr, ..*w })
            .collect();
        for derive in derives {
            for (absolute, segments) in self.derive_paths(&derive)? {
                let found = self.derive_macro(&derive, absolute, &segments);
                let found =
                    found.filter(|&(_, access)| self.c.krate.accessible(access, w.ctx.module));
                if let Some((mac, _)) = found
                    && self.has_helper(mac, file, name)
                {
                    return Some(mac);
                }
            }
        }
        None
    }

    /// Whether macro `mac` is a derive with the helper attribute that is
    /// spelled at `name` of unit `file`.
    fn has_helper(&mut self, mac: u32, file: u32, name: Span) -> bool {
        let MacroKind::Procedural { kind, krate, entry } = self.state().macros[mac as usize].kind
        else {
            return false;
        };
        let interface = &self.procedural.crates[krate as usize].interface;
        let name = &self.c.krate.files[file as usize].text[name.range()];
        kind == EntryKind::Derive
            && (interface.entries[entry as usize].helpers.iter()).any(|helper| helper == name)
    }

    /// Keeps candidate `w`, a helper of derive `mac` on the same item, as an
    /// attribute that no macro is: the item's copy is a scope of the name.
    pub(super) fn keep_early_helper(&mut self, w: &AttrWork, mac: u32) -> Result<(), ExpandError> {
        let AttrKind::Normal(path) = w.attr.kind else {
            unreachable!("a candidate is a normal attribute");
        };
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let name = source.ast.attr_forest().node(path.path.lo).span;
        let spelled: Box<str> = source.text[name.range()].into();
        let entry_lo = source.ast.node(w.outer).span.lo;
        let item = unwrapped_entry(&source.ast, w.outer);
        let link = self.lint_link_outside(w);
        let site = (file, name.lo);
        self.state()
            .hold_lint(link, Lint::LegacyDeriveHelpers, site, EARLY.into());
        let id = self.record_derive(w, mac, NONE);
        let copy = self.append_derived(w, item, (&[], true));
        let state = self.state();
        let mut names = vec![spelled];
        if let Some(scope) = state.helpers_at(file, entry_lo) {
            names.extend(scope.names.iter().cloned());
        }
        state.push_helpers(file, copy, names);
        let pending = w.pending();
        self.c.krate.files[file as usize]
            .configured
            .keep_slot(w.outer.index());
        self.install(&pending, id, pending.pos.grammar())
    }

    /// The lint chain link that rustc reads the level of an attribute's
    /// lint from: the crate's, or that of the macro call that made it.
    fn lint_link_outside(&mut self, w: &AttrWork) -> u32 {
        let (k, state) = self.parts();
        if let Some(id) = w.parent.checked_sub(1) {
            return state.invocations[id as usize].lint;
        }
        let ast = &k.files[0].ast;
        let outermost = state.lint_links(w.ctx.lint).last().copied();
        let root = outermost.filter(|link| {
            let owned = unwrapped_entry(ast, link.node);
            link.file == 0 && matches!(ast.node(owned).kind, Kind::Crate(_))
        });
        root.map_or(NONE, |link| state.link_of(0, link.node))
    }
}
