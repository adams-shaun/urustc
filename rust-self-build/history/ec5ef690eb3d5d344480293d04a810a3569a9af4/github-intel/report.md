# Building urustc with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.70× |
| Elapsed time at `-O0`, rustc with 16 units | 3.54× |
| Compiling at `-O3` | 2.25× |
| Elapsed time at `-O3`, rustc with 16 units | 2.84× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.702× | 2.698× | -0.1% |
| Elapsed time at `-O0`, rustc with 16 units | 3.466× | 3.538× | +2.1% |
| Compiling at `-O3` | 2.290× | 2.249× | -1.8% |
| Elapsed time at `-O3`, rustc with 16 units | 2.882× | 2.842× | -1.4% |
| Generated code at `-O3` | 1.020× | 1.014× | -0.5% |
| Standard library, CPU s | 45.8 | 43.5 | -5.2% |
| Build at `-O0`, CPU s | 91.6 | 86.0 | -6.1% |
| Build at `-O3`, CPU s | 330.8 | 325.3 | -1.7% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 232.0 | 86.0 | 2.70× | 127.3 | 26.4 | 4.82× |
| `-O3` | 731.7 | 325.3 | 2.25× | 370.2 | 91.7 | 4.04× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 279.0 | 93.5 | 26.4 | 3.54× |
| `-O3` | 968.3 | 260.6 | 91.7 | 2.84× |

urustc also builds its standard library once per installation: 43.5 CPU s, 13.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 326.259 | 328.691 | 0.99× |
| 2 | 337.649 | 325.584 | 1.04× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.982. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 21.71 | 59.47 | 0.37 | 1,316 | 3,500 |
| urc_frontend_cpp 0.18.3 lib | 12.38 | 105.88 | 0.12 | 835 | 6,668 |
| urc_codegen_native 0.18.3 lib | 6.29 | 16.36 | 0.38 | 376 | 1,096 |
| urc_lowir_opt 0.18.3 lib | 5.31 | 14.77 | 0.36 | 384 | 1,102 |
| urc_driver 0.18.3 lib | 2.35 | 5.90 | 0.40 | 235 | 680 |
| cppgm 0.18.3 bin | 1.55 | 1.69 | 0.92 | 736 | 1,017 |
| urc 0.18.3 bin | 1.53 | 1.70 | 0.90 | 738 | 1,008 |
| urustc 0.18.3 bin | 1.43 | 1.57 | 0.91 | 806 | 700 |
| urc_codegen_wasm 0.18.3 lib | 1.42 | 3.91 | 0.36 | 127 | 419 |
| lowir2native 0.18.3 bin | 1.40 | 1.27 | 1.11 | 661 | 553 |
| lowiropt 0.18.3 bin | 1.31 | 1.21 | 1.08 | 629 | 504 |
| pptoken 0.18.3 bin | 1.30 | 1.13 | 1.15 | 616 | 492 |
| all 28 shared units | 68.52 | 229.18 | 0.30 | 1,316 | 6,668 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.3 bin | 1.30 | 1.13 | 1.15 | 616 | 492 |
| posttoken 0.18.3 bin | 1.29 | 1.13 | 1.14 | 617 | 495 |
| ppexpr 0.18.3 bin | 1.28 | 1.12 | 1.14 | 619 | 493 |
| preproc 0.18.3 bin | 1.28 | 1.14 | 1.13 | 629 | 504 |
| lowir 0.18.3 bin | 1.29 | 1.14 | 1.13 | 614 | 485 |
| lowir2native 0.18.3 bin | 1.40 | 1.27 | 1.11 | 661 | 553 |
| abimangle 0.18.3 bin | 1.27 | 1.17 | 1.08 | 621 | 499 |
| lowiropt 0.18.3 bin | 1.31 | 1.21 | 1.08 | 629 | 504 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 130.63 | 360.35 | 0.36 | 1,371 | 4,115 |
| urc_frontend_cpp 0.18.3 lib | 47.82 | 126.79 | 0.38 | 916 | 2,591 |
| urc_lowir_opt 0.18.3 lib | 33.57 | 93.00 | 0.36 | 397 | 1,256 |
| urc_codegen_native 0.18.3 lib | 32.94 | 78.41 | 0.42 | 407 | 1,199 |
| urc_driver 0.18.3 lib | 20.17 | 27.74 | 0.73 | 281 | 770 |
| urc_codegen_wasm 0.18.3 lib | 6.91 | 16.15 | 0.43 | 136 | 446 |
| urc_lowir 0.18.3 lib | 3.05 | 8.77 | 0.35 | 116 | 382 |
| urc_asm 0.18.3 lib | 1.49 | 3.19 | 0.47 | 82 | 284 |
| urc_machine 0.18.3 lib | 1.27 | 2.99 | 0.43 | 80 | 275 |
| urc_memory 0.18.3 lib | 0.91 | 2.76 | 0.33 | 110 | 407 |
| urc_backend 0.18.3 lib | 0.64 | 1.28 | 0.50 | 73 | 250 |
| urc_common 0.18.3 lib | 0.55 | 1.23 | 0.45 | 77 | 269 |
| all 28 shared units | 284.56 | 726.74 | 0.39 | 1,371 | 4,115 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.3 bin | 0.32 | 0.19 | 1.75 | 273 | 247 |
| pptoken 0.18.3 bin | 0.29 | 0.18 | 1.60 | 255 | 247 |
| ppexpr 0.18.3 bin | 0.29 | 0.19 | 1.57 | 255 | 246 |
| abimangle 0.18.3 bin | 0.29 | 0.19 | 1.56 | 257 | 248 |
| lowir 0.18.3 bin | 0.29 | 0.19 | 1.53 | 255 | 246 |
| posttoken 0.18.3 bin | 0.29 | 0.19 | 1.50 | 257 | 247 |
| preproc 0.18.3 bin | 0.29 | 0.19 | 1.49 | 258 | 246 |
| lowiropt 0.18.3 bin | 0.30 | 0.20 | 1.47 | 261 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
