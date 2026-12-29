//! `invalid_runtime_symbol_definitions` (deny by default) and
//! `suspicious_runtime_symbol_definitions` (warn): a function of a symbol
//! that the libraries call, defined or declared with another signature
//! than C's.
//!
//! A definition takes the place of the C library's in the whole program,
//! so one that takes or returns something else breaks code that never
//! mentions it. Another convention, number of parameters or missing result
//! cannot work. Another type of the same shape (`*mut u8` for `*mut
//! c_void`) may. rustc finds the expected signatures at the libraries' own
//! declarations (`#[rustc_canonical_symbol]`); [`SYMBOLS`] lists them.

use super::{LResult, Lint, LintError, Linter};
use crate::configuration::Platform;
use crate::metadata::LANG_ROLE;
use crate::names::{DefKind, NONE, ScopeKind};
use crate::syntax::NodeId;
use crate::types::Typed;
use crate::types::ty::{self, Conv, TyId, TyKind};

/// A C type of the signatures.
#[derive(Clone, Copy, PartialEq, Eq)]
enum C {
    /// `void *` and `const void *`.
    Mut,
    Const,
    /// `const char *`.
    Text,
    Int,
    Size,
    SignedSize,
    Void,
    /// The result of a function that does not return.
    Never,
}

struct Symbol {
    name: &'static str,
    /// Whether std declares it, not core: a program without std may
    /// define one of its own.
    std: bool,
    params: &'static [C],
    variadic: bool,
    result: C,
}

const fn core(name: &'static str, params: &'static [C], result: C) -> Symbol {
    Symbol {
        name,
        std: false,
        params,
        variadic: false,
        result,
    }
}

const fn std(name: &'static str, params: &'static [C], result: C) -> Symbol {
    Symbol {
        std: true,
        ..core(name, params, result)
    }
}

const SYMBOLS: [Symbol; 14] = [
    core("memcpy", &[C::Mut, C::Const, C::Size], C::Mut),
    core("memmove", &[C::Mut, C::Const, C::Size], C::Mut),
    core("memset", &[C::Mut, C::Int, C::Size], C::Mut),
    core("memcmp", &[C::Const, C::Const, C::Size], C::Int),
    core("bcmp", &[C::Const, C::Const, C::Size], C::Int),
    core("strlen", &[C::Text], C::Size),
    std("exit", &[C::Int], C::Never),
    std("malloc", &[C::Size], C::Mut),
    std("realloc", &[C::Mut, C::Size], C::Mut),
    std("free", &[C::Mut], C::Void),
    Symbol {
        variadic: true,
        ..std("open", &[C::Text, C::Int], C::Int)
    },
    std("read", &[C::Int, C::Mut, C::Size], C::SignedSize),
    std("write", &[C::Int, C::Const, C::Size], C::SignedSize),
    std("close", &[C::Int], C::Int),
];

/// Whether the crate has a compiled std among those it links.
pub(super) fn links_std(linter: &Linter<'_>) -> bool {
    let imported = &linter.k.imported;
    (0..)
        .zip(&imported.graph.crates)
        .any(|(c, library)| library.name == "std" && imported.is_linked(c))
}

/// Reports each such function or static of the crate, in definition order.
pub fn check(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let k = linter.k;
    let Some(void) = k.imported.source_role(LANG_ROLE, "c_void") else {
        return Ok(());
    };
    let with_std = links_std(linter);
    // Only a foreign item or an exported definition has a symbol of its own.
    let foreign = k.foreign.keys().copied();
    let mut defs: Vec<u32> = foreign
        .chain(linter.linkage.exported.iter().copied())
        .collect();
    defs.sort_unstable();
    defs.dedup();
    for def in defs {
        let d = &k.defs[def as usize];
        if d.file == NONE || !matches!(d.kind, DefKind::Function | DefKind::Static) {
            continue;
        }
        let foreign = k.foreign.contains_key(&def);
        let bound = match (foreign, d.kind) {
            (true, DefKind::Static) => linter.linkage.imports.contains_key(&def),
            (true, _) => true,
            // (The reference passes over methods.)
            (false, _) => {
                linter.linkage.is_exported(def)
                    && !matches!(
                        k.scopes[d.scope as usize].kind,
                        ScopeKind::Impl | ScopeKind::Trait
                    )
            }
        };
        if !bound {
            continue;
        }
        let name = linter.linkage.symbol(k, def);
        let Some(symbol) = (SYMBOLS.iter()).find(|s| s.name == name && (with_std || !s.std)) else {
            continue;
        };
        let source = &k.files[d.file as usize];
        let node = source.ast.node(NodeId::from_index(d.node));
        let ty = typed.def_ty[def as usize];
        // (Nor does it look at a definition with a lifetime parameter.)
        if ty == NONE || !foreign && !typed.generics_of(def).0.is_empty() {
            continue;
        }
        let expected = Expected {
            typed,
            void,
            platform: linter.expanded.state.config.platform,
            symbol,
        };
        let (lint, kind) = match expected.compare(ty) {
            Agreement::Same => continue,
            Agreement::Shape => (Lint::SuspiciousRuntimeSymbolDefinitions, "suspicious"),
            Agreement::None => (Lint::InvalidRuntimeSymbolDefinitions, "invalid"),
        };
        let message = format!(
            "{kind} definition of the runtime `{name}` symbol used by the standard library"
        );
        let levels = match foreign {
            true => linter.block_levels(def)?,
            false => linter.levels(def)?,
        };
        linter.report(&levels, lint, LintError::new(d.file, node.span.lo, message))?;
    }
    Ok(())
}

/// How far a declaration agrees with a symbol's signature.
enum Agreement {
    Same,
    /// Its convention and number of values do.
    Shape,
    None,
}

struct Expected<'a> {
    typed: &'a Typed,
    /// `core::ffi::c_void`.
    void: u32,
    platform: Platform,
    symbol: &'a Symbol,
}

impl Expected<'_> {
    fn compare(&self, mut found: TyId) -> Agreement {
        let types = &self.typed.types;
        match types.kind(found) {
            TyKind::FnItem { sig, .. } => found = sig,
            // A weak declaration's static is an `Option` of a pointer.
            TyKind::Adt { targs, .. } => {
                if let [inner] = *types.list(targs) {
                    found = inner;
                }
            }
            _ => {}
        }
        let TyKind::Function {
            is_unsafe,
            c_abi,
            params,
            result,
            ..
        } = types.kind(found)
        else {
            return Agreement::None;
        };
        let symbol = self.symbol;
        let convention = match symbol.variadic {
            true => Conv::CVariadic,
            false => Conv::C,
        };
        let params = types.list(params);
        let returns = !matches!(symbol.result, C::Void | C::Never);
        if c_abi != convention
            || params.len() != symbol.params.len()
            || returns && result == ty::UNIT
        {
            return Agreement::None;
        }
        let same = is_unsafe
            && self.is(result, symbol.result)
            && (params.iter().zip(symbol.params)).all(|(&found, &c)| self.is(found, c));
        match same {
            true => Agreement::Same,
            false => Agreement::Shape,
        }
    }

    /// Whether `found` is C type `c`.
    fn is(&self, found: TyId, c: C) -> bool {
        let pointee = |writes: bool| match self.typed.types.kind(found) {
            TyKind::Pointer { mutable, pointee } if mutable == writes => Some(pointee),
            _ => None,
        };
        let void = |pointee| matches!(self.typed.types.kind(pointee), TyKind::Adt { def, .. } if def == self.void);
        match c {
            C::Mut => pointee(true).is_some_and(void),
            C::Const => pointee(false).is_some_and(void),
            C::Text => {
                let char = match self.platform {
                    Platform::AArch64Linux => ty::U8,
                    Platform::X86_64Linux | Platform::Wasm32Wasi => ty::I8,
                };
                pointee(false) == Some(char)
            }
            C::Int => found == ty::I32,
            C::Size => found == ty::USIZE,
            C::SignedSize => found == ty::ISIZE,
            C::Void => found == ty::UNIT,
            C::Never => found == ty::NEVER,
        }
    }
}
