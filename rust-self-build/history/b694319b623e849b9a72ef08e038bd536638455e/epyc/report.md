# Building urustc with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.65× |
| Compiling at `-O3` | 2.21× |
| CPU time of parallel builds at `-O0` | 3.71× |
| Elapsed time of parallel builds at `-O0` | 3.47× |
| CPU time of parallel builds at `-O3` | 2.87× |
| Elapsed time of parallel builds at `-O3` | 2.90× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.668× | 2.652× | -0.6% |
| Compiling at `-O3` | 2.170× | 2.210× | +1.8% |
| Generated code at `-O3` | 1.023× | 1.003× | -1.9% |
| Standard library, CPU s | 45.8 | 45.0 | -1.7% |
| Build at `-O0`, CPU s | 91.6 | 90.2 | -1.5% |
| Build at `-O3`, CPU s | 332.4 | 331.7 | -0.2% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 90.2 | 1.00× | 27.4 | 1.00× |
| rustc, 16 units | 287.0 | 3.18× | 99.6 | 3.63× |
| **rustc, 16 units and the parallel frontend** | **334.6** | **3.71×** | **95.3** | **3.47×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 331.7 | 1.00× | 90.3 | 1.00× |
| **rustc, 16 units** | **950.5** | **2.87×** | **261.5** | **2.90×** |
| rustc, 16 units and the parallel frontend | 863.4 | 2.60× | 292.9 | 3.24× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 239.1 | 90.2 | 2.65× | 133.8 | 27.4 | 4.88× |
| `-O3` | 732.9 | 331.7 | 2.21× | 366.9 | 90.3 | 4.06× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 45.0 CPU s, 14.4 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 328.746 | 330.540 | 0.99× |
| 2 | 319.930 | 316.076 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.006. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 22.47 | 62.30 | 0.36 | 1,315 | 3,494 |
| urc_frontend_cpp 0.18.5 lib | 14.94 | 112.20 | 0.13 | 836 | 6,659 |
| urc_codegen_native 0.18.5 lib | 5.72 | 14.92 | 0.38 | 377 | 1,099 |
| urc_lowir_opt 0.18.5 lib | 5.48 | 15.47 | 0.35 | 384 | 1,101 |
| urc_driver 0.18.5 lib | 3.21 | 7.18 | 0.45 | 234 | 669 |
| urc_codegen_wasm 0.18.5 lib | 1.51 | 4.12 | 0.37 | 126 | 419 |
| urc 0.18.5 bin | 1.45 | 1.70 | 0.86 | 735 | 1,011 |
| cppgm 0.18.5 bin | 1.43 | 1.67 | 0.86 | 732 | 1,017 |
| urustc 0.18.5 bin | 1.30 | 1.51 | 0.87 | 811 | 696 |
| lowir2native 0.18.5 bin | 1.30 | 1.20 | 1.09 | 662 | 544 |
| lowiropt 0.18.5 bin | 1.23 | 1.15 | 1.07 | 630 | 508 |
| pptoken 0.18.5 bin | 1.20 | 1.08 | 1.10 | 616 | 501 |
| all 28 shared units | 71.46 | 238.94 | 0.30 | 1,315 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.5 bin | 1.20 | 1.08 | 1.10 | 616 | 501 |
| preproc 0.18.5 bin | 1.18 | 1.08 | 1.09 | 630 | 512 |
| posttoken 0.18.5 bin | 1.19 | 1.09 | 1.09 | 626 | 507 |
| lowir2native 0.18.5 bin | 1.30 | 1.20 | 1.09 | 662 | 544 |
| lowiropt 0.18.5 bin | 1.23 | 1.15 | 1.07 | 630 | 508 |
| ppexpr 0.18.5 bin | 1.17 | 1.12 | 1.05 | 619 | 497 |
| cargo_urc 0.18.5 bin | 1.18 | 1.14 | 1.03 | 629 | 492 |
| abimangle 0.18.5 bin | 1.17 | 1.13 | 1.03 | 621 | 499 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 124.02 | 348.92 | 0.36 | 1,371 | 4,116 |
| urc_frontend_cpp 0.18.5 lib | 52.23 | 126.50 | 0.41 | 916 | 2,585 |
| urc_lowir_opt 0.18.5 lib | 33.26 | 94.05 | 0.35 | 399 | 1,256 |
| urc_codegen_native 0.18.5 lib | 32.70 | 78.37 | 0.42 | 407 | 1,199 |
| urc_driver 0.18.5 lib | 21.03 | 39.08 | 0.54 | 279 | 761 |
| urc_codegen_wasm 0.18.5 lib | 7.32 | 16.54 | 0.44 | 135 | 445 |
| urc_lowir 0.18.5 lib | 2.75 | 9.17 | 0.30 | 115 | 382 |
| urc_asm 0.18.5 lib | 1.52 | 3.20 | 0.47 | 83 | 286 |
| urc_machine 0.18.5 lib | 1.32 | 3.02 | 0.44 | 79 | 275 |
| urc_memory 0.18.5 lib | 0.99 | 2.80 | 0.35 | 110 | 409 |
| urc_backend 0.18.5 lib | 0.67 | 1.30 | 0.52 | 73 | 250 |
| urc_common 0.18.5 lib | 0.58 | 1.24 | 0.47 | 77 | 268 |
| all 28 shared units | 283.17 | 728.40 | 0.39 | 1,371 | 4,116 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.5 bin | 0.29 | 0.16 | 1.81 | 255 | 247 |
| posttoken 0.18.5 bin | 0.30 | 0.19 | 1.56 | 257 | 248 |
| preproc 0.18.5 bin | 0.30 | 0.19 | 1.54 | 257 | 240 |
| abimangle 0.18.5 bin | 0.29 | 0.20 | 1.46 | 257 | 243 |
| lowir 0.18.5 bin | 0.28 | 0.20 | 1.45 | 256 | 247 |
| pptoken 0.18.5 bin | 0.29 | 0.20 | 1.41 | 255 | 247 |
| lowir2native 0.18.5 bin | 0.34 | 0.24 | 1.40 | 274 | 247 |
| lowiropt 0.18.5 bin | 0.31 | 0.22 | 1.38 | 262 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
