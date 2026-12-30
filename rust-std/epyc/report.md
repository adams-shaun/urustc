# Building Rust’s standard library

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.49× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.472× | 1.493× | +1.4% |
| Standard library, CPU s | 35.0 | 35.2 | +0.7% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | +19.1% |

17 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.90 | 10.47 | 0.75 | 3.78 | 10.36 | 0.37 | 536 | 1,137 | 0.47 | 1,272 | 183 | 6.95 |
| std | 3.28 | 4.88 | 0.67 | 1.18 | 4.86 | 0.24 | 190 | 414 | 0.46 | 702 | 345 | 2.03 |
| test | 1.88 | 3.26 | 0.58 | 0.73 | 3.25 | 0.22 | 127 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.21 | 2.57 | 0.47 | 0.57 | 2.56 | 0.22 | 121 | 272 | 0.44 | 370 | 197 | 1.88 |
| alloc | 1.33 | 2.20 | 0.60 | 0.57 | 2.18 | 0.26 | 141 | 350 | 0.40 | 132 | 42 | 3.16 |
| libc | 0.48 | 0.51 | 0.95 | 0.27 | 0.50 | 0.53 | 102 | 246 | 0.41 | 152 | 1 | 104.25 |
| rustc_demangle | 0.30 | 0.46 | 0.65 | 0.18 | 0.46 | 0.38 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| hashbrown | 0.14 | 0.38 | 0.38 | 0.14 | 0.38 | 0.37 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| getopts | 0.23 | 0.38 | 0.62 | 0.15 | 0.38 | 0.40 | 66 | 171 | 0.39 | 54 | 27 | 1.98 |
| std_detect | 0.06 | 0.09 | 0.61 | 0.09 | 0.09 | 1.02 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.20 | 0.06 | 0.05 | 1.23 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.83 | 0.03 | 0.03 | 0.88 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.39 | 0.03 | 0.02 | 1.44 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.95 | 0.02 | 0.02 | 0.99 | 48 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_core | 0.01 | 0.02 | 0.87 | 0.01 | 0.02 | 0.90 | 36 | 113 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.37 | 0.02 | 0.02 | 1.43 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.01 | 1.04 | 0.02 | 0.01 | 1.08 | 36 | 109 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.94 | 0.01 | 0.01 | 0.98 | 36 | 109 | 0.33 | 0 | 0 | - |
| **All** | 17.01 | 25.40 | 0.67 | 7.86 | 25.20 | 0.31 | 536 | 1,137 | 0.47 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.00 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.69 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
