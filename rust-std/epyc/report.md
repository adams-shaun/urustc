# Building Rust’s standard library

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.49× |
| CPU time of parallel builds at `-O3` | 2.64× |
| Elapsed time of parallel builds at `-O3` | 2.18× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.474× | 1.489× | +1.0% |
| Standard library, CPU s | 35.4 | 34.8 | -1.8% |
| rustc_literal_escaper, CPU s | 0.1 | 0.1 | -12.0% |
| panic_unwind, CPU s | 0.0 | 0.0 | -12.8% |
| unwind, CPU s | 0.0 | 0.0 | +17.5% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | +19.2% |
| cfg_if, CPU s | 0.0 | 0.0 | -15.9% |

13 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 19.0 | 1.00× | 7.5 | 1.00× |
| rustc, 16 units | 43.1 | 2.27× | 21.3 | 2.83× |
| **rustc, 16 units and the parallel frontend** | **50.0** | **2.64×** | **16.4** | **2.18×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.92 | 10.37 | 0.76 | 3.76 | 10.25 | 0.37 | 523 | 1,137 | 0.46 | 1,272 | 183 | 6.95 |
| std | 3.25 | 4.91 | 0.66 | 1.17 | 4.89 | 0.24 | 187 | 414 | 0.45 | 702 | 345 | 2.03 |
| test | 1.86 | 3.22 | 0.58 | 0.74 | 3.20 | 0.23 | 128 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.21 | 2.55 | 0.47 | 0.57 | 2.54 | 0.22 | 118 | 274 | 0.43 | 370 | 197 | 1.88 |
| alloc | 1.32 | 2.19 | 0.60 | 0.56 | 2.17 | 0.26 | 139 | 352 | 0.40 | 132 | 42 | 3.16 |
| libc | 0.49 | 0.52 | 0.95 | 0.27 | 0.51 | 0.54 | 100 | 246 | 0.41 | 152 | 1 | 104.25 |
| rustc_demangle | 0.29 | 0.46 | 0.62 | 0.17 | 0.46 | 0.36 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| getopts | 0.24 | 0.38 | 0.62 | 0.14 | 0.38 | 0.38 | 66 | 171 | 0.38 | 54 | 27 | 1.98 |
| hashbrown | 0.15 | 0.38 | 0.39 | 0.14 | 0.38 | 0.38 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| std_detect | 0.06 | 0.09 | 0.64 | 0.06 | 0.09 | 0.66 | 58 | 152 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.12 | 0.06 | 0.05 | 1.15 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.82 | 0.03 | 0.03 | 0.85 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.53 | 0.03 | 0.02 | 1.61 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.95 | 0.02 | 0.02 | 0.98 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.38 | 0.02 | 0.02 | 1.43 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 1.07 | 0.02 | 0.01 | 1.11 | 37 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.96 | 0.01 | 0.01 | 1.01 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 1.00 | 0.01 | 0.01 | 1.04 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 16.96 | 25.25 | 0.67 | 7.78 | 25.04 | 0.31 | 523 | 1,137 | 0.46 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.99 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.67 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
