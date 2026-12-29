//! `unsafe_code`, allow by default: every `unsafe` block, function, trait
//! and impl, `global_asm!`, and the attributes that make a promise which the
//! compiler does not check. Each of those is written `#[unsafe(..)]`:
//! `unsafe_attr_outside_unsafe`, allow by default too, reports one that an
//! edition before 2024 lets stand without it. A constant has no symbol whose
//! name `#[no_mangle]` could keep: `no_mangle_const_items`.

use super::linkage::UNSAFE_WRAPPER;
use super::nodes::{self, Nodes};
use super::targets::{self, Reader};
use super::{LResult, Lint, LintError, Linter, node_key};
use crate::attr::{AttrItem, AttrKind, Safety};
use crate::configuration::AttrEffect;
use crate::names::FxMap;
use crate::names::walk::active;
use crate::syntax::{BlockFlavor, ItemKind, Kind, NodeId, Safety as Qualifier, asm_option};

const OUTSIDE: &str = "unsafe attribute used without unsafe";
const HANDLER_NAME: &str = "`#[no_mangle]` cannot be used on the panic handler";
const TWO_NAMES: &str = "`#[no_mangle]` has no effect beside `#[export_name]`";
const CONST_NAME: &str = "const items should never be `#[no_mangle]`";

/// Whether builtin attribute `name` is unsafe, and if so since edition 2024
/// or always.
pub(super) fn unsafe_attribute(name: &str) -> Option<Since> {
    Some(match name {
        "no_mangle" | "export_name" | "link_section" => Since::Edition2024,
        "naked" | "ffi_const" | "ffi_pure" | "force_target_feature" => Since::Always,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Since {
    Edition2024,
    Always,
}

impl Reader<'_, '_> {
    /// Checks that attribute `item`, a builtin one named `name`, is in
    /// `unsafe(..)` if it has to be. The edition is that of its name.
    pub(super) fn safety(&mut self, at: u32, name: &str, item: &AttrItem) -> LResult<()> {
        let Some(since) = unsafe_attribute(name) else {
            return Ok(());
        };
        if item.safety != Safety::Unsafe {
            let named = self.ast.attr_forest().node(item.path.lo).span.lo;
            let (state, k) = (&self.linter.expanded.state, self.linter.k);
            if since == Since::Always || state.edition_at(k, self.file, named).at_least_2024() {
                let message = match since {
                    Since::Always => OUTSIDE.to_owned(),
                    Since::Edition2024 => format!("{OUTSIDE}: {UNSAFE_WRAPPER}"),
                };
                return self.error(named, message);
            }
            self.lint(Lint::UnsafeAttrOutsideUnsafe, named, OUTSIDE);
        }
        if name == "no_mangle" && self.is(targets::CONST) {
            let span = self.ast.node(targets::owned(self.ast, self.owner)).span;
            let lint = Lint::NoMangleConstItems;
            // (The static of a `thread_local!` is a constant of the macro's.)
            if !self.linter.is_foreign_item(lint, self.file, span) {
                self.lint(lint, span.lo, CONST_NAME);
            }
        }
        let message = format!("usage of the unsafe `{name}` attribute");
        self.lint(Lint::UnsafeCode, at, message);
        Ok(())
    }

    /// Checks `#[no_mangle]` beside the owner's other attributes `attrs`: an
    /// `#[export_name]` counts instead, and the panic handler has the name
    /// that the library calls it by.
    pub(super) fn exported(&mut self, attrs: &[AttrEffect]) -> LResult<()> {
        let forest = self.ast.attr_forest();
        let find = |name: &str| {
            attrs.iter().find(|effect| {
                matches!(effect.attr.kind, AttrKind::Normal(item)
                    if item.path.is_word(forest, self.src, name))
            })
        };
        let Some(at) = find("no_mangle").map(|effect| effect.attr.span.lo) else {
            return Ok(());
        };
        if find("panic_handler").is_some() {
            return self.error(at, HANDLER_NAME);
        }
        if find("export_name").is_some() {
            self.lint(Lint::UnusedAttributes, at, TWO_NAMES);
        }
        Ok(())
    }
}

/// Reports the unsafe code of a crate that asks for it.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if !linter.asks_unsafe_code.get() {
        return Ok(());
    }
    let mut found = Vec::new();
    let k = linter.k;
    // (Another crate's macros, `format!` for one, write most of it.)
    let is_suspect = |linter: &Linter<'_>, file: u32| {
        (0..)
            .zip(k.files[file as usize].ast.nodes())
            .any(|(at, node)| {
                unsafe_node(linter, file, NodeId::from_index(at)).is_some()
                    && !linter.is_foreign(Lint::UnsafeCode, (file, node.span.lo))
            })
    };
    // The items of external blocks, which declare no code.
    let mut foreign = FxMap::default();
    let mut look = |linter: &Linter<'_>, file: u32, node: NodeId| {
        let source = &k.files[file as usize];
        if let Kind::Item(id) = source.ast.node(node).kind
            && let ItemKind::ExternBlock { items, .. } = source.ast.item(id).kind
        {
            let items = source
                .ast
                .list(items)
                .iter()
                .map(|&raw| NodeId::from_index(raw));
            let kept = items.filter_map(|item| active(&source.ast, &source.configured, item));
            foreign.extend(kept.map(|item| (node_key(file, item.index()), ())));
        }
        if let Some(what) = unsafe_node(linter, file, node)
            && !foreign.contains_key(&node_key(file, node.index()))
        {
            found.push((file, node, what));
        }
    };
    for file in nodes::units(linter) {
        if is_suspect(linter, file) {
            nodes::visit_unit(linter, file, |node| look(linter, file, node));
        }
    }
    let mut around = Nodes::default();
    for (file, node, what) in found {
        let at = k.files[file as usize].ast.node(node).span.lo;
        if linter.is_foreign(Lint::UnsafeCode, (file, at)) {
            continue;
        }
        let levels = around.levels(linter, file, node)?;
        linter.report(&levels, Lint::UnsafeCode, LintError::new(file, at, what))?;
    }
    Ok(())
}

/// What is unsafe about node `node` of unit `file`, without those in it.
fn unsafe_node(linter: &Linter<'_>, file: u32, node: NodeId) -> Option<&'static str> {
    let ast = &linter.k.files[file as usize].ast;
    let item = match ast.node(node).kind {
        Kind::Block { flavor, .. } => {
            return (flavor == BlockFlavor::Unsafe).then_some("usage of an `unsafe` block");
        }
        Kind::InlineAsm { options, .. } => {
            return (options & asm_option::GLOBAL != 0)
                .then_some("usage of `core::arch::global_asm`");
        }
        Kind::Item(id) => ast.item(id).kind,
        _ => return None,
    };
    match item {
        ItemKind::Trait { is_unsafe, .. } => {
            is_unsafe.then_some("declaration of an `unsafe` trait")
        }
        ItemKind::Impl { is_unsafe, .. } => {
            is_unsafe.then_some("implementation of an `unsafe` trait")
        }
        ItemKind::ExternBlock { is_unsafe, .. } => {
            is_unsafe.then_some("usage of an `unsafe extern` block")
        }
        ItemKind::Function(sig) => {
            (sig.safety == Qualifier::Unsafe).then_some("declaration of an `unsafe` function")
        }
        _ => None,
    }
}
