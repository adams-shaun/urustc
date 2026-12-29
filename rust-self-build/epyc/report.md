# Building urustc with rustc and with urustc

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.12× |
| Elapsed time at `-O0`, rustc with 16 units | 4.15× |
| Compiling at `-O3` | 2.46× |
| Elapsed time at `-O3`, rustc with 16 units | 3.12× |
| Generated code at `-O3` | 0.99× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 188.1 | 60.4 | 3.12× | 106.9 | 18.9 | 5.67× |
| `-O3` | 514.7 | 209.6 | 2.46× | 268.4 | 60.0 | 4.47× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 227.9 | 78.4 | 18.9 | 4.15× |
| `-O3` | 679.5 | 187.3 | 60.0 | 3.12× |

urustc also builds its standard library once per installation: 29.3 CPU s, 9.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 194.819 | 197.533 | 0.99× |
| 2 | 196.913 | 198.369 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.953. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.2 lib | 15.29 | 41.93 | 0.36 | 1,303 | 3,463 |
| urc_frontend_cpp 0.18.2 lib | 9.51 | 88.50 | 0.11 | 837 | 6,736 |
| urc_lowir_opt 0.18.2 lib | 3.54 | 10.68 | 0.33 | 359 | 1,066 |
| urc_codegen_native 0.18.2 lib | 3.25 | 11.93 | 0.27 | 357 | 1,036 |
| urc_driver 0.18.2 lib | 1.72 | 4.67 | 0.37 | 224 | 648 |
| cppgm 0.18.2 bin | 1.10 | 1.37 | 0.80 | 724 | 996 |
| urc 0.18.2 bin | 1.09 | 1.30 | 0.84 | 719 | 994 |
| urustc 0.18.2 bin | 1.02 | 1.26 | 0.81 | 783 | 676 |
| lowir2native 0.18.2 bin | 0.92 | 0.96 | 0.96 | 638 | 512 |
| lowiropt 0.18.2 bin | 0.91 | 0.92 | 0.99 | 614 | 497 |
| lowir 0.18.2 bin | 0.87 | 0.94 | 0.92 | 594 | 479 |
| preproc 0.18.2 bin | 0.86 | 0.89 | 0.96 | 612 | 495 |
| all 28 shared units | 47.00 | 177.30 | 0.27 | 1,303 | 6,736 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.18.2 bin | 0.84 | 0.81 | 1.04 | 616 | 492 |
| lowiropt 0.18.2 bin | 0.91 | 0.92 | 0.99 | 614 | 497 |
| preproc 0.18.2 bin | 0.86 | 0.89 | 0.96 | 612 | 495 |
| lowir2native 0.18.2 bin | 0.92 | 0.96 | 0.96 | 638 | 512 |
| pptoken 0.18.2 bin | 0.84 | 0.88 | 0.96 | 608 | 496 |
| ppexpr 0.18.2 bin | 0.83 | 0.88 | 0.94 | 606 | 480 |
| abimangle 0.18.2 bin | 0.83 | 0.88 | 0.94 | 604 | 489 |
| lowir 0.18.2 bin | 0.87 | 0.94 | 0.92 | 594 | 479 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.2 lib | 80.08 | 260.77 | 0.31 | 1,356 | 4,080 |
| urc_frontend_cpp 0.18.2 lib | 32.72 | 92.52 | 0.35 | 917 | 2,590 |
| urc_lowir_opt 0.18.2 lib | 21.26 | 64.04 | 0.33 | 375 | 1,217 |
| urc_codegen_native 0.18.2 lib | 19.13 | 50.81 | 0.38 | 387 | 1,151 |
| urc_driver 0.18.2 lib | 9.39 | 19.40 | 0.48 | 254 | 733 |
| urc_codegen_wasm 0.18.2 lib | 4.00 | 9.80 | 0.41 | 126 | 416 |
| urc_lowir 0.18.2 lib | 2.25 | 6.49 | 0.35 | 115 | 380 |
| urc_asm 0.18.2 lib | 1.02 | 2.29 | 0.44 | 81 | 283 |
| urc_machine 0.18.2 lib | 0.83 | 2.13 | 0.39 | 78 | 275 |
| urc_memory 0.18.2 lib | 0.68 | 2.14 | 0.32 | 110 | 407 |
| urc_backend 0.18.2 lib | 0.46 | 0.90 | 0.51 | 73 | 247 |
| urustc 0.18.2 bin | 0.42 | 0.44 | 0.94 | 320 | 265 |
| all 28 shared units | 175.60 | 515.60 | 0.34 | 1,356 | 4,080 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.2 bin | 0.25 | 0.17 | 1.49 | 268 | 247 |
| ppexpr 0.18.2 bin | 0.21 | 0.17 | 1.27 | 253 | 247 |
| abimangle 0.18.2 bin | 0.21 | 0.17 | 1.25 | 253 | 248 |
| pptoken 0.18.2 bin | 0.21 | 0.17 | 1.25 | 253 | 248 |
| lowir 0.18.2 bin | 0.22 | 0.17 | 1.24 | 252 | 247 |
| lowiropt 0.18.2 bin | 0.23 | 0.18 | 1.24 | 257 | 247 |
| preproc 0.18.2 bin | 0.21 | 0.17 | 1.23 | 253 | 239 |
| posttoken 0.18.2 bin | 0.20 | 0.17 | 1.20 | 252 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
