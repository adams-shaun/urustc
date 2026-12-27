# Building urustc with rustc and with urustc

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.14× |
| Elapsed time at `-O0`, rustc with 16 units | 4.31× |
| Compiling at `-O3` | 2.65× |
| Elapsed time at `-O3`, rustc with 16 units | 3.39× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.917× | 3.138× | -19.9% |
| Compiling at `-O3` | 2.666× | 2.645× | -0.8% |
| Generated code at `-O3` | 0.910× | 0.959× | +5.4% |
| Standard library, CPU s | 24.5 | 29.6 | +21.1% |
| Build at `-O0`, CPU s | 43.3 | 55.3 | +27.6% |
| Build at `-O3`, CPU s | 214.0 | 223.5 | +4.4% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 173.4 | 55.3 | 3.14× | 99.8 | 16.7 | 5.96× |
| `-O3` | 591.2 | 223.5 | 2.65× | 296.9 | 60.0 | 4.95× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 206.2 | 72.2 | 16.7 | 4.31× |
| `-O3` | 758.3 | 203.1 | 60.0 | 3.39× |

urustc also builds its standard library once per installation: 29.6 CPU s, 9.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 230.293 | 239.002 | 0.96× |
| 2 | 228.453 | 239.179 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 14.16 | 44.14 | 0.32 | 1,215 | 3,343 |
| urc_frontend_cpp 0.17.1 lib | 10.49 | 90.19 | 0.12 | 833 | 6,759 |
| urc_codegen_native 0.17.1 lib | 4.35 | 13.80 | 0.32 | 349 | 1,095 |
| urc_lowir_opt 0.17.1 lib | 3.40 | 11.09 | 0.31 | 327 | 1,050 |
| urc_driver 0.17.1 lib | 1.77 | 4.93 | 0.36 | 211 | 657 |
| urustc 0.17.1 bin | 0.86 | 0.83 | 1.03 | 721 | 628 |
| urc_codegen_wasm 0.17.1 lib | 0.79 | 2.60 | 0.30 | 109 | 429 |
| cppgm 0.17.1 bin | 0.74 | 0.96 | 0.77 | 653 | 947 |
| urc 0.17.1 bin | 0.72 | 1.00 | 0.73 | 653 | 946 |
| lowir2native 0.17.1 bin | 0.56 | 0.58 | 0.97 | 566 | 467 |
| urc_lowir 0.17.1 lib | 0.50 | 1.61 | 0.31 | 104 | 388 |
| lowiropt 0.17.1 bin | 0.49 | 0.53 | 0.92 | 530 | 437 |
| all 28 shared units | 43.44 | 179.86 | 0.24 | 1,215 | 6,759 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.17.1 bin | 0.46 | 0.44 | 1.04 | 519 | 424 |
| urustc 0.17.1 bin | 0.86 | 0.83 | 1.03 | 721 | 628 |
| lowir 0.17.1 bin | 0.46 | 0.46 | 1.01 | 507 | 414 |
| preproc 0.17.1 bin | 0.47 | 0.48 | 0.97 | 519 | 429 |
| lowir2native 0.17.1 bin | 0.56 | 0.58 | 0.97 | 566 | 467 |
| cargo_urc 0.17.1 bin | 0.43 | 0.45 | 0.95 | 523 | 413 |
| pptoken 0.17.1 bin | 0.45 | 0.48 | 0.94 | 506 | 418 |
| abimangle 0.17.1 bin | 0.46 | 0.50 | 0.92 | 502 | 426 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 89.27 | 297.99 | 0.30 | 1,326 | 4,049 |
| urc_frontend_cpp 0.17.1 lib | 34.21 | 112.42 | 0.30 | 943 | 2,764 |
| urc_lowir_opt 0.17.1 lib | 21.53 | 71.27 | 0.30 | 370 | 1,231 |
| urc_codegen_native 0.17.1 lib | 20.77 | 61.71 | 0.34 | 396 | 1,240 |
| urc_driver 0.17.1 lib | 10.32 | 22.38 | 0.46 | 245 | 761 |
| urc_codegen_wasm 0.17.1 lib | 4.23 | 11.95 | 0.35 | 124 | 464 |
| urc_lowir 0.17.1 lib | 2.01 | 7.66 | 0.26 | 113 | 411 |
| urc_asm 0.17.1 lib | 1.00 | 2.42 | 0.41 | 74 | 304 |
| urc_machine 0.17.1 lib | 0.82 | 2.44 | 0.33 | 73 | 302 |
| urc_memory 0.17.1 lib | 0.69 | 2.38 | 0.29 | 106 | 445 |
| urc_backend 0.17.1 lib | 0.49 | 1.11 | 0.44 | 66 | 272 |
| urc_common 0.17.1 lib | 0.41 | 1.02 | 0.40 | 70 | 292 |
| all 28 shared units | 188.77 | 598.04 | 0.32 | 1,326 | 4,049 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.17.1 bin | 0.18 | 0.14 | 1.34 | 235 | 262 |
| pptoken 0.17.1 bin | 0.18 | 0.14 | 1.28 | 234 | 262 |
| lowir2native 0.17.1 bin | 0.23 | 0.18 | 1.28 | 253 | 263 |
| lowir 0.17.1 bin | 0.18 | 0.14 | 1.27 | 230 | 267 |
| lowiropt 0.17.1 bin | 0.20 | 0.16 | 1.26 | 240 | 267 |
| ppexpr 0.17.1 bin | 0.18 | 0.14 | 1.25 | 234 | 267 |
| posttoken 0.17.1 bin | 0.18 | 0.15 | 1.19 | 234 | 267 |
| abimangle 0.17.1 bin | 0.16 | 0.14 | 1.16 | 234 | 269 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
