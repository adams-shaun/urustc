# Building urustc with rustc and with urustc

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.37× |
| Elapsed time at `-O0`, rustc with 16 units | 4.53× |
| Compiling at `-O3` | 2.78× |
| Elapsed time at `-O3`, rustc with 16 units | 3.43× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 212.8 | 63.1 | 3.37× | 127.9 | 19.6 | 6.52× |
| `-O3` | 612.3 | 220.2 | 2.78× | 302.9 | 62.0 | 4.89× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 257.8 | 88.9 | 19.6 | 4.53× |
| `-O3` | 790.5 | 212.7 | 62.0 | 3.43× |

urustc also builds its standard library once per installation: 33.5 CPU s, 10.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 222.148 | 229.813 | 0.97× |
| 2 | 223.332 | 232.675 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.976. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 16.46 | 51.37 | 0.32 | 1,219 | 3,345 |
| urc_frontend_cpp 0.17.1 lib | 12.75 | 113.49 | 0.11 | 832 | 6,758 |
| urc_codegen_native 0.17.1 lib | 5.36 | 14.91 | 0.36 | 349 | 1,094 |
| urc_lowir_opt 0.17.1 lib | 3.96 | 12.68 | 0.31 | 334 | 1,066 |
| urc_driver 0.17.1 lib | 2.13 | 6.42 | 0.33 | 211 | 657 |
| urc_codegen_wasm 0.17.1 lib | 0.96 | 3.20 | 0.30 | 110 | 429 |
| urustc 0.17.1 bin | 0.94 | 1.12 | 0.84 | 721 | 625 |
| cppgm 0.17.1 bin | 0.80 | 1.11 | 0.72 | 657 | 948 |
| urc 0.17.1 bin | 0.76 | 1.06 | 0.72 | 655 | 949 |
| urc_lowir 0.17.1 lib | 0.60 | 1.82 | 0.33 | 104 | 388 |
| urc_memory 0.17.1 lib | 0.58 | 2.05 | 0.28 | 97 | 429 |
| lowiropt 0.17.1 bin | 0.55 | 0.58 | 0.94 | 534 | 439 |
| all 28 shared units | 51.06 | 217.32 | 0.23 | 1,219 | 6,758 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.17.1 bin | 0.51 | 0.52 | 0.98 | 508 | 421 |
| ppexpr 0.17.1 bin | 0.50 | 0.51 | 0.97 | 514 | 422 |
| preproc 0.17.1 bin | 0.51 | 0.54 | 0.94 | 525 | 432 |
| lowiropt 0.17.1 bin | 0.55 | 0.58 | 0.94 | 534 | 439 |
| lowir 0.17.1 bin | 0.50 | 0.53 | 0.93 | 507 | 417 |
| abimangle 0.17.1 bin | 0.48 | 0.53 | 0.92 | 508 | 425 |
| cargo_urc 0.17.1 bin | 0.49 | 0.54 | 0.92 | 522 | 415 |
| posttoken 0.17.1 bin | 0.49 | 0.55 | 0.88 | 517 | 424 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 83.47 | 290.28 | 0.29 | 1,267 | 4,046 |
| urc_frontend_cpp 0.17.1 lib | 36.71 | 109.23 | 0.34 | 910 | 2,773 |
| urc_lowir_opt 0.17.1 lib | 21.11 | 71.81 | 0.29 | 349 | 1,244 |
| urc_codegen_native 0.17.1 lib | 19.62 | 62.17 | 0.32 | 376 | 1,240 |
| urc_driver 0.17.1 lib | 10.21 | 28.43 | 0.36 | 241 | 761 |
| urc_codegen_wasm 0.17.1 lib | 4.25 | 11.61 | 0.37 | 119 | 465 |
| urc_lowir 0.17.1 lib | 2.54 | 6.03 | 0.42 | 110 | 411 |
| urc_asm 0.17.1 lib | 0.96 | 2.34 | 0.41 | 73 | 304 |
| urc_machine 0.17.1 lib | 0.95 | 2.41 | 0.39 | 72 | 302 |
| urc_memory 0.17.1 lib | 0.77 | 2.50 | 0.31 | 106 | 448 |
| urc_backend 0.17.1 lib | 0.50 | 1.12 | 0.44 | 67 | 275 |
| urc_common 0.17.1 lib | 0.43 | 1.08 | 0.39 | 70 | 292 |
| all 28 shared units | 184.75 | 592.79 | 0.31 | 1,267 | 4,046 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.17.1 bin | 0.19 | 0.14 | 1.36 | 235 | 267 |
| lowiropt 0.17.1 bin | 0.21 | 0.18 | 1.20 | 241 | 263 |
| preproc 0.17.1 bin | 0.20 | 0.17 | 1.16 | 236 | 267 |
| lowir2native 0.17.1 bin | 0.23 | 0.21 | 1.11 | 253 | 263 |
| pptoken 0.17.1 bin | 0.18 | 0.16 | 1.10 | 234 | 263 |
| cppgm 0.17.1 bin | 0.26 | 0.24 | 1.10 | 272 | 268 |
| urc 0.17.1 bin | 0.26 | 0.25 | 1.08 | 271 | 268 |
| abimangle 0.17.1 bin | 0.19 | 0.17 | 1.08 | 234 | 269 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
