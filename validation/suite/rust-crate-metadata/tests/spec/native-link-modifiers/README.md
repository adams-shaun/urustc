# Native link modifiers

`cases.tsv` declares nine `#[link(..., modifiers = ...)]` fixtures and their
outcomes in Rust 2021 and 2024. They were declared on 2026-12-03, before the
pinned rustc 1.98.0 checked them as a library (`--emit=metadata,link`, an
explicit Allow lint cap, with `libcandidate.a` on the search path). rustc
agreed with all 18 rows.

The PA38 host graph needs these cases: the original libc names `-bundle`
static libraries under `cfg(target_feature = "crt-static")` in its
`rustc-dep-of-std` configuration. RustGM accepts `+bundle` and `-bundle` on
static libraries. It applies rustc's rules for prefixes, duplicates, unknown
words and the static kind.

The other fixtures of this folder were added with static libraries for C, which
need every modifier. They have the verdicts of rustc 1.101.0. The lesson's
[manifest](../../manifest.json) runs all of them. What the modifiers do
is in the [`staticlib-*` and `link-*` cases](../../../../rust-cargo-builds/tests/direct/staticlib/)
of rust-cargo-builds.
