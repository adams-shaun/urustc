# Building urustc with rustc and with urustc

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.92× |
| Compiling at `-O3` | 2.67× |
| Generated code at `-O3` | 0.91× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 169.6 | 43.3 | 3.92× | 96.1 | 16.4 | 5.85× |
| `-O3` | 570.4 | 214.0 | 2.67× | 280.0 | 64.1 | 4.37× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 24.5 CPU s, 8.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 213.222 | 233.558 | 0.91× |
| 2 | 211.055 | 232.483 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 13.79 | 45.04 | 0.31 | 1,183 | 3,261 |
| urc_frontend_cpp 0.17.1 lib | 9.98 | 80.48 | 0.12 | 832 | 6,757 |
| urc_codegen_native 0.17.1 lib | 4.42 | 13.30 | 0.33 | 348 | 1,094 |
| urc_lowir_opt 0.17.1 lib | 3.14 | 10.12 | 0.31 | 318 | 1,032 |
| urc_driver 0.17.1 lib | 1.71 | 5.21 | 0.33 | 210 | 654 |
| urc_codegen_wasm 0.17.1 lib | 0.79 | 2.59 | 0.31 | 109 | 428 |
| urustc 0.17.1 bin | 0.74 | 0.74 | 1.00 | 702 | 613 |
| cppgm 0.17.1 bin | 0.67 | 0.89 | 0.75 | 643 | 937 |
| urc 0.17.1 bin | 0.66 | 0.88 | 0.75 | 641 | 939 |
| lowir2native 0.17.1 bin | 0.54 | 0.48 | 1.12 | 557 | 458 |
| lowiropt 0.17.1 bin | 0.48 | 0.48 | 0.98 | 523 | 428 |
| urc_lowir 0.17.1 lib | 0.47 | 1.50 | 0.31 | 102 | 384 |
| all 28 shared units | 41.74 | 168.90 | 0.25 | 1,183 | 6,757 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.17.1 bin | 0.54 | 0.48 | 1.12 | 557 | 458 |
| abimangle 0.17.1 bin | 0.44 | 0.43 | 1.02 | 504 | 416 |
| cargo_urc 0.17.1 bin | 0.43 | 0.42 | 1.01 | 516 | 409 |
| urustc 0.17.1 bin | 0.74 | 0.74 | 1.00 | 702 | 613 |
| ppexpr 0.17.1 bin | 0.41 | 0.42 | 0.98 | 510 | 414 |
| lowiropt 0.17.1 bin | 0.48 | 0.48 | 0.98 | 523 | 428 |
| preproc 0.17.1 bin | 0.43 | 0.44 | 0.98 | 514 | 427 |
| posttoken 0.17.1 bin | 0.42 | 0.43 | 0.96 | 508 | 415 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 86.37 | 280.83 | 0.31 | 1,295 | 3,920 |
| urc_frontend_cpp 0.17.1 lib | 37.01 | 107.07 | 0.35 | 943 | 2,768 |
| urc_codegen_native 0.17.1 lib | 20.73 | 61.18 | 0.34 | 396 | 1,239 |
| urc_lowir_opt 0.17.1 lib | 20.32 | 65.50 | 0.31 | 361 | 1,214 |
| urc_driver 0.17.1 lib | 7.98 | 22.70 | 0.35 | 241 | 759 |
| urc_codegen_wasm 0.17.1 lib | 4.14 | 11.39 | 0.36 | 122 | 458 |
| urc_lowir 0.17.1 lib | 1.87 | 6.85 | 0.27 | 109 | 406 |
| urc_asm 0.17.1 lib | 1.04 | 2.44 | 0.43 | 74 | 304 |
| urc_machine 0.17.1 lib | 0.94 | 2.42 | 0.39 | 73 | 302 |
| urc_memory 0.17.1 lib | 0.70 | 2.36 | 0.30 | 106 | 445 |
| urc_backend 0.17.1 lib | 0.50 | 1.09 | 0.46 | 67 | 275 |
| urc_common 0.17.1 lib | 0.42 | 0.97 | 0.44 | 68 | 288 |
| all 28 shared units | 185.79 | 567.91 | 0.33 | 1,295 | 3,920 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.17.1 bin | 0.25 | 0.12 | 2.05 | 315 | 267 |
| pptoken 0.17.1 bin | 0.25 | 0.13 | 1.91 | 308 | 267 |
| preproc 0.17.1 bin | 0.24 | 0.13 | 1.87 | 310 | 262 |
| ppexpr 0.17.1 bin | 0.24 | 0.13 | 1.82 | 308 | 267 |
| lowir 0.17.1 bin | 0.24 | 0.13 | 1.79 | 306 | 262 |
| abimangle 0.17.1 bin | 0.24 | 0.14 | 1.76 | 307 | 268 |
| lowir2native 0.17.1 bin | 0.28 | 0.16 | 1.72 | 328 | 267 |
| cargo_urc 0.17.1 bin | 0.27 | 0.16 | 1.70 | 304 | 264 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
