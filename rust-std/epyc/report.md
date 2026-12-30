# Building Rust’s standard library

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.58× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.642× | 1.581× | -3.7% |
| Standard library, CPU s | 31.0 | 30.8 | -0.8% |
| test, CPU s | 1.5 | 1.6 | +10.4% |
| libc, CPU s | 0.3 | 0.4 | +23.6% |
| getopts, CPU s | 0.2 | 0.2 | +12.6% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | +16.3% |

14 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.87 | 9.31 | 0.74 | 3.28 | 9.18 | 0.36 | 540 | 1,153 | 0.47 | 1,272 | 183 | 6.95 |
| std | 2.83 | 4.63 | 0.61 | 1.02 | 4.61 | 0.22 | 185 | 414 | 0.45 | 702 | 345 | 2.03 |
| test | 1.63 | 3.06 | 0.53 | 0.62 | 3.05 | 0.20 | 128 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.04 | 2.40 | 0.44 | 0.48 | 2.39 | 0.20 | 117 | 274 | 0.43 | 370 | 197 | 1.88 |
| alloc | 1.15 | 2.03 | 0.56 | 0.51 | 2.01 | 0.25 | 138 | 351 | 0.39 | 132 | 42 | 3.16 |
| libc | 0.40 | 0.48 | 0.83 | 0.23 | 0.47 | 0.48 | 102 | 247 | 0.41 | 152 | 1 | 104.25 |
| rustc_demangle | 0.26 | 0.44 | 0.58 | 0.15 | 0.44 | 0.34 | 63 | 164 | 0.38 | 43 | 33 | 1.30 |
| hashbrown | 0.13 | 0.36 | 0.37 | 0.13 | 0.35 | 0.36 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| getopts | 0.21 | 0.35 | 0.61 | 0.13 | 0.35 | 0.37 | 66 | 171 | 0.39 | 54 | 27 | 1.98 |
| std_detect | 0.05 | 0.08 | 0.61 | 0.05 | 0.08 | 0.63 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.11 | 0.05 | 0.05 | 1.13 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.77 | 0.02 | 0.03 | 0.80 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.02 | 0.02 | 1.20 | 0.02 | 0.02 | 1.26 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.90 | 0.02 | 0.02 | 0.95 | 48 | 126 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.12 | 0.02 | 0.01 | 1.18 | 42 | 112 | 0.37 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.99 | 0.01 | 0.01 | 1.01 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.99 | 0.01 | 0.01 | 1.02 | 35 | 113 | 0.31 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 1.03 | 0.01 | 0.01 | 1.05 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 14.74 | 23.31 | 0.63 | 6.77 | 23.10 | 0.29 | 540 | 1,153 | 0.47 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.88 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.16 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
