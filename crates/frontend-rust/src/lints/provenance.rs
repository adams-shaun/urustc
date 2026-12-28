//! `implicit_provenance_casts` and `ptr_to_integer_transmute_in_consts`
//! (the diagnostics used by core), after rustc_lint's
//! `ImplicitProvenanceCasts` and `CheckTransmutes`:
//!
//! - an `as` cast whose checked operand is a raw pointer and whose result
//!   is an integer is "pointer-to-integer cast uses exposed provenance";
//!   an integer cast to a raw pointer is "integer-to-pointer cast uses
//!   exposed provenance" (a function or reference operand is neither).
//!   Allow by default; the reference honors its levels without the
//!   `strict_provenance_lints` gate;
//! - a call of the `transmute` intrinsic (a source core's declaration,
//!   local or imported: [`declared_intrinsic`]) from a raw pointer to an
//!   integer, in the body of a `const fn` (a const impl's or const
//!   trait's member included) or of an associated constant, but not in a
//!   closure or inline `const` block there, is "pointers cannot be
//!   transmuted to integers during const evaluation". Warn by default.
//!
//! `raw_borrows_via_references`, allowed by default, goes with the casts:
//! `&x as *const T` of a place, where the pointer type is written out.
//!
//! Each reports at its expression, at the levels there, so an `expect`
//! over an actual cast or transmute holds. They run in
//! [`super::staticrefs`]'s body pass, ordered as the reference orders
//! them: per closure unit, after the body's unsafety, its transmutes in
//! source order, then its casts inner first (rustc's expression
//! postorder), then its `static mut` references and unreachable arms.
//! Under `--cap-lints=allow` none is looked for; casts only when an
//! attribute names the lint, since nothing else raises it from `allow`.
//! Finding them is one scan of the typed facts; only the files holding one
//! walk their bodies.

use super::{Linter, expect::names_word};
use crate::lower::declared_intrinsic;
use crate::names::{DefKind, FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId, TyFlavor, UnOp};
use crate::types::{
    CastKind, Fact, Typed,
    ty::{self, TyKind},
};

pub const POINTER_TO_INTEGER: &str = "pointer-to-integer cast uses exposed provenance";
pub const INTEGER_TO_POINTER: &str = "integer-to-pointer cast uses exposed provenance";
pub const REFERENCE: &str = "creating an intermediate reference implies aliasing requirements even when immediately cast to a raw pointers";
pub const TRANSMUTE: &str = "pointers cannot be transmuted to integers during const evaluation";

/// One finding's form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    PointerToInteger,
    IntegerToPointer,
    /// A pointer-to-integer `transmute` call, linted in a const body.
    Transmute,
    /// A reference that a cast makes a raw pointer at once.
    Reference,
}

impl Found {
    pub fn message(self) -> &'static str {
        match self {
            Found::PointerToInteger => POINTER_TO_INTEGER,
            Found::IntegerToPointer => INTEGER_TO_POINTER,
            Found::Transmute => TRANSMUTE,
            Found::Reference => REFERENCE,
        }
    }

    pub fn lint(self) -> super::Lint {
        match self {
            Found::Transmute => super::Lint::PtrToIntegerTransmuteInConsts,
            Found::Reference => super::Lint::RawBorrowsViaReferences,
            _ => super::Lint::ImplicitProvenanceCasts,
        }
    }
}

/// The crate's candidate casts and transmutes by node key, and the files
/// holding one.
#[derive(Default)]
pub struct Candidates {
    at: FxMap<u64, Found>,
    files: Vec<u32>,
}

impl Candidates {
    /// The candidates the lints may report (see the module docs).
    pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Candidates {
        let mut found = Candidates::default();
        if linter.silent() {
            return found;
        }
        let k = linter.k;
        let transmute = k.names.find("transmute");
        let mut casts = false;
        for &(key, fact) in &typed.facts {
            let form = match fact {
                Fact::Cast {
                    kind: CastKind::PointerToInteger,
                    source,
                    ..
                } if matches!(typed.types.kind(source), TyKind::Pointer { .. }) => {
                    Found::PointerToInteger
                }
                Fact::Cast {
                    kind: CastKind::IntegerToPointer,
                    ..
                } => Found::IntegerToPointer,
                Fact::Call { .. }
                    if transmute.is_some() && pointer_transmute(linter, typed, key, transmute) =>
                {
                    Found::Transmute
                }
                _ => continue,
            };
            casts |= form != Found::Transmute;
            found.at.insert(key, form);
        }
        if casts && !names_lint(linter, "implicit_provenance_casts") {
            found.at.retain(|_, form| *form == Found::Transmute);
        }
        if names_lint(linter, "raw_borrows_via_references") {
            for (file, source) in (0..).zip(&k.files) {
                let nodes = (0..source.ast.nodes().len() as u32).map(NodeId::from_index);
                let casts = nodes.filter(|&node| reference_cast(linter, typed, file, node));
                let casts = casts.map(|node| (node_key(file, node.index()), Found::Reference));
                found.at.extend(casts);
            }
        }
        found.files = found.at.keys().map(|&key| (key >> 32) as u32).collect();
        found.files.sort_unstable();
        found.files.dedup();
        found
    }

    /// Whether file `file` holds a candidate.
    pub fn in_file(&self, file: u32) -> bool {
        self.files.binary_search(&file).is_ok()
    }

    /// The candidate at `node` of `file`.
    pub fn at(&self, file: u32, node: NodeId) -> Option<Found> {
        if self.at.is_empty() {
            return None;
        }
        self.at.get(&node_key(file, node.index())).copied()
    }
}

/// Whether the call fact at `key` calls `transmute` (name `name`) from a
/// raw pointer to an integer.
fn pointer_transmute(
    linter: &Linter<'_>,
    typed: &Typed,
    key: u64,
    name: Option<crate::names::intern::NameId>,
) -> bool {
    let k = linter.k;
    let (file, node) = ((key >> 32) as u32, key as u32);
    let ast = &k.files[file as usize].ast;
    let Kind::Call { callee, .. } = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let Some(&callee) = typed
        .node_types
        .get(file as usize)
        .and_then(|types| types.get(callee.index() as usize))
    else {
        return false;
    };
    if callee == NONE {
        return false;
    }
    let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee) else {
        return false;
    };
    if Some(k.defs[def as usize].name) != name || !declared_intrinsic(k, typed, def) {
        return false;
    }
    match typed.types.list(targs) {
        &[src, dst] => {
            matches!(typed.types.kind(src), TyKind::Pointer { .. }) && ty::as_int(dst).is_some()
        }
        _ => false,
    }
}

/// Whether `node` is a cast to a raw pointer, written as one, of a
/// reference to a place.
fn reference_cast(linter: &Linter<'_>, typed: &Typed, file: u32, node: NodeId) -> bool {
    let k = linter.k;
    let ast = &k.files[file as usize].ast;
    let kind = |mut node: NodeId| loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            kind => return (node, kind),
        }
    };
    let Kind::Cast { value, ty } = ast.node(node).kind else {
        return false;
    };
    // What configuration removed has no type.
    let typed_as =
        (typed.node_types.get(file as usize)).and_then(|types| types.get(node.index() as usize));
    if typed_as.is_none_or(|&ty| ty == NONE) {
        return false;
    }
    let Kind::Unary {
        op: UnOp::Borrow | UnOp::BorrowMut,
        operand,
    } = kind(value).1
    else {
        return false;
    };
    let pointer = matches!(
        kind(ty).1,
        Kind::Type {
            flavor: TyFlavor::PointerConst | TyFlavor::PointerMut,
            ..
        }
    );
    pointer
        && match kind(operand) {
            (at, Kind::Name | Kind::Path { .. }) => typed.value_ref(file, at).is_some_and(|def| {
                matches!(
                    k.defs[def as usize].kind,
                    DefKind::Local | DefKind::Parameter | DefKind::Static
                )
            }),
            (_, Kind::Field { .. } | Kind::Index { .. }) => true,
            (_, Kind::Unary { op, .. }) => op == UnOp::Deref,
            _ => false,
        }
}

/// Whether the command line or an attribute of the crate names `lint`:
/// without one it stays at `allow` everywhere.
fn names_lint(linter: &Linter<'_>, lint: &str) -> bool {
    let session = linter.expanded.state.config.session.as_ref();
    let mut specs = session.iter().flat_map(|session| &session.lints.specs);
    specs.any(|(.., name)| name.replace('-', "_") == lint)
        || linter.k.files.iter().any(|source| {
            let (ast, src) = (&source.ast, source.text.as_str());
            let forest = ast.attr_forest();
            (ast.attr_captures().iter()).any(|c| names_word(forest, src, (c.first, c.after), lint))
        })
}
