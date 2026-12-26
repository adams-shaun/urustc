# Building Rust’s standard library

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.79 | 13.63 | 0.50 | 4.83 | 13.52 | 0.36 | 417 | 1,162 | 0.36 | 1,248 | 186 | 6.70 |
| std | 3.69 | 6.46 | 0.57 | 1.98 | 6.43 | 0.31 | 134 | 446 | 0.30 | 745 | 327 | 2.28 |
| test | 2.19 | 4.43 | 0.50 | 1.07 | 4.42 | 0.24 | 90 | 277 | 0.32 | 577 | 327 | 1.76 |
| proc_macro | 1.51 | 3.64 | 0.42 | 0.84 | 3.62 | 0.23 | 87 | 284 | 0.31 | 407 | 205 | 1.99 |
| alloc | 1.14 | 2.56 | 0.45 | 0.84 | 2.54 | 0.33 | 90 | 346 | 0.26 | 134 | 38 | 3.56 |
| libc | 0.44 | 0.65 | 0.68 | 0.33 | 0.64 | 0.51 | 76 | 258 | 0.29 | 152 | 1 | 123.80 |
| rustc_demangle | 0.39 | 0.63 | 0.63 | 0.28 | 0.62 | 0.45 | 54 | 175 | 0.31 | 46 | 33 | 1.39 |
| hashbrown | 0.20 | 0.53 | 0.37 | 0.20 | 0.53 | 0.38 | 55 | 213 | 0.26 | 12 | 1 | 9.85 |
| getopts | 0.32 | 0.52 | 0.62 | 0.21 | 0.52 | 0.40 | 57 | 185 | 0.31 | 64 | 27 | 2.36 |
| std_detect | 0.08 | 0.12 | 0.65 | 0.08 | 0.12 | 0.67 | 51 | 161 | 0.32 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.07 | 0.07 | 1.00 | 0.07 | 0.07 | 1.02 | 46 | 154 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.89 | 0.04 | 0.04 | 0.94 | 43 | 145 | 0.30 | 2 | 1 | 2.33 |
| unwind | 0.03 | 0.03 | 1.04 | 0.03 | 0.03 | 1.09 | 43 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.99 | 0.02 | 0.02 | 1.05 | 42 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.30 | 0.02 | 0.02 | 1.36 | 42 | 114 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.31 | 0.02 | 0.02 | 1.36 | 36 | 115 | 0.32 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.22 | 0.02 | 0.02 | 1.27 | 36 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.41 | 0.02 | 0.02 | 1.47 | 37 | 111 | 0.33 | 0 | 0 | - |
| **All** | 17.01 | 33.40 | 0.51 | 10.89 | 33.18 | 0.33 | 417 | 1,162 | 0.36 | 3,409 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.02 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.25 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 1.77 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
