# Building urustc with rustc and with urustc

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.78× |
| Elapsed time at `-O0`, rustc with 16 units | 3.54× |
| Compiling at `-O3` | 2.41× |
| Elapsed time at `-O3`, rustc with 16 units | 3.01× |
| Generated code at `-O3` | 0.92× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 189.2 | 68.0 | 2.78× | 107.8 | 21.2 | 5.08× |
| `-O3` | 604.7 | 251.0 | 2.41× | 305.9 | 70.2 | 4.36× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 225.8 | 75.1 | 21.2 | 3.54× |
| `-O3` | 786.4 | 211.5 | 70.2 | 3.01× |

urustc also builds its standard library once per installation: 36.9 CPU s, 11.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 243.624 | 265.699 | 0.92× |
| 2 | 252.203 | 272.130 | 0.93× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.961. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 16.89 | 50.63 | 0.33 | 1,240 | 3,314 |
| urc_frontend_cpp 0.18.0 lib | 11.86 | 88.03 | 0.13 | 832 | 6,660 |
| urc_lowir_opt 0.18.0 lib | 3.95 | 11.44 | 0.35 | 334 | 1,006 |
| urc_codegen_native 0.18.0 lib | 3.84 | 14.18 | 0.27 | 350 | 1,022 |
| urc_driver 0.18.0 lib | 2.16 | 6.11 | 0.35 | 216 | 624 |
| urc 0.18.0 bin | 1.24 | 1.22 | 1.02 | 677 | 963 |
| cppgm 0.18.0 bin | 1.23 | 1.22 | 1.00 | 676 | 968 |
| urustc 0.18.0 bin | 1.12 | 1.15 | 0.97 | 731 | 651 |
| lowir2native 0.18.0 bin | 1.09 | 0.87 | 1.25 | 598 | 486 |
| lowiropt 0.18.0 bin | 1.06 | 0.81 | 1.30 | 569 | 467 |
| posttoken 0.18.0 bin | 1.02 | 0.80 | 1.29 | 574 | 456 |
| ppexpr 0.18.0 bin | 1.02 | 0.79 | 1.29 | 567 | 455 |
| all 28 shared units | 54.77 | 190.33 | 0.29 | 1,240 | 6,660 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.18.0 bin | 1.06 | 0.81 | 1.30 | 569 | 467 |
| ppexpr 0.18.0 bin | 1.02 | 0.79 | 1.29 | 567 | 455 |
| posttoken 0.18.0 bin | 1.02 | 0.80 | 1.29 | 574 | 456 |
| abimangle 0.18.0 bin | 1.01 | 0.80 | 1.25 | 568 | 461 |
| lowir 0.18.0 bin | 0.99 | 0.79 | 1.25 | 554 | 449 |
| lowir2native 0.18.0 bin | 1.09 | 0.87 | 1.25 | 598 | 486 |
| pptoken 0.18.0 bin | 0.99 | 0.79 | 1.25 | 572 | 454 |
| preproc 0.18.0 bin | 1.02 | 0.82 | 1.24 | 569 | 471 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 98.59 | 304.24 | 0.32 | 1,304 | 3,903 |
| urc_frontend_cpp 0.18.0 lib | 39.42 | 103.83 | 0.38 | 914 | 2,588 |
| urc_lowir_opt 0.18.0 lib | 24.90 | 74.64 | 0.33 | 350 | 1,146 |
| urc_codegen_native 0.18.0 lib | 23.32 | 62.34 | 0.37 | 377 | 1,140 |
| urc_driver 0.18.0 lib | 8.99 | 30.97 | 0.29 | 246 | 717 |
| urc_codegen_wasm 0.18.0 lib | 4.89 | 11.99 | 0.41 | 122 | 415 |
| urc_lowir 0.18.0 lib | 2.83 | 7.65 | 0.37 | 110 | 378 |
| urc_asm 0.18.0 lib | 1.18 | 2.47 | 0.48 | 74 | 278 |
| urc_machine 0.18.0 lib | 1.03 | 2.55 | 0.40 | 74 | 274 |
| urc_memory 0.18.0 lib | 0.77 | 2.44 | 0.32 | 107 | 407 |
| urc_backend 0.18.0 lib | 0.54 | 1.12 | 0.49 | 69 | 249 |
| urc_common 0.18.0 lib | 0.48 | 1.05 | 0.46 | 71 | 265 |
| all 28 shared units | 210.50 | 608.66 | 0.35 | 1,304 | 3,903 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.0 bin | 0.22 | 0.13 | 1.72 | 239 | 246 |
| lowir 0.18.0 bin | 0.23 | 0.15 | 1.49 | 237 | 238 |
| abimangle 0.18.0 bin | 0.22 | 0.16 | 1.43 | 240 | 240 |
| pptoken 0.18.0 bin | 0.22 | 0.15 | 1.41 | 239 | 238 |
| preproc 0.18.0 bin | 0.22 | 0.16 | 1.40 | 241 | 245 |
| posttoken 0.18.0 bin | 0.22 | 0.16 | 1.40 | 241 | 246 |
| lowiropt 0.18.0 bin | 0.23 | 0.16 | 1.40 | 244 | 246 |
| urc 0.18.0 bin | 0.27 | 0.20 | 1.37 | 271 | 238 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
