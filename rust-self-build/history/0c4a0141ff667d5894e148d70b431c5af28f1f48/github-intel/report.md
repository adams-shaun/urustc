# Building urustc with rustc and with urustc

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.27× |
| Elapsed time at `-O0`, rustc with 16 units | 4.08× |
| Compiling at `-O3` | 2.49× |
| Elapsed time at `-O3`, rustc with 16 units | 2.95× |
| Generated code at `-O3` | 0.90× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 198.2 | 60.5 | 3.27× | 114.5 | 19.8 | 5.79× |
| `-O3` | 694.3 | 278.3 | 2.49× | 345.0 | 81.9 | 4.21× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 234.3 | 80.8 | 19.8 | 4.08× |
| `-O3` | 906.6 | 241.3 | 81.9 | 2.95× |

urustc also builds its standard library once per installation: 31.8 CPU s, 10.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 284.123 | 317.345 | 0.90× |
| 2 | 289.503 | 316.491 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.004. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 15.83 | 52.73 | 0.30 | 1,195 | 3,298 |
| urc_frontend_cpp 0.17.1 lib | 12.74 | 94.20 | 0.14 | 831 | 6,759 |
| urc_codegen_native 0.17.1 lib | 5.42 | 14.12 | 0.38 | 348 | 1,093 |
| urc_lowir_opt 0.17.1 lib | 3.84 | 12.02 | 0.32 | 318 | 1,032 |
| urc_driver 0.17.1 lib | 2.04 | 6.75 | 0.30 | 210 | 653 |
| urc_codegen_wasm 0.17.1 lib | 0.99 | 3.13 | 0.32 | 109 | 428 |
| urustc 0.17.1 bin | 0.90 | 1.01 | 0.89 | 705 | 621 |
| urc 0.17.1 bin | 0.76 | 1.08 | 0.70 | 644 | 941 |
| cppgm 0.17.1 bin | 0.63 | 1.04 | 0.61 | 645 | 941 |
| urc_lowir 0.17.1 lib | 0.61 | 1.88 | 0.32 | 104 | 387 |
| lowir2native 0.17.1 bin | 0.60 | 0.56 | 1.08 | 561 | 462 |
| urc_memory 0.17.1 lib | 0.56 | 1.93 | 0.29 | 97 | 423 |
| all 28 shared units | 50.06 | 197.53 | 0.25 | 1,195 | 6,759 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.17.1 bin | 0.60 | 0.56 | 1.08 | 561 | 462 |
| ppexpr 0.17.1 bin | 0.47 | 0.44 | 1.06 | 516 | 417 |
| abimangle 0.17.1 bin | 0.47 | 0.47 | 1.01 | 500 | 423 |
| lowir 0.17.1 bin | 0.49 | 0.49 | 1.00 | 503 | 412 |
| lowiropt 0.17.1 bin | 0.54 | 0.54 | 0.99 | 528 | 430 |
| posttoken 0.17.1 bin | 0.48 | 0.50 | 0.98 | 513 | 418 |
| pptoken 0.17.1 bin | 0.49 | 0.53 | 0.92 | 512 | 414 |
| cargo_urc 0.17.1 bin | 0.48 | 0.52 | 0.92 | 519 | 411 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 103.71 | 332.97 | 0.31 | 1,304 | 3,968 |
| urc_frontend_cpp 0.17.1 lib | 46.12 | 132.25 | 0.35 | 942 | 2,768 |
| urc_codegen_native 0.17.1 lib | 25.54 | 74.60 | 0.34 | 395 | 1,239 |
| urc_lowir_opt 0.17.1 lib | 24.94 | 81.41 | 0.31 | 361 | 1,213 |
| urc_driver 0.17.1 lib | 12.46 | 35.68 | 0.35 | 241 | 760 |
| urc_codegen_wasm 0.17.1 lib | 5.11 | 14.27 | 0.36 | 122 | 464 |
| urc_lowir 0.17.1 lib | 2.47 | 9.36 | 0.26 | 112 | 410 |
| urc_asm 0.17.1 lib | 1.29 | 2.92 | 0.44 | 74 | 301 |
| urc_machine 0.17.1 lib | 1.11 | 3.10 | 0.36 | 73 | 302 |
| urc_memory 0.17.1 lib | 0.86 | 2.72 | 0.32 | 106 | 445 |
| urc_backend 0.17.1 lib | 0.62 | 1.38 | 0.45 | 67 | 275 |
| urc_common 0.17.1 lib | 0.50 | 1.24 | 0.40 | 69 | 288 |
| all 28 shared units | 229.10 | 695.75 | 0.33 | 1,304 | 3,968 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.17.1 bin | 0.28 | 0.16 | 1.72 | 310 | 262 |
| preproc 0.17.1 bin | 0.28 | 0.16 | 1.71 | 311 | 262 |
| lowir 0.17.1 bin | 0.28 | 0.17 | 1.70 | 306 | 267 |
| pptoken 0.17.1 bin | 0.27 | 0.16 | 1.66 | 309 | 263 |
| posttoken 0.17.1 bin | 0.28 | 0.17 | 1.65 | 309 | 267 |
| abimangle 0.17.1 bin | 0.27 | 0.17 | 1.61 | 308 | 269 |
| lowiropt 0.17.1 bin | 0.29 | 0.18 | 1.60 | 316 | 267 |
| cppgm 0.17.1 bin | 0.35 | 0.22 | 1.55 | 345 | 267 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
