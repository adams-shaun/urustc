# Building Rust’s standard library

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.55× |
| CPU time of parallel builds at `-O3` | 2.70× |
| Elapsed time of parallel builds at `-O3` | 2.30× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.581× | 1.551× | -1.9% |
| Standard library, CPU s | 30.8 | 27.7 | -10.2% |
| alloc, CPU s | 1.1 | 1.0 | -10.9% |
| libc, CPU s | 0.4 | 0.4 | -10.9% |
| hashbrown, CPU s | 0.1 | 0.1 | -11.1% |
| std_detect, CPU s | 0.1 | 0.0 | -11.1% |
| panic_abort, CPU s | 0.0 | 0.0 | -17.2% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | -20.5% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | -14.4% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | -12.0% |
| cfg_if, CPU s | 0.0 | 0.0 | -13.8% |

9 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 15.1 | 1.00× | 5.9 | 1.00× |
| rustc, 16 units | 36.3 | 2.40× | 17.4 | 2.94× |
| **rustc, 16 units and the parallel frontend** | **40.9** | **2.70×** | **13.7** | **2.30×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.23 | 8.31 | 0.75 | 3.03 | 8.20 | 0.37 | 533 | 1,152 | 0.46 | 1,272 | 183 | 6.95 |
| std | 2.61 | 4.09 | 0.64 | 0.94 | 4.07 | 0.23 | 189 | 413 | 0.46 | 702 | 345 | 2.03 |
| test | 1.47 | 2.79 | 0.53 | 0.57 | 2.78 | 0.20 | 126 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 0.94 | 2.14 | 0.44 | 0.44 | 2.13 | 0.20 | 121 | 274 | 0.44 | 370 | 197 | 1.88 |
| alloc | 1.02 | 1.79 | 0.57 | 0.46 | 1.77 | 0.26 | 139 | 352 | 0.39 | 132 | 42 | 3.16 |
| rustc_demangle | 0.24 | 0.39 | 0.61 | 0.14 | 0.39 | 0.36 | 63 | 164 | 0.38 | 43 | 33 | 1.30 |
| libc | 0.35 | 0.38 | 0.92 | 0.21 | 0.38 | 0.55 | 100 | 246 | 0.41 | 152 | 1 | 104.25 |
| getopts | 0.19 | 0.32 | 0.59 | 0.12 | 0.32 | 0.36 | 65 | 171 | 0.38 | 54 | 27 | 1.98 |
| hashbrown | 0.12 | 0.29 | 0.40 | 0.11 | 0.29 | 0.40 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| std_detect | 0.04 | 0.07 | 0.60 | 0.04 | 0.07 | 0.61 | 58 | 155 | 0.37 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.05 | 0.04 | 1.16 | 0.05 | 0.04 | 1.19 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.82 | 0.02 | 0.03 | 0.86 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.02 | 0.02 | 1.29 | 0.02 | 0.02 | 1.34 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.83 | 0.01 | 0.02 | 0.87 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.01 | 0.01 | 0.96 | 0.01 | 0.01 | 1.01 | 42 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.91 | 0.01 | 0.01 | 0.95 | 37 | 113 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.98 | 0.01 | 0.01 | 1.01 | 37 | 109 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.01 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 13.38 | 20.74 | 0.64 | 6.21 | 20.56 | 0.30 | 533 | 1,152 | 0.46 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.04 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.80 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.89 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
