//! `#[linkage]`: which of several definitions of one name a program has, and
//! whether a foreign static may be missing. LLVM's names for this are the
//! attribute's values. Which items it is on and what it says is checked as
//! the attribute is read ([`attribute`]), and the type of a foreign static
//! once there are types ([`check`]).

use super::linkage::HINT_NEVER;
use super::{LResult, LintError, Linter};
use crate::attr::AttrInput;
use crate::names::{Crate, FxMap, NONE, ScopeKind};
use crate::syntax::{ItemKind, NodeId};
use crate::types::Typed;
use crate::types::ty::{TyId, TyKind};

const FORM: &str = "malformed `linkage` attribute input";
const OWNER: &str = "the `linkage` attribute can only be applied to functions with a body, statics and foreign items";
const DUPLICATE: &str = "multiple `linkage` attributes";
const CONST_FN: &str = "`const fn` are incompatible with the `linkage` attribute";
const MUTABLE: &str = "extern mutable statics are incompatible with the `linkage` attribute";
const TYPE: &str = "invalid type for variable with `#[linkage]` attribute";
const MISSING: &str = "a definition cannot have the linkage `extern_weak`";

/// What the attribute makes of a definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Definition {
    /// `weak`, `linkonce`: another definition may take its place and do
    /// something else.
    Replaceable,
    /// `weak_odr`, `linkonce_odr`: every definition is the same.
    Merged,
    /// `available_externally`: the program has it from elsewhere.
    Elsewhere,
}

/// The linkages of a crate's definitions.
pub type Definitions = FxMap<u32, Definition>;

/// Records the attribute at `at` of `def`. Another one was on the item
/// before if `written`.
pub fn attribute(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    def: u32,
    input: AttrInput,
    written: &mut bool,
) -> LResult<()> {
    let error = |message| Err(LintError::new(file, at, message));
    let k = linter.k;
    let source = &k.files[file as usize];
    let value = match input {
        AttrInput::Value { first, after } => (linter.expanded.state).attr_string(
            &source.ast,
            source.text.as_str(),
            file,
            (first, after),
        ),
        _ => None,
    };
    let definition = match value.as_deref() {
        Some("weak" | "linkonce") => Some(Definition::Replaceable),
        Some("weak_odr" | "linkonce_odr") => Some(Definition::Merged),
        Some("available_externally") => Some(Definition::Elsewhere),
        Some("extern_weak") => None,
        _ => return error(FORM),
    };
    if std::mem::replace(written, true) {
        return error(DUPLICATE);
    }
    let foreign = k.foreign.contains_key(&def);
    let item = (def != NONE).then(|| super::linkage::item_of(k, def));
    match item.flatten().map(|(_, _, item)| item.kind) {
        Some(ItemKind::Static { mutable: true, .. }) if foreign => return error(MUTABLE),
        Some(ItemKind::Static { .. }) if foreign => {
            linter.linkage.imports.insert(def, definition.is_none());
            return Ok(());
        }
        Some(ItemKind::Function(_)) if foreign => return Ok(()),
        // (The reference says nothing about methods.)
        Some(ItemKind::Function(sig)) if sig.is_const && !is_associated(k, def) => {
            return error(CONST_FN);
        }
        Some(ItemKind::Function(sig)) if sig.body.is_some() => {}
        Some(ItemKind::Static { .. }) => {}
        _ => return error(OWNER),
    }
    let Some(definition) = definition else {
        return error(MISSING);
    };
    linter.linkage.definitions.insert(def, definition);
    if definition == Definition::Replaceable {
        *linter.linkage.hints.entry(def).or_default() |= HINT_NEVER;
    }
    Ok(())
}

/// Whether function `def` is a method or an associated function.
fn is_associated(k: &Crate, def: u32) -> bool {
    let scope = k.defs[def as usize].scope;
    matches!(
        k.scopes[scope as usize].kind,
        ScopeKind::Impl | ScopeKind::Trait
    )
}

/// Checks the types of the foreign statics with the attribute. Each is not
/// the object of that name but holds its address: a raw pointer, or an enum
/// that is like an `Option` of a function pointer or reference.
pub fn check(linter: &Linter<'_>, typed: &Typed) -> LResult<()> {
    let mut statics: Vec<u32> = linter.linkage.imports.keys().copied().collect();
    statics.sort_unstable();
    for def in statics {
        let d = &linter.k.defs[def as usize];
        if !holds_address(typed, typed.def_ty[def as usize]) {
            let node = (linter.k.files[d.file as usize].ast).node(NodeId::from_index(d.node));
            return Err(LintError::new(d.file, node.span.lo, TYPE));
        }
    }
    Ok(())
}

fn holds_address(typed: &Typed, ty: TyId) -> bool {
    let types = &typed.types;
    let targs = match types.kind(ty) {
        TyKind::Pointer { .. } => return true,
        TyKind::Adt { targs, .. } => types.list(targs),
        _ => return false,
    };
    let Some(adt) = typed.adts.template_of_ty(types, ty) else {
        return false;
    };
    let adt = &typed.adts.adts[adt as usize];
    if !adt.is_enum || adt.count != 2 || !adt.repr.is_default() {
        return false;
    }
    let [a, b] = [0, 1].map(|variant| typed.adts.variant_fields(adt.first + variant));
    let (([], [field]) | ([field], [])) = (a, b) else {
        return false;
    };
    let field = match types.kind(field.ty) {
        TyKind::Param { index, .. } => match targs.get(index as usize) {
            Some(&arg) => arg,
            None => return false,
        },
        _ => field.ty,
    };
    matches!(
        types.kind(field),
        TyKind::Function { .. } | TyKind::Reference { .. }
    )
}
