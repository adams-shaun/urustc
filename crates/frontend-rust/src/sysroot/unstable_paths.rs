//! `unstable_imports`, deny by default: the stable functions that core
//! declares in its unstable module `intrinsics` (`transmute`, `copy`,
//! `copy_nonoverlapping` and `write_bytes`, in core's words
//! `#[rustc_allowed_through_unstable_modules]`), named through that module
//! and not through `core::mem` or `core::ptr`.

use crate::lints::unsafeops::{Bodies, site_levels};
use crate::lints::{LResult, Lint, LintError, Linter};
use crate::names::{Crate, DefKind, NONE, Ns, Origin, Target};
use crate::syntax::{Ast, Kind, NodeId};
use crate::types::foreign::UnsafeLint;

const MODULE: &str = "intrinsics";
const FEATURE: &str = "core_intrinsics";
const STABLE: [&str; 4] = ["transmute", "copy", "copy_nonoverlapping", "write_bytes"];
const MESSAGE: &str =
    "use of deprecated import through accidentally stabilized module `intrinsics`";

/// Reports the crate's imports and then its paths, each in source order.
pub fn check(linter: &mut Linter<'_>, requested: &[String]) -> LResult<()> {
    let k = linter.k;
    // A crate that names no such module has no such path.
    if k.names.find(MODULE).is_none() || requested.iter().any(|name| name == FEATURE) {
        return Ok(());
    }
    let stable = STABLE.map(|name| k.names.find(name));
    let stable =
        |def: u32| k.imported.contains(def) && stable.contains(&Some(k.defs[def as usize].name));
    let state = &linter.expanded.state;
    let mut found = Vec::new();
    let mut bodies = Bodies::default();
    for &at in &k.import_bindings {
        let binding = &k.bindings[at as usize];
        if binding.origin != Origin::Import || binding.import == NONE || !stable(binding.def) {
            continue;
        }
        let import = &k.imports[binding.import as usize];
        let (first, count) = import.segs;
        let segments = &k.import_segs[first as usize..(first + count) as usize];
        let source = &k.files[import.file as usize];
        if through_module(
            k,
            (&source.ast, &source.text),
            (binding.def, import.scope),
            segments,
        ) && !state.allows_library(import.file, import.offset, FEATURE)
        {
            found.push((import.file, import.offset, linter.chain_levels(import.lint)));
        }
    }
    for r in &k.refs {
        let Target::Def(def) = r.target else {
            continue;
        };
        if !stable(def) {
            continue;
        }
        let source = &k.files[r.file as usize];
        let node = source.ast.node(NodeId::from_index(r.node));
        let Kind::Path { segments, .. } = node.kind else {
            continue;
        };
        let path = source.ast.list(segments);
        if through_module(k, (&source.ast, &source.text), (def, r.scope), path)
            && !state.allows_library(r.file, node.span.lo, FEATURE)
        {
            // The attributes between the path and its item count too.
            let owner = linter.scope_owner(r.scope);
            let item = k.defs[owner as usize];
            let site = UnsafeLint {
                file: r.file,
                def: owner,
                root: match item.kind {
                    DefKind::Module => source.ast.root().index(),
                    _ => item.node,
                },
                node: r.node,
                offset: node.span.lo,
            };
            let levels = site_levels(linter, &mut bodies, &site)?;
            found.push((r.file, node.span.lo, levels));
        }
    }
    for (file, offset, levels) in found {
        let error = LintError::new(file, offset, MESSAGE);
        linter.report(&levels, Lint::UnstableImports, error)?;
    }
    Ok(())
}

/// Whether the segments `path`, in `scope`, name core's module `intrinsics`
/// before the last, its function `def`. Only the library's root holds it,
/// under its own name or another (`use std as s;`, `extern crate core as c;`).
fn through_module(
    k: &Crate,
    (ast, text): (&Ast, &str),
    (def, scope): (u32, u32),
    path: &[u32],
) -> bool {
    let name = |raw: u32| {
        let span = ast.node(NodeId::from_index(raw)).span;
        &text[span.lo as usize..span.hi as usize]
    };
    let [library @ .., module, _] = path else {
        return false;
    };
    let [first, ..] = library else {
        return false;
    };
    if name(*module) != MODULE {
        return false;
    }
    let member = |scope: u32, raw: u32| {
        let name = k.names.find(name(raw))?;
        Some(k.binding(scope, Ns::Type, name)?.def)
    };
    let mut within = k.scopes[scope as usize].module;
    let mut at = 0;
    while let Some(&raw) = library.get(at)
        && matches!(name(raw), "crate" | "self" | "super")
    {
        within = match name(raw) {
            "crate" => 0,
            "self" => within,
            _ => k.modules[within as usize].parent,
        };
        at += 1;
    }
    if within == NONE {
        return false;
    }
    let start = match at {
        0 => {
            let first = name(*first);
            let found = k
                .names
                .find(first)
                .and_then(|name| k.chain_lookup(scope, Ns::Type, name));
            match found {
                Some(binding) => binding.def,
                None => return library.len() == 1 && matches!(first, "core" | "std"),
            }
        }
        _ => k.modules[within as usize].def,
    };
    let found = (library[at.max(1)..].iter())
        .chain([module])
        .try_fold(start, |def, &raw| member(k.members_of(def)?, raw));
    // The module the function is declared in, and no other of its name.
    found.is_some_and(|found| k.members_of(found) == Some(k.defs[def as usize].scope))
}
