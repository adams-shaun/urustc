# Building urustc with rustc and with urustc

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.68× |
| Elapsed time at `-O0`, rustc with 16 units | 3.64× |
| Compiling at `-O3` | 2.41× |
| Elapsed time at `-O3`, rustc with 16 units | 3.04× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `85cf16510` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.711× | 2.679× | -1.2% |
| Elapsed time at `-O0`, rustc with 16 units | 3.667× | 3.642× | -0.7% |
| Compiling at `-O3` | 2.423× | 2.414× | -0.4% |
| Elapsed time at `-O3`, rustc with 16 units | 3.196× | 3.040× | -4.9% |
| Generated code at `-O3` | 0.942× | 0.985× | +4.5% |
| Standard library, CPU s | 45.3 | 44.1 | -2.5% |
| Build at `-O0`, CPU s | 85.4 | 85.0 | -0.6% |
| Build at `-O3`, CPU s | 283.0 | 280.0 | -1.1% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 227.7 | 85.0 | 2.68× | 130.0 | 25.7 | 5.06× |
| `-O3` | 676.0 | 280.0 | 2.41× | 334.3 | 79.9 | 4.18× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 281.3 | 93.6 | 25.7 | 3.64× |
| `-O3` | 895.1 | 243.0 | 79.9 | 3.04× |

urustc also builds its standard library once per installation: 44.1 CPU s, 14.0 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 280.183 | 286.643 | 0.98× |
| 2 | 283.736 | 286.041 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.986. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.1 lib | 21.35 | 58.40 | 0.37 | 1,242 | 3,315 |
| urc_frontend_cpp 0.18.1 lib | 12.66 | 107.80 | 0.12 | 833 | 6,731 |
| urc_codegen_native 0.18.1 lib | 6.64 | 13.43 | 0.49 | 350 | 1,029 |
| urc_lowir_opt 0.18.1 lib | 5.29 | 15.15 | 0.35 | 356 | 1,066 |
| urc_driver 0.18.1 lib | 2.28 | 7.76 | 0.29 | 216 | 624 |
| cppgm 0.18.1 bin | 1.35 | 1.49 | 0.91 | 714 | 974 |
| urc 0.18.1 bin | 1.33 | 1.45 | 0.92 | 708 | 973 |
| urc_codegen_wasm 0.18.1 lib | 1.27 | 3.46 | 0.37 | 112 | 392 |
| urustc 0.18.1 bin | 1.20 | 1.37 | 0.88 | 765 | 654 |
| lowir2native 0.18.1 bin | 1.18 | 1.00 | 1.18 | 633 | 501 |
| lowiropt 0.18.1 bin | 1.12 | 0.94 | 1.19 | 601 | 468 |
| preproc 0.18.1 bin | 1.10 | 0.90 | 1.22 | 604 | 468 |
| all 28 shared units | 66.15 | 225.96 | 0.29 | 1,242 | 6,731 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.18.1 bin | 1.07 | 0.80 | 1.34 | 602 | 453 |
| posttoken 0.18.1 bin | 1.08 | 0.88 | 1.23 | 600 | 465 |
| abimangle 0.18.1 bin | 1.08 | 0.88 | 1.22 | 596 | 458 |
| preproc 0.18.1 bin | 1.10 | 0.90 | 1.22 | 604 | 468 |
| lowiropt 0.18.1 bin | 1.12 | 0.94 | 1.19 | 601 | 468 |
| lowir 0.18.1 bin | 1.06 | 0.89 | 1.19 | 589 | 453 |
| ppexpr 0.18.1 bin | 1.10 | 0.93 | 1.18 | 601 | 456 |
| lowir2native 0.18.1 bin | 1.18 | 1.00 | 1.18 | 633 | 501 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.1 lib | 104.74 | 330.14 | 0.32 | 1,269 | 3,901 |
| urc_frontend_cpp 0.18.1 lib | 46.84 | 116.74 | 0.40 | 913 | 2,591 |
| urc_lowir_opt 0.18.1 lib | 30.50 | 88.69 | 0.34 | 378 | 1,216 |
| urc_codegen_native 0.18.1 lib | 27.64 | 71.24 | 0.39 | 378 | 1,143 |
| urc_driver 0.18.1 lib | 13.15 | 34.83 | 0.38 | 246 | 717 |
| urc_codegen_wasm 0.18.1 lib | 5.94 | 14.06 | 0.42 | 122 | 416 |
| urc_lowir 0.18.1 lib | 3.31 | 6.91 | 0.48 | 112 | 380 |
| urc_asm 0.18.1 lib | 1.29 | 2.64 | 0.49 | 75 | 278 |
| urc_machine 0.18.1 lib | 1.13 | 2.96 | 0.38 | 75 | 274 |
| urc_memory 0.18.1 lib | 0.96 | 2.77 | 0.35 | 107 | 407 |
| urc_backend 0.18.1 lib | 0.63 | 1.25 | 0.50 | 69 | 247 |
| urc_common 0.18.1 lib | 0.55 | 1.19 | 0.46 | 71 | 265 |
| all 28 shared units | 241.02 | 677.59 | 0.36 | 1,269 | 3,901 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cppgm 0.18.1 bin | 0.34 | 0.21 | 1.58 | 274 | 246 |
| abimangle 0.18.1 bin | 0.27 | 0.19 | 1.41 | 245 | 245 |
| ppexpr 0.18.1 bin | 0.27 | 0.19 | 1.38 | 243 | 246 |
| posttoken 0.18.1 bin | 0.26 | 0.19 | 1.38 | 244 | 246 |
| lowir 0.18.1 bin | 0.27 | 0.19 | 1.38 | 241 | 247 |
| lowiropt 0.18.1 bin | 0.28 | 0.21 | 1.34 | 248 | 246 |
| pptoken 0.18.1 bin | 0.27 | 0.20 | 1.33 | 242 | 246 |
| preproc 0.18.1 bin | 0.27 | 0.20 | 1.31 | 245 | 246 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
