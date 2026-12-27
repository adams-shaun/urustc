# Building urustc with rustc and with urustc

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.90× |
| Elapsed time at `-O0`, rustc with 16 units | 4.17× |
| Compiling at `-O3` | 2.49× |
| Elapsed time at `-O3`, rustc with 16 units | 3.38× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 240.4 | 82.8 | 2.90× | 140.1 | 24.5 | 5.71× |
| `-O3` | 721.0 | 289.8 | 2.49× | 352.6 | 77.1 | 4.57× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 296.8 | 102.3 | 24.5 | 4.17× |
| `-O3` | 962.4 | 260.5 | 77.1 | 3.38× |

urustc also builds its standard library once per installation: 43.6 CPU s, 14.0 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 288.921 | 301.450 | 0.96× |
| 2 | 289.679 | 302.305 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 20.72 | 62.77 | 0.33 | 1,216 | 3,342 |
| urc_frontend_cpp 0.17.1 lib | 15.78 | 118.40 | 0.13 | 833 | 6,755 |
| urc_codegen_native 0.17.1 lib | 5.43 | 19.28 | 0.28 | 349 | 1,095 |
| urc_lowir_opt 0.17.1 lib | 4.96 | 14.78 | 0.34 | 327 | 1,050 |
| urc_driver 0.17.1 lib | 2.79 | 6.22 | 0.45 | 211 | 657 |
| urc_codegen_wasm 0.17.1 lib | 1.41 | 4.00 | 0.35 | 109 | 429 |
| urustc 0.17.1 bin | 1.09 | 1.20 | 0.91 | 720 | 627 |
| urc 0.17.1 bin | 0.91 | 1.26 | 0.73 | 652 | 947 |
| cppgm 0.17.1 bin | 0.86 | 1.10 | 0.78 | 653 | 946 |
| urc_memory 0.17.1 lib | 0.77 | 2.32 | 0.33 | 97 | 422 |
| urc_lowir 0.17.1 lib | 0.76 | 2.21 | 0.34 | 104 | 391 |
| lowir2native 0.17.1 bin | 0.72 | 0.70 | 1.02 | 564 | 468 |
| all 28 shared units | 62.33 | 242.38 | 0.26 | 1,216 | 6,755 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.17.1 bin | 0.56 | 0.47 | 1.18 | 515 | 425 |
| pptoken 0.17.1 bin | 0.61 | 0.57 | 1.07 | 506 | 418 |
| lowiropt 0.17.1 bin | 0.63 | 0.61 | 1.05 | 531 | 441 |
| abimangle 0.17.1 bin | 0.58 | 0.56 | 1.05 | 502 | 421 |
| ppexpr 0.17.1 bin | 0.58 | 0.57 | 1.02 | 518 | 423 |
| lowir2native 0.17.1 bin | 0.72 | 0.70 | 1.02 | 564 | 468 |
| lowir 0.17.1 bin | 0.57 | 0.58 | 0.99 | 505 | 414 |
| preproc 0.17.1 bin | 0.55 | 0.57 | 0.97 | 520 | 433 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.1 lib | 106.38 | 339.23 | 0.31 | 1,327 | 4,040 |
| urc_frontend_cpp 0.17.1 lib | 46.03 | 138.42 | 0.33 | 943 | 2,775 |
| urc_lowir_opt 0.17.1 lib | 27.60 | 89.08 | 0.31 | 370 | 1,231 |
| urc_codegen_native 0.17.1 lib | 25.94 | 78.70 | 0.33 | 396 | 1,241 |
| urc_driver 0.17.1 lib | 9.85 | 37.76 | 0.26 | 244 | 760 |
| urc_codegen_wasm 0.17.1 lib | 5.67 | 15.26 | 0.37 | 123 | 466 |
| urc_lowir 0.17.1 lib | 3.35 | 9.48 | 0.35 | 113 | 411 |
| urc_asm 0.17.1 lib | 1.24 | 2.92 | 0.43 | 74 | 304 |
| urc_machine 0.17.1 lib | 1.11 | 3.26 | 0.34 | 73 | 302 |
| urc_memory 0.17.1 lib | 0.99 | 2.97 | 0.33 | 106 | 444 |
| urc_backend 0.17.1 lib | 0.67 | 1.44 | 0.46 | 67 | 275 |
| urc_common 0.17.1 lib | 0.55 | 1.27 | 0.43 | 70 | 292 |
| all 28 shared units | 233.48 | 724.22 | 0.32 | 1,327 | 4,040 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.17.1 bin | 0.25 | 0.17 | 1.44 | 241 | 267 |
| posttoken 0.17.1 bin | 0.24 | 0.20 | 1.22 | 234 | 267 |
| abimangle 0.17.1 bin | 0.24 | 0.20 | 1.22 | 234 | 264 |
| preproc 0.17.1 bin | 0.24 | 0.20 | 1.22 | 235 | 267 |
| pptoken 0.17.1 bin | 0.23 | 0.19 | 1.21 | 234 | 262 |
| lowir 0.17.1 bin | 0.24 | 0.20 | 1.20 | 231 | 267 |
| urc 0.17.1 bin | 0.32 | 0.27 | 1.18 | 271 | 267 |
| lowir2native 0.17.1 bin | 0.29 | 0.25 | 1.17 | 253 | 262 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
