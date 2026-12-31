# Building urustc with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.90× |
| Compiling at `-O3` | 2.28× |
| CPU time of parallel builds at `-O0` | 3.87× |
| Elapsed time of parallel builds at `-O0` | 3.65× |
| CPU time of parallel builds at `-O3` | 3.09× |
| Elapsed time of parallel builds at `-O3` | 2.99× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.652× | 2.901× | +9.4% |
| Compiling at `-O3` | 2.210× | 2.283× | +3.3% |
| CPU time of parallel builds at `-O0` | 3.710× | 3.870× | +4.3% |
| Elapsed time of parallel builds at `-O0` | 3.473× | 3.647× | +5.0% |
| CPU time of parallel builds at `-O3` | 2.866× | 3.091× | +7.8% |
| Elapsed time of parallel builds at `-O3` | 2.897× | 2.991× | +3.2% |
| Generated code at `-O3` | 1.003× | 1.014× | +1.0% |
| Standard library, CPU s | 45.0 | 47.4 | +5.3% |
| Build at `-O0`, CPU s | 90.2 | 97.7 | +8.4% |
| Build at `-O3`, CPU s | 331.7 | 339.4 | +2.3% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 97.7 | 1.00× | 30.1 | 1.00× |
| rustc, 16 units | 333.0 | 3.41× | 114.2 | 3.79× |
| **rustc, 16 units and the parallel frontend** | **378.2** | **3.87×** | **109.9** | **3.65×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 339.4 | 1.00× | 93.2 | 1.00× |
| rustc, 16 units | 1048.4 | 3.09× | 285.6 | 3.06× |
| **rustc, 16 units and the parallel frontend** | **1049.0** | **3.09×** | **278.8** | **2.99×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 283.6 | 97.7 | 2.90× | 163.1 | 30.1 | 5.41× |
| `-O3` | 774.8 | 339.4 | 2.28× | 388.3 | 93.2 | 4.17× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 47.4 CPU s, 14.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 348.214 | 336.769 | 1.03× |
| 2 | 333.011 | 335.005 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.969. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 24.41 | 75.17 | 0.32 | 1,315 | 3,493 |
| urc_frontend_cpp 0.18.5 lib | 17.71 | 144.36 | 0.12 | 836 | 6,665 |
| urc_codegen_native 0.18.5 lib | 7.73 | 22.30 | 0.35 | 377 | 1,094 |
| urc_lowir_opt 0.18.5 lib | 6.24 | 18.74 | 0.33 | 384 | 1,104 |
| urc_driver 0.18.5 lib | 2.79 | 10.06 | 0.28 | 234 | 665 |
| urc_codegen_wasm 0.18.5 lib | 1.62 | 4.82 | 0.34 | 127 | 419 |
| urc 0.18.5 bin | 1.59 | 1.86 | 0.85 | 739 | 1,012 |
| cppgm 0.18.5 bin | 1.59 | 1.92 | 0.82 | 735 | 1,015 |
| urustc 0.18.5 bin | 1.51 | 1.77 | 0.85 | 817 | 698 |
| lowir2native 0.18.5 bin | 1.43 | 1.44 | 1.00 | 660 | 541 |
| lowir 0.18.5 bin | 1.36 | 1.26 | 1.08 | 615 | 489 |
| lowiropt 0.18.5 bin | 1.36 | 1.26 | 1.08 | 630 | 513 |
| all 28 shared units | 80.67 | 301.61 | 0.27 | 1,315 | 6,665 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.5 bin | 1.32 | 1.22 | 1.09 | 619 | 497 |
| lowir 0.18.5 bin | 1.36 | 1.26 | 1.08 | 615 | 489 |
| lowiropt 0.18.5 bin | 1.36 | 1.26 | 1.08 | 630 | 513 |
| pptoken 0.18.5 bin | 1.34 | 1.28 | 1.05 | 617 | 499 |
| posttoken 0.18.5 bin | 1.29 | 1.25 | 1.03 | 626 | 498 |
| cargo_urc 0.18.5 bin | 1.32 | 1.28 | 1.03 | 629 | 491 |
| abimangle 0.18.5 bin | 1.27 | 1.25 | 1.01 | 626 | 490 |
| preproc 0.18.5 bin | 1.30 | 1.31 | 1.00 | 630 | 513 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 134.45 | 382.96 | 0.35 | 1,370 | 4,112 |
| urc_frontend_cpp 0.18.5 lib | 50.31 | 140.98 | 0.36 | 917 | 2,589 |
| urc_lowir_opt 0.18.5 lib | 34.16 | 102.72 | 0.33 | 400 | 1,256 |
| urc_codegen_native 0.18.5 lib | 33.77 | 85.70 | 0.39 | 407 | 1,200 |
| urc_driver 0.18.5 lib | 21.82 | 33.44 | 0.65 | 279 | 761 |
| urc_codegen_wasm 0.18.5 lib | 7.40 | 17.93 | 0.41 | 135 | 445 |
| urc_lowir 0.18.5 lib | 3.62 | 9.96 | 0.36 | 115 | 382 |
| urc_asm 0.18.5 lib | 1.55 | 3.46 | 0.45 | 83 | 286 |
| urc_machine 0.18.5 lib | 1.41 | 3.29 | 0.43 | 80 | 275 |
| urc_memory 0.18.5 lib | 1.07 | 3.23 | 0.33 | 110 | 410 |
| urc_backend 0.18.5 lib | 0.67 | 1.48 | 0.45 | 73 | 250 |
| urustc 0.18.5 bin | 0.61 | 0.51 | 1.18 | 324 | 271 |
| all 28 shared units | 296.14 | 791.35 | 0.37 | 1,370 | 4,112 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.18.5 bin | 0.34 | 0.22 | 1.57 | 256 | 248 |
| preproc 0.18.5 bin | 0.34 | 0.22 | 1.50 | 258 | 247 |
| pptoken 0.18.5 bin | 0.32 | 0.21 | 1.50 | 255 | 247 |
| posttoken 0.18.5 bin | 0.33 | 0.22 | 1.48 | 257 | 247 |
| lowiropt 0.18.5 bin | 0.34 | 0.25 | 1.37 | 261 | 247 |
| lowir2native 0.18.5 bin | 0.38 | 0.28 | 1.36 | 274 | 247 |
| cppgm 0.18.5 bin | 0.45 | 0.33 | 1.35 | 290 | 247 |
| ppexpr 0.18.5 bin | 0.32 | 0.24 | 1.34 | 255 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
