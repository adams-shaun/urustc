# Building urustc with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.67× |
| Elapsed time at `-O0`, rustc with 16 units | 3.56× |
| Compiling at `-O3` | 2.17× |
| Elapsed time at `-O3`, rustc with 16 units | 2.87× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.679× | 2.668× | -0.4% |
| Elapsed time at `-O0`, rustc with 16 units | 3.642× | 3.565× | -2.1% |
| Compiling at `-O3` | 2.414× | 2.170× | -10.1% |
| Elapsed time at `-O3`, rustc with 16 units | 3.040× | 2.867× | -5.7% |
| Generated code at `-O3` | 0.985× | 1.023× | +3.9% |
| Standard library, CPU s | 44.1 | 45.8 | +3.8% |
| Build at `-O0`, CPU s | 85.0 | 91.6 | +7.8% |
| Build at `-O3`, CPU s | 280.0 | 332.4 | +18.7% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 244.4 | 91.6 | 2.67× | 135.2 | 27.8 | 4.86× |
| `-O3` | 721.4 | 332.4 | 2.17× | 363.2 | 91.0 | 3.99× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 293.6 | 99.1 | 27.8 | 3.56× |
| `-O3` | 953.1 | 260.9 | 91.0 | 2.87× |

urustc also builds its standard library once per installation: 45.8 CPU s, 14.2 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 331.158 | 322.420 | 1.03× |
| 2 | 329.963 | 324.010 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.011. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 23.09 | 62.76 | 0.37 | 1,315 | 3,496 |
| urc_frontend_cpp 0.18.3 lib | 14.34 | 112.74 | 0.13 | 836 | 6,659 |
| urc_codegen_native 0.18.3 lib | 6.77 | 19.17 | 0.35 | 376 | 1,091 |
| urc_lowir_opt 0.18.3 lib | 5.67 | 15.29 | 0.37 | 385 | 1,099 |
| urc_driver 0.18.3 lib | 2.22 | 8.67 | 0.26 | 235 | 660 |
| urc_codegen_wasm 0.18.3 lib | 1.66 | 4.05 | 0.41 | 127 | 419 |
| urc 0.18.3 bin | 1.45 | 1.70 | 0.85 | 730 | 1,003 |
| urustc 0.18.3 bin | 1.38 | 1.54 | 0.90 | 816 | 692 |
| cppgm 0.18.3 bin | 1.38 | 1.68 | 0.82 | 735 | 1,013 |
| lowir2native 0.18.3 bin | 1.29 | 1.23 | 1.04 | 661 | 536 |
| lowiropt 0.18.3 bin | 1.22 | 1.13 | 1.08 | 629 | 515 |
| posttoken 0.18.3 bin | 1.20 | 0.99 | 1.21 | 626 | 496 |
| all 28 shared units | 71.76 | 244.99 | 0.29 | 1,315 | 6,659 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.3 bin | 1.20 | 0.99 | 1.21 | 626 | 496 |
| pptoken 0.18.3 bin | 1.20 | 1.07 | 1.12 | 617 | 507 |
| abimangle 0.18.3 bin | 1.18 | 1.05 | 1.12 | 621 | 508 |
| preproc 0.18.3 bin | 1.19 | 1.08 | 1.10 | 630 | 520 |
| lowir 0.18.3 bin | 1.19 | 1.09 | 1.09 | 614 | 488 |
| lowiropt 0.18.3 bin | 1.22 | 1.13 | 1.08 | 629 | 515 |
| ppexpr 0.18.3 bin | 1.19 | 1.10 | 1.08 | 619 | 506 |
| cargo_urc 0.18.3 bin | 1.18 | 1.09 | 1.08 | 629 | 500 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 128.22 | 352.04 | 0.36 | 1,370 | 4,116 |
| urc_frontend_cpp 0.18.3 lib | 47.58 | 125.42 | 0.38 | 916 | 2,595 |
| urc_codegen_native 0.18.3 lib | 33.00 | 79.06 | 0.42 | 407 | 1,199 |
| urc_lowir_opt 0.18.3 lib | 32.90 | 92.75 | 0.35 | 398 | 1,255 |
| urc_driver 0.18.3 lib | 20.25 | 28.84 | 0.70 | 281 | 770 |
| urc_codegen_wasm 0.18.3 lib | 7.22 | 16.43 | 0.44 | 136 | 445 |
| urc_lowir 0.18.3 lib | 3.43 | 8.89 | 0.39 | 116 | 382 |
| urc_asm 0.18.3 lib | 1.50 | 3.15 | 0.47 | 82 | 284 |
| urc_machine 0.18.3 lib | 1.37 | 3.14 | 0.44 | 80 | 275 |
| urc_memory 0.18.3 lib | 0.98 | 2.80 | 0.35 | 110 | 407 |
| urc_backend 0.18.3 lib | 0.68 | 1.34 | 0.51 | 74 | 250 |
| urc_common 0.18.3 lib | 0.56 | 1.25 | 0.45 | 77 | 269 |
| all 28 shared units | 282.42 | 719.35 | 0.39 | 1,370 | 4,116 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cargo_urc 0.18.3 bin | 0.32 | 0.17 | 1.82 | 256 | 238 |
| pptoken 0.18.3 bin | 0.29 | 0.19 | 1.53 | 255 | 248 |
| posttoken 0.18.3 bin | 0.30 | 0.20 | 1.50 | 257 | 240 |
| abimangle 0.18.3 bin | 0.29 | 0.19 | 1.49 | 257 | 249 |
| ppexpr 0.18.3 bin | 0.29 | 0.20 | 1.48 | 255 | 248 |
| lowir 0.18.3 bin | 0.29 | 0.20 | 1.46 | 255 | 247 |
| preproc 0.18.3 bin | 0.29 | 0.20 | 1.43 | 257 | 248 |
| lowiropt 0.18.3 bin | 0.31 | 0.22 | 1.39 | 261 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
