//! `bindings_with_variant_name`, denied by default: a binding of an enum's
//! value, by a pattern that is no more than the name of one of its variants
//! without fields. Without the enum's path or an import, `None` in a pattern
//! binds anything. After rustc's `check_for_bindings_named_same_as_variants`:
//! a `mut` or `ref` binding, one with `@` and one that a reference in the
//! input makes `ref` are meant as bindings.

use super::nodes::Nodes;
use super::{LResult, Lint, LintError, Linter};
use crate::names::{Crate, NONE};
use crate::syntax::{Kind, NodeId, Shape};
use crate::types::adt::Variant;
use crate::types::select::{Capture, PatKind};
use crate::types::ty::{TyId, TyKind};
use crate::types::{Fact, Typed};

/// Reports each such binding of the crate that a rustc command line compiles.
pub fn check(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let k = linter.k;
    if !k.hosted || linter.silent() {
        return Ok(());
    }
    let mut found = Vec::new();
    for &(key, fact) in &typed.facts {
        let Fact::Binding(def) = fact else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, NodeId::from_index(key as u32));
        let source = &k.files[file as usize];
        let Kind::Binding {
            mutable: false,
            by_ref: false,
            sub: None,
            name,
        } = source.ast.node(node).kind
        else {
            continue;
        };
        let ty = typed.node_types[file as usize][node.index() as usize];
        if ty != NONE
            && let name = &source.text[name.range()]
            && let Some(owner) = has_variant(k, typed, ty, name)
            && !is_borrowed(typed, def, node)
        {
            let message = format!(
                "pattern binding `{name}` is named the same as one of the variants of the \
                 type `{}`",
                k.name(k.defs[owner as usize].name),
            );
            found.push((file, node, message));
        }
    }
    let mut around = Nodes::default();
    for (file, node, message) in found {
        let levels = around.levels(linter, file, node)?;
        let at = k.files[file as usize].ast.node(node).span.lo;
        let error = LintError::new(file, at, message);
        linter.report(&levels, Lint::BindingsWithVariantName, error)?;
    }
    Ok(())
}

/// The enum that `ty` is, behind any references, if one of its variants
/// without a list of fields is `name`.
fn has_variant(k: &Crate, typed: &Typed, mut ty: TyId, name: &str) -> Option<u32> {
    let (types, adts) = (&typed.types, &typed.adts);
    while let TyKind::Reference { referent, .. } = types.kind(ty) {
        ty = referent;
    }
    let TyKind::Adt { def, .. } = types.kind(ty) else {
        return None;
    };
    let adt = &adts.adts[*adts.of_def.get(&def)? as usize];
    let variants = &adts.variants[adt.first as usize..(adt.first + adt.count) as usize];
    let names = |variant: &Variant| {
        variant.shape == Shape::Unit
            && variant.ctor != NONE
            && k.name(k.defs[variant.ctor as usize].name) == name
    };
    (adt.is_enum && variants.iter().any(names)).then_some(def)
}

/// Whether the pattern at `node` binds `def` as a reference to its input.
fn is_borrowed(typed: &Typed, def: u32, node: NodeId) -> bool {
    typed.patterns.pats.iter().any(|pat| {
        pat.node == node.index()
            && matches!(pat.kind, PatKind::Bind { def: bound, capture, .. }
                if bound == def && capture != Capture::Value)
    })
}
