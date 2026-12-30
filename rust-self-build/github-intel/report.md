# Building urustc with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.83× |
| Compiling at `-O3` | 2.33× |
| CPU time of parallel builds at `-O0` | 3.83× |
| Elapsed time of parallel builds at `-O0` | 3.44× |
| CPU time of parallel builds at `-O3` | 2.94× |
| Elapsed time of parallel builds at `-O3` | 2.82× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.747× | 2.830× | +3.0% |
| Compiling at `-O3` | 2.339× | 2.330× | -0.4% |
| Generated code at `-O3` | 1.001× | 0.985× | -1.6% |
| Standard library, CPU s | 30.5 | 31.8 | +4.1% |
| Build at `-O0`, CPU s | 64.5 | 65.7 | +1.8% |
| Build at `-O3`, CPU s | 251.6 | 257.5 | +2.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 65.7 | 1.00× | 20.2 | 1.00× |
| rustc, 16 units | 216.8 | 3.30× | 74.9 | 3.71× |
| **rustc, 16 units and the parallel frontend** | **251.2** | **3.83×** | **69.5** | **3.44×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 257.5 | 1.00× | 72.3 | 1.00× |
| **rustc, 16 units** | **757.9** | **2.94×** | **203.9** | **2.82×** |
| rustc, 16 units and the parallel frontend | 737.0 | 2.86× | 218.5 | 3.02× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 185.8 | 65.7 | 2.83× | 102.6 | 20.2 | 5.09× |
| `-O3` | 600.0 | 257.5 | 2.33× | 306.8 | 72.3 | 4.25× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 31.8 CPU s, 9.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 257.963 | 254.208 | 1.01× |
| 2 | 251.538 | 262.882 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.001. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 16.50 | 48.89 | 0.34 | 1,315 | 3,494 |
| urc_frontend_cpp 0.18.5 lib | 10.86 | 89.60 | 0.12 | 836 | 6,659 |
| urc_codegen_native 0.18.5 lib | 4.11 | 13.88 | 0.30 | 377 | 1,098 |
| urc_lowir_opt 0.18.5 lib | 3.94 | 12.00 | 0.33 | 384 | 1,099 |
| urc_driver 0.18.5 lib | 2.19 | 6.03 | 0.36 | 234 | 679 |
| urc 0.18.5 bin | 1.33 | 1.50 | 0.89 | 739 | 1,010 |
| cppgm 0.18.5 bin | 1.30 | 1.48 | 0.88 | 735 | 1,005 |
| urustc 0.18.5 bin | 1.20 | 1.41 | 0.86 | 803 | 702 |
| lowir2native 0.18.5 bin | 1.20 | 1.11 | 1.08 | 659 | 550 |
| ppexpr 0.18.5 bin | 1.09 | 1.02 | 1.08 | 619 | 493 |
| lowir 0.18.5 bin | 1.08 | 0.96 | 1.12 | 615 | 489 |
| lowiropt 0.18.5 bin | 1.07 | 1.05 | 1.02 | 630 | 510 |
| all 28 shared units | 54.15 | 192.72 | 0.28 | 1,315 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.18.5 bin | 1.08 | 0.96 | 1.12 | 615 | 489 |
| pptoken 0.18.5 bin | 1.06 | 0.97 | 1.09 | 617 | 491 |
| abimangle 0.18.5 bin | 1.06 | 0.98 | 1.08 | 621 | 508 |
| lowir2native 0.18.5 bin | 1.20 | 1.11 | 1.08 | 659 | 550 |
| ppexpr 0.18.5 bin | 1.09 | 1.02 | 1.08 | 619 | 493 |
| cargo_urc 0.18.5 bin | 1.05 | 1.00 | 1.05 | 629 | 491 |
| lowiropt 0.18.5 bin | 1.07 | 1.05 | 1.02 | 630 | 510 |
| posttoken 0.18.5 bin | 1.06 | 1.07 | 0.99 | 617 | 490 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 106.04 | 299.59 | 0.35 | 1,371 | 4,113 |
| urc_frontend_cpp 0.18.5 lib | 40.69 | 105.27 | 0.39 | 916 | 2,588 |
| urc_lowir_opt 0.18.5 lib | 26.64 | 74.53 | 0.36 | 399 | 1,256 |
| urc_codegen_native 0.18.5 lib | 25.62 | 61.87 | 0.41 | 407 | 1,199 |
| urc_driver 0.18.5 lib | 12.68 | 32.26 | 0.39 | 279 | 760 |
| urc_codegen_wasm 0.18.5 lib | 5.54 | 12.77 | 0.43 | 136 | 445 |
| urc_lowir 0.18.5 lib | 2.28 | 7.27 | 0.31 | 115 | 382 |
| urc_asm 0.18.5 lib | 1.22 | 2.65 | 0.46 | 83 | 286 |
| urc_machine 0.18.5 lib | 1.00 | 2.32 | 0.43 | 80 | 275 |
| urc_memory 0.18.5 lib | 0.72 | 2.26 | 0.32 | 110 | 408 |
| urc_backend 0.18.5 lib | 0.51 | 0.99 | 0.52 | 73 | 248 |
| urustc 0.18.5 bin | 0.43 | 0.36 | 1.19 | 324 | 274 |
| all 28 shared units | 227.10 | 605.92 | 0.37 | 1,371 | 4,113 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.5 bin | 0.24 | 0.14 | 1.69 | 255 | 247 |
| pptoken 0.18.5 bin | 0.23 | 0.14 | 1.68 | 256 | 240 |
| abimangle 0.18.5 bin | 0.24 | 0.14 | 1.67 | 257 | 241 |
| lowir 0.18.5 bin | 0.23 | 0.14 | 1.62 | 256 | 247 |
| posttoken 0.18.5 bin | 0.23 | 0.15 | 1.53 | 257 | 247 |
| preproc 0.18.5 bin | 0.23 | 0.15 | 1.52 | 258 | 246 |
| lowiropt 0.18.5 bin | 0.25 | 0.17 | 1.51 | 261 | 246 |
| cargo_urc 0.18.5 bin | 0.25 | 0.17 | 1.49 | 255 | 238 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
