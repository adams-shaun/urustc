# Building urustc with rustc and with urustc

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.66× |
| Elapsed time at `-O0`, rustc with 16 units | 3.95× |
| Compiling at `-O3` | 2.52× |
| Elapsed time at `-O3`, rustc with 16 units | 3.05× |
| Generated code at `-O3` | 0.91× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.943× | 3.662× | -7.1% |
| Compiling at `-O3` | 2.721× | 2.521× | -7.4% |
| Generated code at `-O3` | 0.914× | 0.908× | -0.6% |
| Standard library, CPU s | 37.9 | 33.7 | -10.9% |
| Build at `-O0`, CPU s | 70.9 | 58.5 | -17.4% |
| Build at `-O3`, CPU s | 310.5 | 275.6 | -11.2% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 214.3 | 58.5 | 3.66× | 125.1 | 22.2 | 5.64× |
| `-O3` | 694.9 | 275.6 | 2.52× | 342.8 | 82.6 | 4.15× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 258.8 | 87.6 | 22.2 | 3.95× |
| `-O3` | 942.1 | 251.4 | 82.6 | 3.05× |

urustc also builds its standard library once per installation: 33.7 CPU s, 11.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 275.889 | 304.806 | 0.91× |
| 2 | 276.051 | 302.728 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 18.73 | 52.71 | 0.36 | 1,183 | 3,264 |
| urc_frontend_cpp 0.17.1 lib | 13.16 | 105.26 | 0.12 | 832 | 6,759 |
| urc_codegen_native 0.17.1 lib | 4.36 | 17.12 | 0.25 | 348 | 1,093 |
| urc_lowir_opt 0.17.1 lib | 4.33 | 13.08 | 0.33 | 318 | 1,032 |
| urc_driver 0.17.1 lib | 2.47 | 5.47 | 0.45 | 210 | 654 |
| urc_codegen_wasm 0.17.1 lib | 1.14 | 3.51 | 0.33 | 109 | 428 |
| urustc 0.17.1 bin | 0.98 | 1.10 | 0.89 | 703 | 611 |
| urc 0.17.1 bin | 0.82 | 1.14 | 0.72 | 642 | 935 |
| cppgm 0.17.1 bin | 0.76 | 1.16 | 0.66 | 642 | 936 |
| lowir2native 0.17.1 bin | 0.67 | 0.66 | 1.02 | 558 | 460 |
| urc_memory 0.17.1 lib | 0.66 | 2.16 | 0.30 | 96 | 425 |
| urc_lowir 0.17.1 lib | 0.64 | 2.00 | 0.32 | 102 | 384 |
| all 28 shared units | 54.32 | 213.09 | 0.25 | 1,183 | 6,759 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.17.1 bin | 0.53 | 0.50 | 1.05 | 511 | 414 |
| abimangle 0.17.1 bin | 0.52 | 0.50 | 1.04 | 496 | 416 |
| lowir2native 0.17.1 bin | 0.67 | 0.66 | 1.02 | 558 | 460 |
| preproc 0.17.1 bin | 0.56 | 0.55 | 1.02 | 506 | 423 |
| posttoken 0.17.1 bin | 0.52 | 0.53 | 0.99 | 508 | 415 |
| pptoken 0.17.1 bin | 0.52 | 0.52 | 0.99 | 509 | 412 |
| cargo_urc 0.17.1 bin | 0.53 | 0.54 | 0.98 | 516 | 409 |
| lowiropt 0.17.1 bin | 0.57 | 0.59 | 0.97 | 521 | 427 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 105.22 | 335.84 | 0.31 | 1,295 | 3,920 |
| urc_frontend_cpp 0.17.1 lib | 48.43 | 133.32 | 0.36 | 943 | 2,769 |
| urc_codegen_native 0.17.1 lib | 26.91 | 77.94 | 0.35 | 395 | 1,239 |
| urc_lowir_opt 0.17.1 lib | 25.64 | 86.11 | 0.30 | 360 | 1,213 |
| urc_driver 0.17.1 lib | 13.70 | 28.06 | 0.49 | 241 | 759 |
| urc_codegen_wasm 0.17.1 lib | 5.42 | 15.13 | 0.36 | 122 | 459 |
| urc_lowir 0.17.1 lib | 2.40 | 8.77 | 0.27 | 109 | 406 |
| urc_asm 0.17.1 lib | 1.30 | 3.01 | 0.43 | 74 | 304 |
| urc_machine 0.17.1 lib | 1.23 | 3.15 | 0.39 | 73 | 302 |
| urc_memory 0.17.1 lib | 0.92 | 2.95 | 0.31 | 105 | 445 |
| urc_backend 0.17.1 lib | 0.67 | 1.44 | 0.46 | 67 | 272 |
| urc_common 0.17.1 lib | 0.53 | 1.27 | 0.42 | 68 | 288 |
| all 28 shared units | 237.11 | 700.94 | 0.34 | 1,295 | 3,920 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.17.1 bin | 0.31 | 0.17 | 1.80 | 305 | 267 |
| abimangle 0.17.1 bin | 0.31 | 0.18 | 1.79 | 307 | 264 |
| posttoken 0.17.1 bin | 0.31 | 0.17 | 1.77 | 309 | 262 |
| preproc 0.17.1 bin | 0.31 | 0.17 | 1.77 | 309 | 267 |
| ppexpr 0.17.1 bin | 0.30 | 0.17 | 1.75 | 309 | 267 |
| lowiropt 0.17.1 bin | 0.33 | 0.20 | 1.68 | 315 | 267 |
| pptoken 0.17.1 bin | 0.30 | 0.18 | 1.67 | 308 | 267 |
| lowir2native 0.17.1 bin | 0.36 | 0.22 | 1.65 | 327 | 262 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
