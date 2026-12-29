//! Instruction-set facts of the targets: the `#[target_feature]`
//! names, their language gates and implications. (Not `target/`: the self
//! build driver's source copy skips directories of that name.)
//!
//! The attribute contracts ([`crate::lints::targetfeatures`]) report invalid
//! requests before typing; typing keeps each function's enabled set
//! ([`crate::types::Typed::fn_features`]) for its call, coercion and
//! assembly checks, and metadata publishes it for consumers.

pub mod cpus;
pub mod features;
pub mod llvmarm;
pub mod llvmx86;

use std::fmt::Write as _;

use crate::configuration::{Platform, Processor};

/// The target census of crate `k`'s active foreign declarations
/// (functions and statics) that are `platform`'s LLVM intrinsics under
/// `linkage`: one sorted row per name, recognized or unsupported by the
/// name, and a summary. `scripts/check_export_census.py` reads it.
pub fn census(
    k: &crate::names::Crate,
    linkage: &crate::lints::linkage::Linkage,
    platform: Platform,
) -> String {
    use crate::names::DefKind;
    let (target, prefix) = match platform.processor() {
        Processor::X86_64 => ("x86", "llvm.x86."),
        Processor::AArch64 => ("aarch64", "llvm.aarch64."),
        Processor::Wasm32 => ("wasm32", "llvm.wasm."),
    };
    let recognized = |name: &str| match platform.processor() {
        Processor::X86_64 => llvmx86::recognized(name),
        Processor::AArch64 => llvmarm::row(name).is_some(),
        Processor::Wasm32 => crate::lower::llvmwasm::arguments(name).is_some(),
    };
    let mut names: Vec<&str> = k
        .foreign
        .keys()
        .filter(|&&def| {
            matches!(
                k.defs[def as usize].kind,
                DefKind::Function | DefKind::Static
            )
        })
        .map(|&def| linkage.symbol(k, def))
        .filter(|name| name.starts_with(prefix))
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "urustc-target-intrinsics\t1\tactive-{target}-llvm-declarations\tanalysis-only"
    );
    let mut unsupported = 0;
    for name in &names {
        let status = if recognized(name) {
            "recognized"
        } else {
            unsupported += 1;
            "unsupported"
        };
        let _ = writeln!(out, "{status}\t{name}");
    }
    let _ = writeln!(
        out,
        "summary\tchecked\t{}\tunsupported\t{unsupported}",
        names.len()
    );
    out
}
