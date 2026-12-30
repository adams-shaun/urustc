# Building Rust’s standard library

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.47× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.472× | 1.474× | +0.1% |
| Standard library, CPU s | 35.0 | 35.4 | +1.2% |
| std_detect, CPU s | 0.1 | 0.1 | +10.5% |
| panic_unwind, CPU s | 0.0 | 0.0 | +15.3% |
| cfg_if, CPU s | 0.0 | 0.0 | +14.7% |

15 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 8.07 | 10.44 | 0.77 | 3.87 | 10.32 | 0.37 | 532 | 1,140 | 0.47 | 1,272 | 183 | 6.95 |
| std | 3.29 | 4.90 | 0.67 | 1.17 | 4.88 | 0.24 | 185 | 414 | 0.45 | 702 | 345 | 2.03 |
| test | 1.87 | 3.26 | 0.57 | 0.76 | 3.25 | 0.24 | 127 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.22 | 2.58 | 0.47 | 0.56 | 2.57 | 0.22 | 118 | 271 | 0.44 | 370 | 197 | 1.88 |
| alloc | 1.33 | 2.17 | 0.61 | 0.58 | 2.15 | 0.27 | 136 | 352 | 0.39 | 132 | 42 | 3.16 |
| libc | 0.50 | 0.53 | 0.93 | 0.28 | 0.52 | 0.53 | 102 | 246 | 0.41 | 152 | 1 | 104.25 |
| rustc_demangle | 0.29 | 0.46 | 0.63 | 0.17 | 0.46 | 0.37 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| hashbrown | 0.16 | 0.38 | 0.41 | 0.15 | 0.38 | 0.40 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| getopts | 0.24 | 0.38 | 0.63 | 0.14 | 0.38 | 0.38 | 66 | 171 | 0.39 | 54 | 27 | 1.98 |
| std_detect | 0.06 | 0.09 | 0.68 | 0.06 | 0.09 | 0.69 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.27 | 0.06 | 0.05 | 1.30 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.92 | 0.03 | 0.03 | 0.97 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.30 | 0.13 | 0.02 | 6.58 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.01 | 0.02 | 0.02 | 1.05 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| cfg_if | 0.02 | 0.02 | 0.98 | 0.02 | 0.02 | 1.00 | 36 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.18 | 0.02 | 0.02 | 1.25 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.01 | 36 | 113 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.01 | 36 | 109 | 0.33 | 0 | 0 | - |
| **All** | 17.23 | 25.38 | 0.68 | 8.05 | 25.18 | 0.32 | 532 | 1,140 | 0.47 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.00 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.66 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
