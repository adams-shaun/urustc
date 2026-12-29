# Building Rust’s standard library

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.54× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `7acb7850c` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.568× | 1.545× | -1.5% |
| Standard library, CPU s | 32.7 | 32.8 | +0.2% |
| panic_unwind, CPU s | 0.0 | 0.0 | +11.2% |
| unwind, CPU s | 0.0 | 0.0 | +38.7% |

16 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.59 | 9.75 | 0.78 | 4.01 | 9.67 | 0.41 | 573 | 1,154 | 0.50 | 1,285 | 183 | 7.02 |
| std | 3.06 | 4.83 | 0.63 | 1.11 | 4.81 | 0.23 | 181 | 414 | 0.44 | 730 | 345 | 2.12 |
| test | 1.66 | 3.28 | 0.51 | 0.64 | 3.27 | 0.20 | 108 | 260 | 0.42 | 523 | 322 | 1.63 |
| proc_macro | 1.11 | 2.67 | 0.42 | 0.51 | 2.66 | 0.19 | 100 | 273 | 0.37 | 361 | 197 | 1.84 |
| alloc | 1.20 | 2.07 | 0.58 | 0.55 | 2.05 | 0.27 | 154 | 350 | 0.44 | 134 | 42 | 3.21 |
| rustc_demangle | 0.27 | 0.47 | 0.58 | 0.16 | 0.47 | 0.34 | 57 | 162 | 0.35 | 44 | 33 | 1.34 |
| libc | 0.39 | 0.43 | 0.89 | 0.24 | 0.43 | 0.57 | 100 | 246 | 0.40 | 150 | 1 | 103.12 |
| getopts | 0.22 | 0.39 | 0.57 | 0.14 | 0.39 | 0.36 | 59 | 171 | 0.34 | 57 | 27 | 2.10 |
| hashbrown | 0.14 | 0.36 | 0.39 | 0.13 | 0.36 | 0.37 | 56 | 200 | 0.28 | 12 | 1 | 9.42 |
| std_detect | 0.05 | 0.08 | 0.59 | 0.05 | 0.08 | 0.60 | 53 | 154 | 0.34 | 13 | 3 | 4.48 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.04 | 0.05 | 0.05 | 1.07 | 48 | 144 | 0.33 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.85 | 0.02 | 0.03 | 0.88 | 46 | 137 | 0.33 | 2 | 1 | 2.30 |
| unwind | 0.03 | 0.02 | 1.63 | 0.03 | 0.02 | 1.66 | 45 | 129 | 0.35 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.10 | 0.02 | 0.01 | 1.14 | 45 | 125 | 0.36 | 0 | 0 | 0.86 |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.06 | 0.01 | 0.01 | 1.14 | 41 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.85 | 0.01 | 0.01 | 0.88 | 38 | 113 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.04 | 0.01 | 0.01 | 1.07 | 38 | 109 | 0.35 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 0.98 | 38 | 109 | 0.35 | 0 | 0 | - |
| **All** | 15.84 | 24.48 | 0.65 | 7.71 | 24.32 | 0.32 | 573 | 1,154 | 0.50 | 3,323 | 1,155 | 2.88 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.92 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.24 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
