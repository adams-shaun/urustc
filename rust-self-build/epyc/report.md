# Building urustc with rustc and with urustc

Measured compiler: urustc at `85cf16510`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.71× |
| Elapsed time at `-O0`, rustc with 16 units | 3.67× |
| Compiling at `-O3` | 2.42× |
| Elapsed time at `-O3`, rustc with 16 units | 3.20× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 231.7 | 85.4 | 2.71× | 133.7 | 26.2 | 5.10× |
| `-O3` | 685.9 | 283.0 | 2.42× | 335.4 | 77.5 | 4.32× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 293.1 | 96.3 | 26.2 | 3.67× |
| `-O3` | 907.2 | 247.8 | 77.5 | 3.20× |

urustc also builds its standard library once per installation: 45.3 CPU s, 14.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 277.304 | 297.135 | 0.93× |
| 2 | 286.729 | 301.363 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.993. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 21.63 | 61.37 | 0.35 | 1,231 | 3,289 |
| urc_frontend_cpp 0.18.0 lib | 13.92 | 116.06 | 0.12 | 833 | 6,666 |
| urc_codegen_native 0.18.0 lib | 6.55 | 18.01 | 0.36 | 350 | 1,024 |
| urc_lowir_opt 0.18.0 lib | 4.96 | 14.05 | 0.35 | 333 | 1,007 |
| urc_driver 0.18.0 lib | 2.56 | 7.75 | 0.33 | 216 | 621 |
| urc 0.18.0 bin | 1.38 | 1.52 | 0.91 | 683 | 964 |
| cppgm 0.18.0 bin | 1.36 | 1.48 | 0.92 | 677 | 962 |
| urc_codegen_wasm 0.18.0 lib | 1.31 | 3.62 | 0.36 | 112 | 389 |
| urustc 0.18.0 bin | 1.23 | 1.42 | 0.87 | 745 | 645 |
| lowir2native 0.18.0 bin | 1.17 | 1.02 | 1.14 | 599 | 487 |
| lowiropt 0.18.0 bin | 1.13 | 0.96 | 1.18 | 567 | 460 |
| abimangle 0.18.0 bin | 1.12 | 0.91 | 1.23 | 566 | 462 |
| all 28 shared units | 68.00 | 241.20 | 0.28 | 1,231 | 6,666 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.18.0 bin | 1.08 | 0.81 | 1.32 | 570 | 454 |
| posttoken 0.18.0 bin | 1.09 | 0.85 | 1.29 | 562 | 454 |
| abimangle 0.18.0 bin | 1.12 | 0.91 | 1.23 | 566 | 462 |
| ppexpr 0.18.0 bin | 1.12 | 0.93 | 1.20 | 564 | 454 |
| preproc 0.18.0 bin | 1.08 | 0.91 | 1.19 | 566 | 469 |
| lowir 0.18.0 bin | 1.11 | 0.93 | 1.19 | 551 | 449 |
| pptoken 0.18.0 bin | 1.10 | 0.94 | 1.18 | 561 | 453 |
| lowiropt 0.18.0 bin | 1.13 | 0.96 | 1.18 | 567 | 460 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 107.74 | 327.74 | 0.33 | 1,296 | 3,877 |
| urc_frontend_cpp 0.18.0 lib | 42.80 | 124.52 | 0.34 | 915 | 2,582 |
| urc_lowir_opt 0.18.0 lib | 27.21 | 82.25 | 0.33 | 350 | 1,146 |
| urc_codegen_native 0.18.0 lib | 26.20 | 72.38 | 0.36 | 377 | 1,140 |
| urc_driver 0.18.0 lib | 13.86 | 30.64 | 0.45 | 246 | 716 |
| urc_codegen_wasm 0.18.0 lib | 5.65 | 14.20 | 0.40 | 122 | 414 |
| urc_lowir 0.18.0 lib | 2.64 | 8.69 | 0.30 | 110 | 377 |
| urc_machine 0.18.0 lib | 1.23 | 2.99 | 0.41 | 74 | 274 |
| urc_asm 0.18.0 lib | 1.21 | 2.65 | 0.46 | 74 | 277 |
| urc_memory 0.18.0 lib | 0.98 | 2.81 | 0.35 | 107 | 403 |
| urc_backend 0.18.0 lib | 0.65 | 1.35 | 0.48 | 68 | 249 |
| urc_common 0.18.0 lib | 0.57 | 1.17 | 0.48 | 71 | 265 |
| all 28 shared units | 235.22 | 675.55 | 0.35 | 1,296 | 3,877 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc 0.18.0 bin | 0.34 | 0.23 | 1.49 | 270 | 246 |
| ppexpr 0.18.0 bin | 0.28 | 0.19 | 1.48 | 237 | 246 |
| abimangle 0.18.0 bin | 0.27 | 0.19 | 1.44 | 239 | 247 |
| pptoken 0.18.0 bin | 0.27 | 0.19 | 1.42 | 237 | 238 |
| lowir 0.18.0 bin | 0.27 | 0.19 | 1.41 | 236 | 245 |
| preproc 0.18.0 bin | 0.28 | 0.20 | 1.40 | 241 | 245 |
| posttoken 0.18.0 bin | 0.27 | 0.20 | 1.37 | 240 | 238 |
| lowir2native 0.18.0 bin | 0.30 | 0.23 | 1.34 | 255 | 246 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449) · [Results](results.json)
