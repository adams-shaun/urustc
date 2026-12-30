# Building Rust’s standard library

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.60× |
| CPU time of parallel builds at `-O3` | 2.78× |
| Elapsed time of parallel builds at `-O3` | 2.37× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.577× | 1.601× | +1.5% |
| Standard library, CPU s | 32.8 | 30.8 | -6.2% |
| panic_abort, CPU s | 0.0 | 0.0 | -16.8% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | -12.3% |
| rustc_std_workspace_alloc, CPU s | 0.0 | 0.0 | -14.1% |

15 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 17.3 | 1.00× | 6.6 | 1.00× |
| rustc, 16 units | 40.9 | 2.36× | 19.7 | 2.99× |
| **rustc, 16 units and the parallel frontend** | **48.0** | **2.78×** | **15.6** | **2.37×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.63 | 9.50 | 0.70 | 3.01 | 9.40 | 0.32 | 531 | 1,152 | 0.46 | 1,272 | 183 | 6.95 |
| std | 3.03 | 4.77 | 0.63 | 1.05 | 4.75 | 0.22 | 184 | 413 | 0.45 | 702 | 345 | 2.03 |
| test | 1.81 | 3.27 | 0.55 | 0.69 | 3.26 | 0.21 | 128 | 260 | 0.49 | 517 | 322 | 1.61 |
| proc_macro | 1.17 | 2.66 | 0.44 | 0.53 | 2.65 | 0.20 | 115 | 273 | 0.42 | 370 | 197 | 1.88 |
| alloc | 1.17 | 2.05 | 0.57 | 0.48 | 2.04 | 0.24 | 137 | 350 | 0.39 | 132 | 42 | 3.16 |
| rustc_demangle | 0.27 | 0.47 | 0.59 | 0.16 | 0.46 | 0.33 | 62 | 164 | 0.38 | 43 | 33 | 1.30 |
| libc | 0.42 | 0.42 | 1.00 | 0.23 | 0.42 | 0.56 | 102 | 246 | 0.41 | 152 | 1 | 104.25 |
| getopts | 0.22 | 0.38 | 0.58 | 0.13 | 0.38 | 0.34 | 66 | 171 | 0.39 | 54 | 27 | 1.98 |
| hashbrown | 0.13 | 0.36 | 0.37 | 0.13 | 0.35 | 0.36 | 62 | 201 | 0.31 | 12 | 1 | 9.31 |
| std_detect | 0.05 | 0.08 | 0.57 | 0.05 | 0.08 | 0.58 | 58 | 155 | 0.38 | 13 | 3 | 4.42 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.10 | 0.05 | 0.05 | 1.12 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.02 | 0.79 | 0.02 | 0.02 | 0.81 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.70 | 0.03 | 0.02 | 1.76 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.88 | 0.01 | 0.01 | 0.91 | 48 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.13 | 0.01 | 0.01 | 1.17 | 42 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.88 | 0.01 | 0.01 | 0.91 | 37 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.01 | 0.01 | 0.01 | 1.05 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.86 | 0.01 | 0.01 | 0.90 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 15.06 | 24.11 | 0.62 | 6.61 | 23.94 | 0.28 | 531 | 1,152 | 0.46 | 3,278 | 1,155 | 2.84 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.04 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.96 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.23 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
