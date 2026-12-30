# Building Rust’s standard library

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.58× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `d0c3ed3a7` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.545× | 1.577× | +2.1% |
| Standard library, CPU s | 32.8 | 32.8 | +0.0% |
| test, CPU s | 1.7 | 1.9 | +11.6% |
| libc, CPU s | 0.4 | 0.4 | +15.9% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | +16.6% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | +12.2% |

14 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.18 | 9.96 | 0.72 | 3.30 | 9.87 | 0.33 | 529 | 1,153 | 0.46 | 1,272 | 183 | 6.95 |
| std | 3.17 | 4.96 | 0.64 | 1.14 | 4.93 | 0.23 | 187 | 414 | 0.45 | 702 | 345 | 2.03 |
| test | 1.85 | 3.35 | 0.55 | 0.72 | 3.34 | 0.21 | 126 | 260 | 0.48 | 517 | 322 | 1.61 |
| proc_macro | 1.20 | 2.75 | 0.44 | 0.55 | 2.74 | 0.20 | 117 | 272 | 0.43 | 370 | 197 | 1.88 |
| alloc | 1.23 | 2.16 | 0.57 | 0.52 | 2.14 | 0.25 | 138 | 352 | 0.39 | 132 | 42 | 3.16 |
| rustc_demangle | 0.27 | 0.48 | 0.56 | 0.16 | 0.48 | 0.33 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| libc | 0.45 | 0.46 | 0.97 | 0.25 | 0.46 | 0.55 | 100 | 246 | 0.40 | 152 | 1 | 104.25 |
| getopts | 0.23 | 0.39 | 0.59 | 0.14 | 0.39 | 0.36 | 66 | 171 | 0.39 | 54 | 27 | 1.98 |
| hashbrown | 0.14 | 0.37 | 0.37 | 0.13 | 0.37 | 0.36 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| std_detect | 0.05 | 0.08 | 0.59 | 0.05 | 0.08 | 0.60 | 58 | 154 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.05 | 0.05 | 0.05 | 1.07 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.72 | 0.02 | 0.03 | 0.75 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.02 | 0.02 | 1.41 | 0.02 | 0.02 | 1.46 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.99 | 0.02 | 0.02 | 1.03 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.01 | 1.18 | 0.02 | 0.01 | 1.23 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.93 | 0.01 | 0.01 | 0.96 | 37 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.02 | 0.01 | 0.01 | 1.05 | 36 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 0.98 | 36 | 109 | 0.33 | 0 | 0 | - |
| **All** | 15.94 | 25.13 | 0.63 | 7.12 | 24.96 | 0.29 | 529 | 1,153 | 0.46 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.04 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.97 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.29 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
