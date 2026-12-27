# Building Rust’s standard library

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 2.12× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 2.272× | 2.118× | -6.8% |
| Standard library, CPU s | 22.8 | 24.6 | +7.7% |
| core, CPU s | 4.0 | 4.7 | +17.2% |
| std, CPU s | 2.2 | 2.4 | +12.1% |
| alloc, CPU s | 0.6 | 0.8 | +20.2% |
| unwind, CPU s | 0.0 | 0.0 | +10.4% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | -10.5% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | -10.4% |

12 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 4.66 | 9.45 | 0.49 | 3.26 | 9.34 | 0.35 | 454 | 1,194 | 0.38 | 1,248 | 186 | 6.70 |
| std | 2.41 | 4.78 | 0.51 | 1.27 | 4.75 | 0.27 | 146 | 446 | 0.33 | 745 | 327 | 2.28 |
| test | 1.43 | 3.29 | 0.43 | 0.70 | 3.28 | 0.21 | 96 | 277 | 0.35 | 577 | 327 | 1.76 |
| proc_macro | 0.95 | 2.63 | 0.36 | 0.52 | 2.61 | 0.20 | 90 | 285 | 0.32 | 407 | 205 | 1.99 |
| alloc | 0.78 | 1.82 | 0.43 | 0.51 | 1.80 | 0.29 | 95 | 347 | 0.27 | 134 | 38 | 3.56 |
| rustc_demangle | 0.26 | 0.45 | 0.58 | 0.23 | 0.45 | 0.52 | 54 | 175 | 0.31 | 46 | 33 | 1.39 |
| libc | 0.25 | 0.42 | 0.59 | 0.18 | 0.41 | 0.44 | 80 | 258 | 0.31 | 152 | 1 | 123.80 |
| getopts | 0.20 | 0.40 | 0.50 | 0.12 | 0.39 | 0.32 | 57 | 185 | 0.31 | 64 | 27 | 2.36 |
| hashbrown | 0.12 | 0.36 | 0.33 | 0.12 | 0.35 | 0.33 | 55 | 214 | 0.26 | 12 | 1 | 9.85 |
| std_detect | 0.05 | 0.08 | 0.58 | 0.13 | 0.08 | 1.63 | 51 | 161 | 0.32 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.05 | 0.05 | 0.92 | 0.05 | 0.05 | 0.96 | 46 | 153 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.71 | 0.02 | 0.03 | 0.74 | 43 | 145 | 0.30 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.02 | 0.86 | 0.12 | 0.02 | 5.86 | 43 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.78 | 0.02 | 0.02 | 0.83 | 43 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.00 | 0.02 | 0.01 | 1.06 | 42 | 114 | 0.37 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.85 | 0.01 | 0.01 | 0.91 | 36 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.89 | 0.01 | 0.01 | 0.93 | 37 | 112 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 1.04 | 37 | 116 | 0.32 | 0 | 0 | - |
| **All** | 11.26 | 23.85 | 0.47 | 7.31 | 23.65 | 0.31 | 454 | 1,194 | 0.38 | 3,409 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.02 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.79 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 1.23 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
