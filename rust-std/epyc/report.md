# Building Rust’s standard library

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.40× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.435× | 1.399× | -2.5% |
| Standard library, CPU s | 44.9 | 45.6 | +1.4% |
| libc, CPU s | 0.5 | 0.6 | +19.2% |
| panic_unwind, CPU s | 0.0 | 0.0 | -10.8% |
| panic_abort, CPU s | 0.0 | 0.0 | -15.6% |
| cfg_if, CPU s | 0.0 | 0.0 | +12.6% |

14 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 10.14 | 12.70 | 0.80 | 4.69 | 12.60 | 0.37 | 536 | 1,099 | 0.49 | 1,272 | 183 | 6.95 |
| std | 4.27 | 5.90 | 0.72 | 1.64 | 5.87 | 0.28 | 187 | 414 | 0.45 | 702 | 345 | 2.03 |
| test | 2.41 | 3.97 | 0.61 | 0.92 | 3.95 | 0.23 | 128 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.59 | 3.16 | 0.50 | 0.72 | 3.14 | 0.23 | 120 | 271 | 0.44 | 370 | 197 | 1.88 |
| alloc | 1.76 | 2.64 | 0.67 | 0.72 | 2.62 | 0.28 | 138 | 350 | 0.40 | 132 | 42 | 3.16 |
| libc | 0.64 | 0.62 | 1.04 | 0.35 | 0.61 | 0.57 | 100 | 246 | 0.41 | 152 | 1 | 104.25 |
| rustc_demangle | 0.37 | 0.57 | 0.65 | 0.21 | 0.57 | 0.38 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| getopts | 0.31 | 0.47 | 0.66 | 0.18 | 0.46 | 0.39 | 66 | 171 | 0.38 | 54 | 27 | 1.98 |
| hashbrown | 0.19 | 0.46 | 0.42 | 0.19 | 0.46 | 0.41 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| std_detect | 0.07 | 0.11 | 0.67 | 0.07 | 0.11 | 0.69 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.34 | 0.08 | 0.06 | 1.38 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.92 | 0.03 | 0.03 | 0.98 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.44 | 0.03 | 0.02 | 1.52 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.02 | 0.02 | 0.02 | 1.05 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.03 | 0.02 | 1.44 | 0.03 | 0.02 | 1.49 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.11 | 0.02 | 0.02 | 1.15 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.21 | 0.02 | 0.02 | 1.25 | 37 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.33 | 0.02 | 0.02 | 1.38 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 22.01 | 30.78 | 0.71 | 9.95 | 30.58 | 0.33 | 536 | 1,099 | 0.49 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.06 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.29 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 3.38 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
