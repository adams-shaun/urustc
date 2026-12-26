# Building Rust’s standard library

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 2.27× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 2.197× | 2.272× | +3.4% |
| Standard library, CPU s | 25.3 | 22.8 | -9.9% |
| core, CPU s | 4.8 | 4.0 | -17.4% |
| std, CPU s | 2.6 | 2.2 | -15.9% |
| test, CPU s | 1.5 | 1.3 | -13.7% |
| proc_macro, CPU s | 1.0 | 0.9 | -15.0% |
| alloc, CPU s | 0.8 | 0.6 | -17.9% |
| rustc_demangle, CPU s | 0.3 | 0.2 | -12.3% |
| libc, CPU s | 0.3 | 0.2 | -16.0% |
| panic_unwind, CPU s | 0.0 | 0.0 | -12.2% |
| unwind, CPU s | 0.0 | 0.0 | -21.5% |
| panic_abort, CPU s | 0.0 | 0.0 | -17.8% |
| cfg_if, CPU s | 0.0 | 0.0 | -13.0% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | +13.4% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | -10.4% |

5 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 3.98 | 9.12 | 0.44 | 2.94 | 9.01 | 0.33 | 417 | 1,194 | 0.35 | 1,248 | 186 | 6.70 |
| std | 2.15 | 4.47 | 0.48 | 1.22 | 4.44 | 0.27 | 134 | 446 | 0.30 | 745 | 327 | 2.28 |
| test | 1.31 | 3.13 | 0.42 | 0.66 | 3.12 | 0.21 | 92 | 277 | 0.33 | 577 | 327 | 1.76 |
| proc_macro | 0.87 | 2.39 | 0.37 | 0.50 | 2.38 | 0.21 | 89 | 285 | 0.31 | 407 | 205 | 1.99 |
| alloc | 0.65 | 1.74 | 0.37 | 0.49 | 1.72 | 0.29 | 89 | 347 | 0.26 | 134 | 38 | 3.56 |
| rustc_demangle | 0.24 | 0.43 | 0.55 | 0.17 | 0.43 | 0.40 | 54 | 175 | 0.31 | 46 | 33 | 1.39 |
| libc | 0.23 | 0.40 | 0.58 | 0.18 | 0.40 | 0.45 | 76 | 258 | 0.29 | 152 | 1 | 123.80 |
| getopts | 0.19 | 0.36 | 0.53 | 0.12 | 0.36 | 0.34 | 57 | 185 | 0.31 | 64 | 27 | 2.36 |
| hashbrown | 0.13 | 0.33 | 0.40 | 0.13 | 0.32 | 0.41 | 55 | 214 | 0.26 | 12 | 1 | 9.85 |
| std_detect | 0.05 | 0.08 | 0.63 | 0.14 | 0.08 | 1.84 | 51 | 161 | 0.32 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.05 | 0.05 | 0.98 | 0.05 | 0.05 | 1.01 | 46 | 153 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.69 | 0.02 | 0.03 | 0.72 | 43 | 145 | 0.30 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.02 | 0.82 | 0.02 | 0.02 | 0.89 | 43 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.81 | 0.01 | 0.02 | 0.85 | 43 | 127 | 0.34 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.01 | 1.17 | 0.13 | 0.01 | 9.28 | 42 | 114 | 0.37 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.81 | 0.01 | 0.01 | 0.83 | 36 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 1.07 | 0.02 | 0.01 | 1.48 | 37 | 116 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.90 | 0.01 | 0.01 | 0.94 | 36 | 111 | 0.33 | 0 | 0 | - |
| **All** | 9.96 | 22.62 | 0.44 | 6.83 | 22.42 | 0.30 | 417 | 1,194 | 0.35 | 3,409 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.01 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.74 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.18 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
