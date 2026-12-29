//! Attribute contracts: the forms and owners of `#[must_use]` and
//! `#[inline]`, their duplicates, diagnostic attributes that need a trait
//! owner, and builtin attributes on macro invocations.
//!
//! Every sourced item's lint levels are computed in definition order, so
//! a `forbid` violation is found even where no lint fires. A malformed
//! attribute is an error at the attribute; a duplicate is an
//! `unused_attributes` lint at the later attribute, and the first one
//! takes effect. Owners follow `rustc_attr_parsing`'s allowed targets:
//! `#[inline]` on anything but a function is an error (an associated
//! constant only warns), and `#[must_use]` on anything but a function,
//! type or trait is an `unused_attributes` lint. Statements and other
//! expressions in bodies are checked as their lint scopes are evaluated
//! ([`super::Linter::scope_levels`]), after type checking.
//!
//! `repr` attributes are parsed by [`crate::types::repr`]: a malformed
//! form or alignment is an error at the attribute, a hint its owner does
//! not allow an error at the owner. After every item's attributes and
//! the target feature contracts, rustc's `check_repr` conflicts follow
//! ([`repr_conflicts`]), with the SIMD lane limits
//! ([`super::lanelimits`]) in item order.

use super::{LResult, Levels, Lint, LintError, Linter, linkage, nativelibs, unimplemented};
use crate::attr::{AttrInput, AttrKind, Safety};
use crate::configuration::AttrEffect;
use crate::lexer::{Token, TokenKind};
use crate::literal::{self, Literal};
use crate::names::{DefKind, FxMap, NONE, Ns, ScopeKind, walk};
use crate::syntax::{Ast, ItemKind, Kind, NodeId, Shape};
use crate::tree::{Forest, NodeKind};
use crate::types::repr;

const UNKNOWN_DIAGNOSTIC: &str = "unknown diagnostic attribute";
const UNSTABLE_DIAGNOSTIC: &str = "unknown diagnostic attribute: it needs an unstable feature";
const MISPLACED_DIAGNOSTIC: &str = "this item does not take that diagnostic attribute";
const MUST_USE_UNSAFE: &str = "must_use attribute cannot use an unsafe wrapper";
const MUST_USE_FORM: &str =
    "must_use attribute requires no arguments or one string literal message";
const MUST_USE_MESSAGE: &str = "must_use message requires a string literal";
const MUST_USE_OWNER: &str = "must_use attribute requires a function, nominal type or trait";
const COLD_FORM: &str = "malformed `cold` attribute input";
const COLD_TWICE: &str = "duplicate `cold` attribute";
const COLD_CUSTOM: &str = "an `extern \"custom\"` function cannot be marked `#[cold]`";
const NAKED: &str = "invalid naked function attribute";
const BESIDE: &str = "attribute incompatible with `#[unsafe(naked)]`";
const NAKED_RUST: &str = "`#[unsafe(naked)]` is currently unstable on `extern \"Rust\"` functions";
const NAKED_ASYNC: &str = "a naked function cannot be `async`";
const NAKED_FEATURES: &str =
    "`#[target_feature]` is currently unstable on `#[unsafe(naked)]` functions";
const NAKED_DUPLICATE: &str = "duplicate naked function attribute";
const NO_LINK: &str = "use of deprecated `no_link` attribute";
const NO_LINK_FORM: &str = "malformed `no_link` attribute input";
const NO_LINK_OWNER: &str = "the `no_link` attribute can only be applied to extern crates";
const PATH_UNUSED: &str = "`#[path]` is unused on an inline module";

/// What an attribute is applied to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A function or method.
    Function,
    /// A struct, union or enum.
    Type,
    Trait,
    /// An associated constant, where `#[inline]` only warns.
    AssocConst,
    /// A closure expression: `#[inline]` applies, other attributes check
    /// as on any expression.
    Closure,
    /// A module, constant, static, alias, variant, macro definition,
    /// extern crate, the crate root, a statement or an expression.
    Other,
}

/// Checks the lint levels and attribute contracts of every sourced item.
const COMPTIME_FEATURE: &str = "rustc_comptime requires its rustc_attrs request";
const COMPTIME_CONST: &str = "a function cannot be both comptime and const";
const PROMOTABLE_STAGED: &str = "rustc_promotable requires staged_api and its completed inventory";
const PROMOTABLE_SOURCE: &str = "promotable declaration lacks its recorded source header";
const PROMOTABLE_CONST: &str = "promotable const stability belongs to another declaration";
/// The caller-tracking contracts, checked in this order.
const POLICY_WORD: &str = "caller and intrinsic const policy require word attributes";
const TRACK_OWNER: &str = "caller policy requires a function";
const TRACK_ABI: &str = "track_caller requires the Rust ABI";
const TRACK_SOURCE: &str = "ordinary caller tracking requires a checked source header";

/// Whether definition `def` is a module written with its items.
fn is_inline_module(k: &crate::names::Crate, def: u32) -> bool {
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    let mut node = NodeId::from_index(d.node);
    while let Kind::Attributed { owned, .. } = ast.node(node).kind {
        node = owned;
    }
    matches!(ast.node(node).kind,
        Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Module { items: Some(_), .. }))
}

/// Whether a module directly in inline module `def`, or in one of those, has
/// a file or a `#[path]` of its own.
fn holds_paths(linter: &Linter<'_>, def: u32) -> LResult<bool> {
    let k = linter.k;
    let mut around = vec![k.defs[def as usize].members];
    while let Some(scope) = around.pop() {
        for module in &k.modules {
            if module.def == NONE || k.defs[module.def as usize].scope != scope {
                continue;
            }
            let source = &k.files[k.defs[module.def as usize].file as usize];
            let attrs = linter.item_attrs(module.def)?;
            if matches!(module.body, crate::names::load::Body::FileRoot)
                || walk::named_attrs(&source.ast, &source.text, &attrs, "path")
                    .next()
                    .is_some()
            {
                return Ok(true);
            }
            around.push(module.scope);
        }
    }
    Ok(false)
}

/// Whether function `def` is declared `const`.
fn is_const_fn(linter: &Linter<'_>, def: u32) -> bool {
    let d = linter.k.defs[def as usize];
    let ast = &linter.k.files[d.file as usize].ast;
    matches!(ast.node(NodeId::from_index(d.node)).kind,
        crate::syntax::Kind::Item(id) if matches!(ast.item(id).kind, crate::syntax::ItemKind::Function(sig) if sig.is_const))
}

/// Both passes of the item attribute contracts (the CLI reports the
/// deprecated imports between them).
#[cfg(test)]
pub fn check_items(linter: &mut Linter<'_>) -> LResult<()> {
    check_must_use(linter)?;
    check_contracts(linter)
}

/// Which contracts a pass checks: the reference checks every item's
/// `#[must_use]` first (before the deprecated imports), then the
/// others; a body's own attributes check both at once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    All,
    MustUse,
    Others,
}

/// The `#[must_use]` contracts of the crate root and every item, in
/// definition order; an item without one costs its attribute scan. The
/// documentation contracts check in the same pass: the first violation of
/// either by unit and offset is the error, and no warning of the other
/// pass at or after it is written (`#[doc(cfg(..))] fn a() {} #[must_use]
/// mod m {}` is only the documentation error). The warnings of both print
/// in unit and offset order.
pub fn check_must_use(linter: &mut Linter<'_>) -> LResult<()> {
    let scan = super::docattrs::first_error(linter);
    linter.hold();
    let mut documentation = scan.error;
    for &(file, owner, at) in &scan.masked {
        let levels = linter.node_chain_levels(file, owner)?;
        let lint = LintError::new(file, at, super::docattrs::MASKED_OWNER);
        if let Err(error) = linter.report(&levels, Lint::InvalidDocAttributes, lint) {
            documentation = Some(error);
            break;
        }
    }
    let docs = linter.release();
    linter.hold();
    let checked = items(linter, Phase::MustUse);
    let own = linter.release();
    let (result, doc_first) = match (checked, documentation) {
        (Err(error), Some(doc)) if (doc.file, doc.offset) < (error.file, error.offset) => {
            (Err(doc), true)
        }
        (Err(error), _) => (Err(error), false),
        (Ok(()), Some(error)) => (Err(error), true),
        (Ok(()), None) => (Ok(()), false),
    };
    let until = result
        .as_ref()
        .err()
        .map(|error| (error.file, error.offset));
    // The erring pass wrote its warnings before its error; the other's
    // count up to the error's position.
    let keep = |held: &super::Held, erring: bool| {
        erring || until.is_none_or(|until| (held.file, held.offset) < until)
    };
    let mut merged: Vec<&super::Held> = Vec::with_capacity(docs.len() + own.len());
    let (mut d, mut o) = (
        docs.iter().filter(|h| keep(h, doc_first)).peekable(),
        own.iter()
            .filter(|h| keep(h, !doc_first && until.is_some()))
            .peekable(),
    );
    loop {
        let next = match (d.peek(), o.peek()) {
            (Some(a), Some(b)) if (b.file, b.offset) < (a.file, a.offset) => o.next(),
            (Some(_), _) => d.next(),
            (None, Some(_)) => o.next(),
            (None, None) => break,
        };
        merged.extend(next);
    }
    for held in merged {
        Linter::emit(std::slice::from_ref(held));
    }
    result
}

/// The other attribute contracts of the crate root and every item, the
/// target feature contracts, then the representation conflicts with the
/// SIMD lane limits (the reference reports a target feature error
/// before an earlier item's conflict).
pub fn check_contracts(linter: &mut Linter<'_>) -> LResult<()> {
    items(linter, Phase::Others)?;
    super::targetfeatures::check(linter)?;
    let lanes = super::lanelimits::check(linter)?;
    repr_conflicts(linter, lanes)
}

/// Whether `attrs` hold a `#[must_use]`.
fn has_must_use(linter: &Linter<'_>, file: u32, attrs: &[AttrEffect]) -> bool {
    has_word(linter, file, attrs, "must_use")
}

/// Whether `attrs` hold an attribute whose path is `word`.
fn has_word(linter: &Linter<'_>, file: u32, attrs: &[AttrEffect], word: &str) -> bool {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    attrs.iter().any(|effect| match effect.attr.kind {
        AttrKind::Normal(item) => item.path.is_word(forest, &source.text, word),
        _ => false,
    })
}

fn items(linter: &mut Linter<'_>, phase: Phase) -> LResult<()> {
    let k = linter.k;
    let root = linter.item_attrs(k.root_def)?;
    // The `link_cfg` gate goes with the `#[must_use]` pass, item by item
    // (external blocks among the definitions).
    let gate = phase == Phase::MustUse;
    let mut blocks = k.extern_blocks.iter().peekable();
    if gate {
        nativelibs::check(linter, 0, &root)?;
    }
    // Every other owner's (fields, parameters, generics, statements,
    // expressions, `use` and `impl` items): before the first checked
    // definition of its unit that starts after it, as in the reference's
    // preorder walk, else after the last.
    let ungated = match gate {
        true => linkage::ungated_link_cfgs(linter),
        false => Vec::new(),
    };
    let mut first_ungated: FxMap<u32, u32> = FxMap::default();
    for &(file, at) in &ungated {
        first_ungated.entry(file).or_insert(at);
    }
    if phase != Phase::MustUse || has_must_use(linter, 0, &root) {
        let levels = linter.levels_with(k.root_def, &root)?;
        contracts(linter, 0, &root, (Target::Other, phase), &levels, NONE, 0)?;
    }
    for def in k.own_defs() {
        while gate && let Some(&(file, node, _)) = blocks.next_if(|block| block.2 <= def) {
            let attrs = linter.wrapper_attrs(file, node)?;
            nativelibs::check(linter, file, &attrs)?;
        }
        let d = k.defs[def as usize];
        let target = match d.kind {
            DefKind::Function => Target::Function,
            DefKind::Struct | DefKind::Enum => Target::Type,
            // A unit or tuple variant's value definition shares its node.
            DefKind::Variant if d.ns == Ns::Value => continue,
            DefKind::Trait => Target::Trait,
            DefKind::Const if is_associated(linter, d.scope) => Target::AssocConst,
            DefKind::Module
            | DefKind::Alias
            | DefKind::Const
            | DefKind::Static
            | DefKind::Variant
            | DefKind::Macro
            | DefKind::ExternCrate => Target::Other,
            _ => continue,
        };
        if d.file == NONE || def == k.root_def {
            continue;
        }
        if !first_ungated.is_empty()
            && let Some(&at) = first_ungated.get(&d.file)
            && at
                < k.files[d.file as usize]
                    .ast
                    .node(NodeId::from_index(d.node))
                    .span
                    .lo
        {
            return Err(LintError::new(d.file, at, nativelibs::LINK_CFG_GATE));
        }
        // One configuration of the attributes serves levels and contracts;
        // a module file's inner attributes index that file's forest.
        let (attrs, inner) = linter.item_attr_files(def)?;
        if gate {
            nativelibs::check(linter, d.file, &attrs)?;
            if let Some((file, inner)) = &inner {
                nativelibs::check(linter, *file, inner)?;
            }
        }
        let must_use = |linter: &Linter<'_>| {
            has_must_use(linter, d.file, &attrs)
                || inner
                    .as_ref()
                    .is_some_and(|(file, inner)| has_must_use(linter, *file, inner))
        };
        if phase == Phase::MustUse && !must_use(linter) {
            continue;
        }
        let levels = match &inner {
            None => linter.levels_with(def, &attrs)?,
            Some((_, inner)) => {
                let all: Vec<_> = attrs.iter().chain(inner.iter()).cloned().collect();
                linter.levels_with(def, &all)?
            }
        };
        let at = k.files[d.file as usize]
            .ast
            .node(NodeId::from_index(d.node))
            .span
            .lo;
        contracts(linter, d.file, &attrs, (target, phase), &levels, def, at)?;
        if let Some((file, inner)) = &inner {
            contracts(linter, *file, inner, (target, phase), &levels, def, at)?;
        }
        linkage::settle_section(linter, (d.file, at), def, |linter| {
            has_word(linter, d.file, &attrs, "naked")
                || (inner.as_ref())
                    .is_some_and(|(file, inner)| has_word(linter, *file, inner, "naked"))
        })?;
    }
    for &(file, node, _) in blocks.filter(|_| gate) {
        let attrs = linter.wrapper_attrs(file, node)?;
        nativelibs::check(linter, file, &attrs)?;
    }
    match ungated.first() {
        Some(&(file, at)) => Err(LintError::new(file, at, nativelibs::LINK_CFG_GATE)),
        None => Ok(()),
    }
}

/// rustc's `check_repr` on every struct and enum, after every item's
/// attributes are parsed: `transparent` with another hint, `Rust` with
/// `C`, an integer or `simd`, and `simd` with `C` are errors, at the
/// `repr` attribute whose hints make the conflict (the reference's
/// `d01`–`d03`); two integers or `C` with an integer on an enum of unit
/// variants the `conflicting_repr_hints` lint, at the first `repr`
/// attribute.
fn repr_conflicts(
    linter: &mut Linter<'_>,
    lanes: Option<super::lanelimits::Invalid>,
) -> LResult<()> {
    let k = linter.k;
    let mut hints = Vec::new();
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        let owner = match d.kind {
            DefKind::Struct => repr::Owner::Struct,
            DefKind::Enum => repr::Owner::Enum,
            _ => continue,
        };
        if d.file == NONE {
            continue;
        }
        // An invalid lane limit of an earlier owner comes first; one of
        // this item after its conflicts.
        if let Some((file, at, error)) = &lanes {
            let item = k.files[d.file as usize]
                .ast
                .node(NodeId::from_index(d.node));
            if (*file, *at) < (d.file, item.span.lo) {
                return Err(error.clone());
            }
        }
        let attrs = linter.item_attrs(def)?;
        let source = &k.files[d.file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        hints.clear();
        let (mut first, mut conflict_at) = (None, None);
        for effect in attrs.iter() {
            if let AttrKind::Normal(item) = effect.attr.kind
                && item.path.is_word(forest, src, "repr")
            {
                first.get_or_insert(effect.attr.span.lo);
                // The contracts reported any malformed hint.
                let captured = |node: &_| linter.expanded.state.captured_token(d.file, src, node);
                let _ = repr::parse((forest, src, &captured), &item, owner, &mut hints);
                if conflict_at.is_none()
                    && repr::conflict(&hints, false) == Some(repr::Conflict::Error)
                {
                    conflict_at = Some(effect.attr.span.lo);
                }
            }
        }
        let Some(at) = first else {
            continue;
        };
        if let Some(repeated) = repr::repeated(&hints) {
            let mut sites = Vec::new();
            for effect in attrs.iter() {
                if let AttrKind::Normal(item) = effect.attr.kind
                    && item.path.is_word(forest, src, "repr")
                {
                    repr::sites(forest, &item, &mut sites);
                }
            }
            let levels = linter.levels_with(def, &attrs)?;
            let site = sites.get(repeated).copied().unwrap_or(at);
            let lint = LintError::new(d.file, site, repr::REPEATED);
            linter.report(&levels, Lint::RepeatedReprs, lint)?;
        }
        let c_like = owner == repr::Owner::Enum && is_c_like(linter, d.file, d.node);
        match repr::conflict(&hints, c_like) {
            Some(repr::Conflict::Error) => {
                return Err(LintError::new(
                    d.file,
                    conflict_at.unwrap_or(at),
                    repr::CONFLICT,
                ));
            }
            Some(repr::Conflict::Lint) => {
                let levels = linter.levels_with(def, &attrs)?;
                let lint = LintError::new(d.file, at, repr::CONFLICT);
                linter.report(&levels, Lint::ConflictingReprHints, lint)?;
            }
            None => {}
        }
    }
    match lanes {
        Some((_, _, error)) => Err(error),
        None => Ok(()),
    }
}

/// Whether an enum item's configured variants are all units (rustc's
/// `is_c_like_enum`).
fn is_c_like(linter: &Linter<'_>, file: u32, node: u32) -> bool {
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let ItemKind::Enum { variants } = ast.item(id).kind else {
        return false;
    };
    ast.list(variants).iter().all(|&raw| {
        match walk::active(ast, &source.configured, NodeId::from_index(raw)) {
            Some(v) => match ast.node(v).kind {
                Kind::Variant(vid) => ast.variant(vid).shape == Shape::Unit,
                _ => false,
            },
            None => true,
        }
    })
}

fn is_associated(linter: &Linter<'_>, scope: u32) -> bool {
    scope != NONE
        && matches!(
            linter.k.scopes[scope as usize].kind,
            ScopeKind::Impl | ScopeKind::Trait | ScopeKind::AssocItem
        )
}

/// The contracts of a body scope's own attributes: a statement or other
/// expression owner.
pub fn check_expression(
    linter: &mut Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    levels: &Levels,
    (owner_at, closure): (u32, bool),
) -> LResult<()> {
    let target = if closure {
        Target::Closure
    } else {
        Target::Other
    };
    contracts(
        linter,
        file,
        attrs,
        (target, Phase::All),
        levels,
        NONE,
        owner_at,
    )
}

/// rustc ignores the builtin attributes of a macro invocation (other than
/// `cfg` and `cfg_attr`, already applied), each an `unused_attributes`
/// lint at the attribute (`rustc_expand`'s `check_attributes`).
pub fn check_invocation(
    linter: &Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    levels: &Levels,
) -> LResult<()> {
    // `targets` reported those of a rustc command line's crate.
    if linter.expanded.state.config.session.is_some() {
        return Ok(());
    }
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        let (Some(name), None) = (segments.next(), segments.next()) else {
            continue;
        };
        if matches!(name, "cfg" | "cfg_attr") || !crate::expand::attrs::is_builtin_attr(name) {
            continue;
        }
        let message = format!("{name} attribute on a macro invocation has no effect");
        let unused = LintError::new(file, effect.attr.span.lo, message);
        linter.report(levels, Lint::UnusedAttributes, unused)?;
    }
    Ok(())
}

/// Checks attribute `no_link` at `at` on definition `def`: without `input`,
/// and `seen` once.
fn check_no_link(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    (input, seen): (AttrInput, &mut bool),
    levels: &Levels,
    def: u32,
) -> LResult<()> {
    if !matches!(input, AttrInput::Word) {
        return Err(LintError::new(file, at, NO_LINK_FORM));
    }
    let kind = (def != NONE).then(|| linter.k.defs[def as usize].kind);
    let (lint, message) = match kind {
        Some(DefKind::ExternCrate) => (Lint::NoLinkAttributes, NO_LINK),
        Some(DefKind::Macro) => (Lint::UnusedAttributes, NO_LINK_OWNER),
        _ => return Err(LintError::new(file, at, NO_LINK_OWNER)),
    };
    linter.report(levels, lint, LintError::new(file, at, message))?;
    if std::mem::replace(seen, true) {
        let duplicate = LintError::new(file, at, "duplicate no_link attribute");
        linter.report(levels, Lint::UnusedAttributes, duplicate)?;
    }
    Ok(())
}

/// Checks attribute `track_caller` at `at` on `def`, a function of Rust's
/// convention, which it records.
fn check_track_caller(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    input: AttrInput,
    target: Target,
    def: u32,
) -> LResult<()> {
    let problem = match input {
        AttrInput::Word if target != Target::Function => Some(TRACK_OWNER),
        AttrInput::Word if def != NONE && !is_rust_abi_fn(linter.k, def) => Some(TRACK_ABI),
        AttrInput::Word if !linter.source_core && !linter.k.hosted => Some(TRACK_SOURCE),
        AttrInput::Word => None,
        _ => Some(POLICY_WORD),
    };
    if let Some(message) = problem {
        return Err(LintError::new(file, at, message));
    }
    if def != NONE {
        linter.tracked.insert(def, ());
    }
    Ok(())
}

/// The attributes that a naked function may have, whose code is its
/// block's alone.
const BESIDE_NAKED: [&str; 21] = [
    "allow",
    "bench",
    "cfg",
    "cfg_attr",
    "cold",
    "deny",
    "deprecated",
    "doc",
    "export_name",
    "forbid",
    "ignore",
    "instruction_set",
    "link_section",
    "linkage",
    "must_use",
    "naked",
    "no_mangle",
    "repr",
    "should_panic",
    "test",
    "warn",
];

/// Why function `def` of `file` cannot be naked, if it cannot: it has no
/// block to be, is a coroutine's, or keeps to Rust's convention, which
/// says nothing of where its arguments are.
fn refuses_naked(linter: &Linter<'_>, file: u32, def: u32) -> Option<&'static str> {
    let k = linter.k;
    if is_bodiless(k, def) {
        return Some(NAKED);
    }
    let rustic = declared_abi(k, def)
        .to_ascii_lowercase()
        .starts_with("rust");
    if rustic && !linter.requests(file, "naked_functions_rustic_abi") {
        return Some(NAKED_RUST);
    }
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => match ast.item(id).kind {
            ItemKind::Function(sig) if sig.is_async => Some(NAKED_ASYNC),
            _ => None,
        },
        _ => None,
    }
}

/// Checks the attributes `attrs` of a naked function against each other.
fn check_beside_naked(linter: &Linter<'_>, file: u32, attrs: &[AttrEffect]) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        // A tool's is the tool's.
        let (Some(name), None) = (segments.next(), segments.next()) else {
            continue;
        };
        let message = match name {
            "target_feature" if linter.requests(file, "naked_functions_target_feature") => continue,
            "target_feature" => NAKED_FEATURES,
            "rustc_align" | "rustc_std_internal_symbol" => continue,
            _ if BESIDE_NAKED.contains(&name) => continue,
            _ => BESIDE,
        };
        return Err(LintError::new(file, effect.attr.span.lo, message));
    }
    Ok(())
}

/// Checks one owner's attributes; `def` is a function, type or trait whose `#[must_use]`
/// message is recorded, or [`NONE`]; `owner_at` is the owner's offset.
fn contracts(
    linter: &mut Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    (target, phase): (Target, Phase),
    levels: &Levels,
    def: u32,
    owner_at: u32,
) -> LResult<()> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    let mut must_use = false;
    let mut inline = super::inline::Inline::default();
    // Whether an attribute exports the owner.
    let mut exported = false;
    let mut explicit_linkage = false;
    let mut ordinal = None;
    let mut naked = false;
    let mut no_link = false;
    let mut optimize = super::optimize::Optimize::default();
    let owner = match (def, target) {
        (NONE, _)
        | (
            _,
            Target::Function | Target::Trait | Target::AssocConst | Target::Closure | Target::Other,
        ) => repr::Owner::Other,
        (def, Target::Type) => match k.defs[def as usize].kind {
            DefKind::Enum => repr::Owner::Enum,
            DefKind::Struct => repr::Owner::Struct,
            _ => repr::Owner::Other,
        },
    };
    let mut hints = Vec::new();
    let mut directive = None;
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let at = effect.attr.span.lo;
        if !linter.misplaced.is_empty() && linter.misplaced.contains_key(&(file, at)) {
            continue;
        }
        let error = |message: &'static str| Err(LintError::new(file, at, message));
        let unused = |message: &'static str| LintError::new(file, at, message);
        let mut segments = item.path.segments(forest, src);
        let name = (segments.next(), segments.next(), segments.next());
        let is_must_use = matches!(name, (Some("must_use"), None, _));
        match phase {
            Phase::MustUse if !is_must_use => continue,
            Phase::Others if is_must_use => continue,
            _ => {}
        }
        match name {
            (Some("must_use"), None, _) => {
                if item.safety == Safety::Unsafe {
                    return error(MUST_USE_UNSAFE);
                }
                let message = match item.input {
                    AttrInput::Word => None,
                    AttrInput::Value { first, after } => {
                        let state = &linter.expanded.state;
                        match state.attr_string(&source.ast, src, file, (first, after)) {
                            Some(message) => Some(message),
                            None => return error(MUST_USE_MESSAGE),
                        }
                    }
                    AttrInput::Group(_) => return error(MUST_USE_FORM),
                };
                if !matches!(target, Target::Function | Target::Type | Target::Trait) {
                    linter.report(levels, Lint::UnusedAttributes, unused(MUST_USE_OWNER))?;
                }
                if std::mem::replace(&mut must_use, true) {
                    let duplicate = unused("duplicate must_use attribute");
                    linter.report(levels, Lint::UnusedAttributes, duplicate)?;
                } else if def != NONE
                    && matches!(target, Target::Function | Target::Type | Target::Trait)
                {
                    linter.must_use.insert(def, message);
                }
            }
            (Some("inline"), None, _) => {
                inline.attribute(linter, (file, at), (def, target, owner_at), &item, levels)?;
            }
            (Some("cold"), None, _)
                if target == Target::Closure || target == Target::Function && def != NONE =>
            {
                if !matches!(item.input, AttrInput::Word) {
                    return error(COLD_FORM);
                }
                let owned = target == Target::Function;
                if owned && declared_abi(k, def) == "custom" && !is_bodiless(k, def) {
                    return error(COLD_CUSTOM);
                }
                let hints = match owned {
                    true => linter.linkage.hints.entry(def).or_default(),
                    false => (linter.linkage.closures.entry((file, owner_at))).or_default(),
                };
                if std::mem::replace(hints, *hints | linkage::HINT_COLD) & linkage::HINT_COLD != 0 {
                    linter.report(levels, Lint::UnusedAttributes, unused(COLD_TWICE))?;
                }
            }
            (Some("optimize"), None, _) => {
                let compiled = match target {
                    Target::Function => !is_bodiless(k, def),
                    target => target == Target::Closure,
                };
                optimize.attribute((forest, src), (file, at), &item, compiled)?;
            }
            (Some("no_link"), None, _) => {
                check_no_link(linter, (file, at), (item.input, &mut no_link), levels, def)?;
            }
            // An inline module's file is its parent's, and the path the
            // folder of the modules in it.
            (Some("path"), None, _)
                if def != NONE && is_inline_module(k, def) && !holds_paths(linter, def)? =>
            {
                linter.report(levels, Lint::UnusedAttributes, unused(PATH_UNUSED))?;
            }
            (Some("rustc_nounwind"), None, _)
                if matches!(target, Target::Function) && def != NONE =>
            {
                *linter.linkage.hints.entry(def).or_default() |= linkage::HINT_NO_UNWIND;
            }
            (Some("rustc_allocator" | "rustc_allocator_zeroed"), None, _)
                if matches!(target, Target::Function) && def != NONE =>
            {
                *linter.linkage.hints.entry(def).or_default() |= linkage::HINT_ALLOCATES;
            }
            // `#[unsafe(naked)]` on a function, its only form (the
            // reference's one message).
            (Some("naked"), None, _) => {
                if item.safety != Safety::Unsafe
                    || item.input != AttrInput::Word
                    || target != Target::Function
                    || def == NONE
                {
                    return error(NAKED);
                }
                if std::mem::replace(&mut naked, true) {
                    linter.report(levels, Lint::UnusedAttributes, unused(NAKED_DUPLICATE))?;
                } else {
                    if let Some(message) = refuses_naked(linter, file, def) {
                        return error(message);
                    }
                    check_beside_naked(linter, file, attrs)?;
                    *linter.linkage.hints.entry(def).or_default() |= linkage::HINT_NEVER;
                }
            }
            // A statement or expression is no function; an item's waits
            // for the target feature pass.
            (Some("target_feature"), None, _) if phase == Phase::All => {
                return error(crate::isa::features::OWNER);
            }
            (Some("target_feature"), None, _)
                if k.hosted
                    && matches!(item.input, AttrInput::Group(group)
                        if super::is_paren(forest, group) && forest.children(group).is_empty()) =>
            {
                let error = unused(crate::isa::features::EMPTY);
                linter.report(levels, Lint::UnusedAttributes, error)?;
            }
            // A function body's inner attribute is no function's (the
            // reference's owner, `tf/p/r01`, `k02`).
            (Some("target_feature"), None, _) => {
                let function = target == Target::Function
                    && def != NONE
                    && (linter.expanded.state.config.session.is_some()
                        || effect.attr.style != crate::tree::Style::Inner);
                linter.target_attrs.push(super::targetfeatures::Pending {
                    file,
                    def,
                    at,
                    input: item.input,
                    function,
                    unsafe_wrapper: item.safety == Safety::Unsafe,
                });
            }
            (Some("repr"), None, _) => {
                let before = hints.len();
                let captured = |node: &_| linter.expanded.state.captured_token(file, src, node);
                let written = (forest, src, &captured as repr::Captured<'_>);
                repr::parse(written, &item, owner, &mut hints).map_err(|e| match e.site {
                    repr::Site::Attribute => LintError::new(file, at, e.message),
                    repr::Site::Owner => LintError::new(file, owner_at, e.message),
                })?;
                // `simd` is gated at its attribute, whatever its owner and
                // whatever the macro that wrote it allows.
                if hints[before..].contains(&repr::Hint::Simd)
                    && !linter.requests(file, "repr_simd")
                {
                    return error(repr::SIMD_FEATURE);
                }
                if repr::is_empty(forest, &item) {
                    let empty = unused("repr attribute with an empty list has no effect");
                    linter.report(levels, Lint::UnusedAttributes, empty)?;
                }
            }
            (Some(name @ ("no_mangle" | "export_name" | "link_name")), None, _) => {
                let kind = match name {
                    "no_mangle" => linkage::Attr::NoMangle,
                    "export_name" => linkage::Attr::ExportName,
                    _ => linkage::Attr::LinkName,
                };
                exported |= !matches!(kind, linkage::Attr::LinkName);
                let item_owner = target == Target::Function
                    || def != NONE && k.defs[def as usize].kind == DefKind::Static;
                linkage::attribute(
                    linter,
                    (file, at),
                    def,
                    item_owner,
                    (kind, item.safety, item.input),
                    src,
                )?;
            }
            (Some("link_section"), None, _) => {
                let item_owner = def != NONE
                    && (target == Target::Function || k.defs[def as usize].kind == DefKind::Static);
                let written = (item.safety, item.input);
                linkage::section(linter, (file, at), (def, item_owner), written, src)?;
            }
            (Some("rustc_align_static"), None, _) => {
                linkage::alignment(linter, (file, at), def, &item)?;
            }
            (Some("used"), None, _) => {
                linkage::used(linter, (file, at), def, item.input, (forest, src))?;
            }
            (Some("linkage"), None, _) => {
                let written = &mut explicit_linkage;
                super::explicitlinkage::attribute(linter, (file, at), def, item.input, written)?;
                exported |= linter.linkage.definitions.contains_key(&def);
            }
            (Some("link_ordinal"), None, _) => {
                nativelibs::ordinal(linter, (file, at), def, item.input, &mut ordinal)?;
            }
            // The panic handler is exported as the weak language item a
            // source core's extern blocks declare.
            (Some("panic_handler"), None, _) if target == Target::Function && def != NONE => {
                linkage::panic_handler(linter, def)?
            }
            (Some("rustc_std_internal_symbol"), None, _)
                if target == Target::Function && def != NONE =>
            {
                linkage::internal_symbol(linter, def)
            }
            // std's personality routine: the `eh_personality` language item
            // keeps its identifier, `rust_eh_personality` (rustc's
            // `mangle_internal_symbol`), which the link step binds the
            // object's unwind tables to. A program that aborts on a panic
            // has them too, around calls that a foreign unwind may leave.
            (Some("lang"), None, _)
                if target == Target::Function
                    && def != NONE
                    && matches!(item.input, AttrInput::Value { first, after }
                        if linter.expanded.state.attr_string(&source.ast, src, file, (first, after)).as_deref()
                            == Some("eh_personality")) =>
            {
                linkage::internal_symbol(linter, def)
            }
            // A compile-time-only function: an internal attribute of a
            // function that is not also `const`.
            (Some("rustc_comptime"), None, _) => {
                if !linter.requests(file, "rustc_attrs") {
                    return error(COMPTIME_FEATURE);
                }
                if target == Target::Function && def != NONE && is_const_fn(linter, def) {
                    return error(COMPTIME_CONST);
                }
                if target == Target::Function && def != NONE {
                    linter.comptime.insert(def, ());
                }
            }
            // A promotable `const fn`: its calls with constant
            // arguments are promoted. Only a staged source core's
            // declarations are (the reference's inventory).
            (Some("rustc_promotable"), None, _) => {
                if !linter.expanded.state.staged {
                    return error(PROMOTABLE_STAGED);
                }
                if !linter.source_core {
                    return error(PROMOTABLE_SOURCE);
                }
                // Its own const stability, as rustc pairs them.
                let const_stability = attrs.iter().any(|e| {
                    matches!(e.attr.kind, AttrKind::Normal(i) if i.path.is_word(forest, src, "rustc_const_stable") || i.path.is_word(forest, src, "rustc_const_unstable"))
                });
                if !const_stability {
                    return error(PROMOTABLE_CONST);
                }
                if linter.requests(file, "rustc_attrs")
                    && target == Target::Function
                    && def != NONE
                    && is_const_fn(linter, def)
                {
                    linter.promotable.insert(def, ());
                }
            }
            // A caller-tracking function: a word attribute of a
            // Rust-ABI function of a source core.
            (Some("track_caller"), None, _) => {
                check_track_caller(linter, (file, at), item.input, target, def)?;
            }
            (Some("rustc_legacy_const_generics"), None, _) => {
                super::legacy::attribute(linter, (file, at), def, item.input, (forest, src))?;
            }
            (
                Some(
                    word @ ("fundamental"
                    | "rustc_allow_lifetime_dependent_specialization"
                    | "rustc_specialization_trait"
                    | "rustc_unsafe_specialization_marker"),
                ),
                None,
                None,
            ) if def != NONE => {
                *linter.coherence.entry(def).or_default() |= match word {
                    "fundamental" => crate::metadata::HEAD_FUNDAMENTAL,
                    "rustc_specialization_trait" => crate::metadata::HEAD_SPECIALIZATION,
                    _ => crate::metadata::HEAD_SPECIALIZATION_MARKER,
                };
            }
            (Some("rustc_skip_during_method_dispatch"), None, _) if def != NONE => {
                if let AttrInput::Group(group) = item.input {
                    let lists = |word: &str| walk::group_lists(forest, src, group, word);
                    *linter.coherence.entry(def).or_default() |= walk::dispatch_skips(lists);
                }
            }
            (Some("rustc_deprecated_safe_2024"), None, _) if def != NONE => {
                *linter.coherence.entry(def).or_default() |= crate::metadata::HEAD_WAS_SAFE;
            }
            (Some("rustc_no_implicit_autorefs"), None, _) if def != NONE => {
                *linter.coherence.entry(def).or_default() |= crate::metadata::NO_AUTOREF;
            }
            (Some("rustc_inherit_overflow_checks"), None, _) => match target {
                Target::Function if def != NONE => {
                    *linter.coherence.entry(def).or_default() |= crate::metadata::HEAD_INHERITS;
                }
                Target::Closure => {
                    linter.inheriting.insert((file, owner_at), ());
                }
                _ => {}
            },
            (Some("rustc_intrinsic_const_stable_indirect"), None, _)
                if !matches!(item.input, AttrInput::Word) =>
            {
                return error(POLICY_WORD);
            }
            (Some("rustc_on_unimplemented"), None, _) => {
                if !linter.requests(file, "rustc_attrs") {
                    let path_at = forest.node(item.path.lo).span.lo;
                    return Err(LintError::new(
                        file,
                        path_at,
                        "rustc_on_unimplemented requires rustc_attrs",
                    ));
                }
                if target != Target::Trait {
                    let misplaced = unused("rustc_on_unimplemented requires a trait owner");
                    linter.report(levels, Lint::UnusedAttributes, misplaced)?;
                } else {
                    on_unimplemented(
                        linter,
                        levels,
                        (file, at, def),
                        item.input,
                        true,
                        &mut directive,
                    )?;
                }
            }
            (Some("diagnostic"), Some("on_unimplemented"), None) => {
                if target != Target::Trait {
                    let misplaced = unused("diagnostic::on_unimplemented requires a trait owner");
                    linter.report(levels, Lint::MisplacedDiagnosticAttributes, misplaced)?;
                } else {
                    on_unimplemented(
                        linter,
                        levels,
                        (file, at, def),
                        item.input,
                        false,
                        &mut directive,
                    )?;
                }
            }
            (Some("diagnostic"), Some(word), None) => {
                diagnostic_attribute(linter, levels, (file, at, def), word)?;
            }
            _ => {}
        }
    }
    if exported {
        inline.check_exported(linter, file)?;
    }
    if let Some(at) = ordinal
        && linter.linkage.names.contains_key(&def)
    {
        return Err(LintError::new(file, at, nativelibs::ORDINAL_NAME));
    }
    let hints = &mut linter.linkage;
    match (def, target) {
        (_, Target::Closure) => optimize.settle(&mut hints.closures, (file, owner_at), file),
        (NONE, _) => Ok(()),
        (def, _) => optimize.settle(&mut hints.hints, def, file),
    }
}

/// What to say of `#[diagnostic::WORD]` if the compiler does not know it or
/// the crate does not request the feature that it needs.
pub(super) fn unknown_diagnostic(
    linter: &Linter<'_>,
    file: u32,
    word: &str,
) -> Option<&'static str> {
    let feature = match word {
        "on_unimplemented" | "do_not_recommend" => return None,
        "on_const" => "diagnostic_on_const",
        "on_move" => "diagnostic_on_move",
        "on_type_error" => "diagnostic_on_type_error",
        "on_unknown" => "diagnostic_on_unknown",
        "on_unmatched_args" => "diagnostic_on_unmatched_args",
        "opaque" => "diagnostic_opaque",
        _ => return Some(UNKNOWN_DIAGNOSTIC),
    };
    (!linter.requests(file, feature)).then_some(UNSTABLE_DIAGNOSTIC)
}

/// Whether the compiler knows `#[diagnostic::WORD]` at `at`, the crate
/// requests the feature it needs, and it belongs on `def` (an item other
/// than an implementation). For a rustc command line, where any syntax can
/// have one, [`super::targets`] reports the first two.
fn diagnostic_attribute(
    linter: &Linter<'_>,
    levels: &Levels,
    (file, at, def): (u32, u32, u32),
    word: &str,
) -> LResult<()> {
    let kind = (def != NONE).then(|| linter.k.defs[def as usize].kind);
    let aggregate = matches!(kind, Some(DefKind::Struct | DefKind::Enum));
    let hosted = linter.expanded.state.config.session.is_some();
    if let Some(message) = unknown_diagnostic(linter, file, word) {
        let unknown = LintError::new(file, at, message);
        return match hosted {
            true => Ok(()),
            false => linter.report(levels, Lint::UnknownDiagnosticAttributes, unknown),
        };
    }
    let belongs = match word {
        "on_move" | "on_type_error" => aggregate,
        "on_unknown" => matches!(kind, None | Some(DefKind::Module)),
        "on_unmatched_args" | "opaque" => kind == Some(DefKind::Macro),
        _ => false,
    };
    match belongs {
        true => Ok(()),
        false => {
            let misplaced = LintError::new(file, at, MISPLACED_DIAGNOSTIC);
            linter.report(levels, Lint::MisplacedDiagnosticAttributes, misplaced)
        }
    }
}

/// One `on_unimplemented` attribute of trait `def` at `at`: its form and
/// option warnings, its templates' parameter names, and its merge into
/// an earlier attribute of the trait.
fn on_unimplemented(
    linter: &Linter<'_>,
    levels: &Levels,
    (file, at, def): (u32, u32, u32),
    input: AttrInput,
    rustc: bool,
    first: &mut Option<unimplemented::Directive>,
) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let mut problems = Vec::new();
    let parsed = unimplemented::parse(forest, &source.text, input, rustc, &mut problems);
    if let Some(parsed) = &parsed {
        let params = trait_params(linter.k, def);
        if parsed.names_unknown(&params) {
            problems.push(unimplemented::Problem::UnknownParameter);
        }
        if parsed.formats() {
            problems.push(unimplemented::Problem::Format);
        }
    }
    match (first.as_mut(), parsed) {
        (Some(first), Some(parsed)) => unimplemented::merge(first, parsed, &mut problems),
        (None, parsed) => *first = parsed,
        (Some(_), None) => {}
    }
    for problem in problems {
        let lint = match problem {
            unimplemented::Problem::UnknownParameter | unimplemented::Problem::Format => {
                Lint::MalformedDiagnosticFormatLiterals
            }
            _ => Lint::MalformedDiagnosticAttributes,
        };
        linter.report(levels, lint, LintError::new(file, at, problem.message()))?;
    }
    Ok(())
}

/// The names of a trait's type and const parameters, in order.
pub fn trait_params(k: &crate::names::Crate, def: u32) -> Vec<&str> {
    generic_names(k, def, false)
}

/// The names of a source item's lifetime parameters, or of its type and
/// const ones, in order.
pub fn generic_names(k: &crate::names::Crate, def: u32, lifetimes: bool) -> Vec<&str> {
    let d = k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &raw in ast.list(ast.item(id).generics) {
        let Some(node) = walk::active(ast, &source.configured, NodeId::from_index(raw)) else {
            continue;
        };
        if let Kind::Generic(g) = ast.node(node).kind
            && (ast.generic(g).kind == crate::syntax::GenericKind::Lifetime) == lifetimes
        {
            let name = &source.text[ast.generic(g).name.range()];
            out.push(name.strip_prefix("r#").unwrap_or(name));
        }
    }
    out
}

/// Whether a function definition has no body (a required trait method
/// or a foreign function).
pub fn is_bodiless(k: &crate::names::Crate, def: u32) -> bool {
    if def == NONE {
        return false;
    }
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.body.is_none())
}

/// Whether function `def` has the Rust ABI: no `extern`, or `extern
/// "Rust"`.
fn is_rust_abi_fn(k: &crate::names::Crate, def: u32) -> bool {
    declared_abi(k, def) == "Rust"
}

/// The ABI that the declaration of function `def` names, C's for `extern`
/// alone and Rust's without one.
fn declared_abi(k: &crate::names::Crate, def: u32) -> &str {
    let d = k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let node = k.foreign.get(&def).copied().unwrap_or(d.node);
    let Kind::Item(id) = ast.node(NodeId::from_index(node)).kind else {
        return "Rust";
    };
    let abi = match ast.item(id).kind {
        ItemKind::Function(sig) if sig.is_extern => sig.abi,
        ItemKind::ExternBlock { abi, .. } => abi,
        _ => return "Rust",
    };
    abi_name(ast, &source.text, abi)
}

/// The name of the ABI that follows `extern`, C's if none does.
pub(super) fn abi_name<'a>(ast: &'a Ast, src: &'a str, abi: Option<NodeId>) -> &'a str {
    match abi.map(|abi| ast.node(abi).kind) {
        Some(Kind::Literal(lit)) => match ast.literal_value(src, lit) {
            crate::literal::Literal::Str(name) => name,
            _ => "",
        },
        _ => "C",
    }
}

/// The value of an attribute input that is one string literal.
pub(crate) fn string_value(forest: &Forest, src: &str, first: u32, after: u32) -> Option<String> {
    if after != first + 1 {
        return None;
    }
    let node = forest.node(first);
    let NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) = node.kind else {
        return None;
    };
    let token = Token {
        span: node.span,
        kind,
    };
    let mut scratch = Vec::new();
    match literal::decode(src, token, &mut scratch) {
        Ok(Some(Literal::Str(value))) => Some(value.to_owned()),
        _ => None,
    }
}
