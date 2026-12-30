# Building urustc with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.10× |
| Elapsed time at `-O0`, rustc with 16 units | 4.54× |
| Compiling at `-O3` | 2.40× |
| Elapsed time at `-O3`, rustc with 16 units | 2.88× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.116× | 3.104× | -0.4% |
| Elapsed time at `-O0`, rustc with 16 units | 4.154× | 4.545× | +9.4% |
| Compiling at `-O3` | 2.456× | 2.400× | -2.2% |
| Elapsed time at `-O3`, rustc with 16 units | 3.122× | 2.882× | -7.7% |
| Generated code at `-O3` | 0.989× | 1.006× | +1.6% |
| Standard library, CPU s | 29.3 | 30.7 | +5.0% |
| Build at `-O0`, CPU s | 60.4 | 59.0 | -2.2% |
| Build at `-O3`, CPU s | 209.6 | 233.4 | +11.4% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 183.2 | 59.0 | 3.10× | 104.8 | 18.2 | 5.77× |
| `-O3` | 560.3 | 233.4 | 2.40× | 285.4 | 65.9 | 4.33× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 238.0 | 82.5 | 18.2 | 4.54× |
| `-O3` | 699.4 | 190.0 | 65.9 | 2.88× |

urustc also builds its standard library once per installation: 30.7 CPU s, 9.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 229.579 | 227.000 | 1.01× |
| 2 | 225.036 | 225.063 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.017. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 14.75 | 43.58 | 0.34 | 1,316 | 3,495 |
| urc_frontend_cpp 0.18.3 lib | 9.92 | 83.92 | 0.12 | 835 | 6,659 |
| urc_codegen_native 0.18.3 lib | 4.21 | 12.13 | 0.35 | 376 | 1,098 |
| urc_lowir_opt 0.18.3 lib | 3.56 | 11.04 | 0.32 | 384 | 1,114 |
| urc_driver 0.18.3 lib | 1.40 | 4.97 | 0.28 | 235 | 666 |
| urc 0.18.3 bin | 1.13 | 1.40 | 0.81 | 728 | 1,012 |
| cppgm 0.18.3 bin | 1.13 | 1.43 | 0.79 | 731 | 1,004 |
| urustc 0.18.3 bin | 1.06 | 1.33 | 0.80 | 808 | 698 |
| lowir2native 0.18.3 bin | 0.99 | 1.03 | 0.96 | 659 | 538 |
| urc_codegen_wasm 0.18.3 lib | 0.93 | 2.63 | 0.35 | 127 | 419 |
| lowiropt 0.18.3 bin | 0.92 | 0.83 | 1.10 | 630 | 516 |
| preproc 0.18.3 bin | 0.91 | 0.96 | 0.94 | 629 | 517 |
| all 28 shared units | 48.03 | 175.70 | 0.27 | 1,316 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.18.3 bin | 0.92 | 0.83 | 1.10 | 630 | 516 |
| lowir 0.18.3 bin | 0.89 | 0.89 | 1.00 | 614 | 497 |
| pptoken 0.18.3 bin | 0.89 | 0.89 | 0.99 | 617 | 492 |
| lowir2native 0.18.3 bin | 0.99 | 1.03 | 0.96 | 659 | 538 |
| ppexpr 0.18.3 bin | 0.87 | 0.91 | 0.96 | 619 | 497 |
| abimangle 0.18.3 bin | 0.86 | 0.89 | 0.96 | 621 | 508 |
| cargo_urc 0.18.3 bin | 0.88 | 0.93 | 0.95 | 629 | 501 |
| preproc 0.18.3 bin | 0.91 | 0.96 | 0.94 | 629 | 517 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 89.72 | 267.60 | 0.34 | 1,371 | 4,114 |
| urc_frontend_cpp 0.18.3 lib | 36.41 | 95.70 | 0.38 | 916 | 2,584 |
| urc_lowir_opt 0.18.3 lib | 22.82 | 65.04 | 0.35 | 398 | 1,256 |
| urc_codegen_native 0.18.3 lib | 22.58 | 55.26 | 0.41 | 407 | 1,199 |
| urc_driver 0.18.3 lib | 13.91 | 22.68 | 0.61 | 281 | 770 |
| urc_codegen_wasm 0.18.3 lib | 4.70 | 11.16 | 0.42 | 136 | 446 |
| urc_lowir 0.18.3 lib | 2.36 | 5.91 | 0.40 | 116 | 381 |
| urc_asm 0.18.3 lib | 1.05 | 2.28 | 0.46 | 82 | 284 |
| urc_machine 0.18.3 lib | 0.85 | 2.06 | 0.41 | 80 | 275 |
| urc_memory 0.18.3 lib | 0.69 | 2.02 | 0.34 | 110 | 407 |
| urc_backend 0.18.3 lib | 0.46 | 0.99 | 0.47 | 73 | 248 |
| urc_common 0.18.3 lib | 0.41 | 0.90 | 0.45 | 77 | 268 |
| all 28 shared units | 199.44 | 534.89 | 0.37 | 1,371 | 4,114 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.3 bin | 0.22 | 0.16 | 1.38 | 257 | 246 |
| ppexpr 0.18.3 bin | 0.22 | 0.16 | 1.36 | 255 | 247 |
| preproc 0.18.3 bin | 0.22 | 0.16 | 1.33 | 258 | 247 |
| pptoken 0.18.3 bin | 0.21 | 0.16 | 1.33 | 255 | 246 |
| abimangle 0.18.3 bin | 0.22 | 0.17 | 1.32 | 257 | 249 |
| cargo_urc 0.18.3 bin | 0.23 | 0.17 | 1.32 | 256 | 244 |
| lowir 0.18.3 bin | 0.21 | 0.16 | 1.28 | 255 | 247 |
| cppgm 0.18.3 bin | 0.28 | 0.22 | 1.27 | 290 | 248 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
