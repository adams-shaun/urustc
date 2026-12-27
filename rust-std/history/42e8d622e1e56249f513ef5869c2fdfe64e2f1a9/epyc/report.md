# Building Rust’s standard library

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.64× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.964× | 1.644× | -16.2% |
| Standard library, CPU s | 35.7 | 44.0 | +23.1% |
| core, CPU s | 6.8 | 9.5 | +40.1% |
| alloc, CPU s | 1.1 | 1.4 | +23.7% |
| getopts, CPU s | 0.3 | 0.3 | -12.2% |
| panic_unwind, CPU s | 0.0 | 0.0 | -13.1% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | -13.2% |

13 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 9.51 | 13.59 | 0.70 | 5.65 | 13.48 | 0.42 | 563 | 1,161 | 0.49 | 1,240 | 186 | 6.66 |
| std | 3.95 | 6.36 | 0.62 | 1.58 | 6.34 | 0.25 | 176 | 446 | 0.39 | 704 | 327 | 2.15 |
| test | 2.14 | 4.40 | 0.49 | 0.87 | 4.38 | 0.20 | 98 | 277 | 0.35 | 537 | 327 | 1.64 |
| proc_macro | 1.47 | 3.52 | 0.42 | 0.72 | 3.51 | 0.21 | 91 | 282 | 0.32 | 366 | 205 | 1.79 |
| alloc | 1.42 | 2.55 | 0.56 | 0.71 | 2.53 | 0.28 | 131 | 346 | 0.38 | 123 | 38 | 3.27 |
| libc | 0.48 | 0.65 | 0.74 | 0.30 | 0.64 | 0.48 | 89 | 258 | 0.34 | 154 | 1 | 125.70 |
| rustc_demangle | 0.36 | 0.63 | 0.57 | 0.21 | 0.62 | 0.34 | 54 | 175 | 0.31 | 43 | 33 | 1.31 |
| hashbrown | 0.19 | 0.52 | 0.37 | 0.19 | 0.52 | 0.36 | 56 | 213 | 0.26 | 12 | 1 | 9.51 |
| getopts | 0.28 | 0.52 | 0.55 | 0.17 | 0.52 | 0.33 | 57 | 185 | 0.31 | 57 | 27 | 2.10 |
| std_detect | 0.07 | 0.12 | 0.60 | 0.07 | 0.12 | 0.61 | 51 | 161 | 0.32 | 13 | 4 | 3.42 |
| rustc_literal_escaper | 0.07 | 0.07 | 1.11 | 0.07 | 0.06 | 1.14 | 47 | 153 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.77 | 0.03 | 0.04 | 0.81 | 43 | 145 | 0.30 | 2 | 1 | 2.02 |
| unwind | 0.03 | 0.03 | 0.99 | 0.03 | 0.03 | 1.10 | 43 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.99 | 0.02 | 0.02 | 1.04 | 43 | 127 | 0.34 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.37 | 0.02 | 0.02 | 1.43 | 42 | 114 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.20 | 0.02 | 0.02 | 1.24 | 37 | 115 | 0.32 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.20 | 0.02 | 0.02 | 1.26 | 37 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.24 | 0.02 | 0.02 | 1.29 | 37 | 111 | 0.33 | 0 | 0 | - |
| **All** | 20.11 | 33.08 | 0.61 | 10.72 | 32.87 | 0.33 | 563 | 1,161 | 0.49 | 3,260 | 1,150 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.02 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.21 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 1.77 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
