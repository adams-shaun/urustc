# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.83× |
| Elapsed time at `-O0`, rustc with 16 units | 6.23× |
| Compiling at `-O3` | 3.73× |
| Elapsed time at `-O3`, rustc with 16 units | 3.60× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.749× | 5.832× | +1.4% |
| Elapsed time at `-O0`, rustc with 16 units | 6.537× | 6.234× | -4.6% |
| Compiling at `-O3` | 3.787× | 3.731× | -1.5% |
| Elapsed time at `-O3`, rustc with 16 units | 3.720× | 3.596× | -3.3% |
| Generated code at `-O3` | 0.929× | 0.928× | -0.2% |
| Standard library, CPU s | 25.4 | 25.3 | -0.2% |
| Build at `-O0`, CPU s | 49.1 | 51.5 | +5.0% |
| Build at `-O3`, CPU s | 169.2 | 173.0 | +2.2% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 300.4 | 51.5 | 5.83× | 198.1 | 16.8 | 11.78× |
| `-O3` | 645.4 | 173.0 | 3.73× | 368.6 | 52.2 | 7.06× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 292.9 | 104.8 | 16.8 | 6.23× |
| `-O3` | 679.3 | 187.6 | 52.2 | 3.60× |

urustc also builds its standard library once per installation: 25.3 CPU s, 8.4 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 172.186 | 185.604 | 0.93× |
| 2 | 173.840 | 187.429 | 0.93× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.994. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.2 lib | 15.04 | 62.91 | 0.24 | 1,502 | 3,462 |
| urc_frontend_cpp 0.18.2 lib | 10.03 | 166.56 | 0.06 | 858 | 6,483 |
| urc_lowir_opt 0.18.2 lib | 3.56 | 14.25 | 0.25 | 406 | 1,048 |
| urc_codegen_native 0.18.2 lib | 3.30 | 12.68 | 0.26 | 388 | 1,012 |
| urc_driver 0.18.2 lib | 1.43 | 6.18 | 0.23 | 234 | 621 |
| urustc 0.18.2 bin | 0.98 | 1.29 | 0.76 | 995 | 688 |
| cppgm 0.18.2 bin | 0.97 | 1.51 | 0.64 | 866 | 1,019 |
| urc 0.18.2 bin | 0.96 | 1.60 | 0.60 | 867 | 1,021 |
| lowir2native 0.18.2 bin | 0.82 | 0.93 | 0.88 | 739 | 518 |
| lowiropt 0.18.2 bin | 0.75 | 0.83 | 0.89 | 690 | 483 |
| ppexpr 0.18.2 bin | 0.68 | 0.84 | 0.80 | 677 | 471 |
| preproc 0.18.2 bin | 0.68 | 0.87 | 0.78 | 685 | 469 |
| all 28 shared units | 45.04 | 284.28 | 0.16 | 1,502 | 6,483 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.18.2 bin | 0.75 | 0.83 | 0.89 | 690 | 483 |
| lowir2native 0.18.2 bin | 0.82 | 0.93 | 0.88 | 739 | 518 |
| lowir 0.18.2 bin | 0.67 | 0.80 | 0.85 | 647 | 477 |
| ppexpr 0.18.2 bin | 0.68 | 0.84 | 0.80 | 677 | 471 |
| abimangle 0.18.2 bin | 0.67 | 0.84 | 0.79 | 722 | 476 |
| pptoken 0.18.2 bin | 0.67 | 0.84 | 0.79 | 669 | 477 |
| cargo_urc 0.18.2 bin | 0.63 | 0.81 | 0.78 | 681 | 483 |
| preproc 0.18.2 bin | 0.68 | 0.87 | 0.78 | 685 | 469 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.2 lib | 81.04 | 361.17 | 0.22 | 1,410 | 4,758 |
| urc_frontend_cpp 0.18.2 lib | 29.46 | 107.97 | 0.27 | 929 | 2,561 |
| urc_lowir_opt 0.18.2 lib | 17.20 | 67.19 | 0.26 | 395 | 1,185 |
| urc_codegen_native 0.18.2 lib | 14.89 | 53.38 | 0.28 | 390 | 1,113 |
| urc_driver 0.18.2 lib | 7.50 | 26.41 | 0.28 | 254 | 713 |
| urc_codegen_wasm 0.18.2 lib | 3.13 | 10.00 | 0.31 | 126 | 394 |
| urc_lowir 0.18.2 lib | 1.91 | 7.07 | 0.27 | 117 | 357 |
| urc_asm 0.18.2 lib | 0.97 | 3.10 | 0.31 | 76 | 254 |
| urc_memory 0.18.2 lib | 0.76 | 2.91 | 0.26 | 109 | 395 |
| urc_machine 0.18.2 lib | 0.63 | 2.03 | 0.31 | 75 | 289 |
| urc_common 0.18.2 lib | 0.38 | 1.21 | 0.31 | 73 | 235 |
| urustc 0.18.2 bin | 0.36 | 0.41 | 0.88 | 311 | 240 |
| all 28 shared units | 161.01 | 646.72 | 0.25 | 1,410 | 4,758 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.2 bin | 0.17 | 0.14 | 1.19 | 242 | 213 |
| abimangle 0.18.2 bin | 0.16 | 0.14 | 1.19 | 246 | 215 |
| lowiropt 0.18.2 bin | 0.18 | 0.16 | 1.18 | 247 | 213 |
| lowir 0.18.2 bin | 0.16 | 0.14 | 1.18 | 240 | 213 |
| pptoken 0.18.2 bin | 0.16 | 0.14 | 1.16 | 242 | 213 |
| posttoken 0.18.2 bin | 0.17 | 0.15 | 1.16 | 287 | 210 |
| preproc 0.18.2 bin | 0.17 | 0.14 | 1.15 | 244 | 214 |
| lowir2native 0.18.2 bin | 0.20 | 0.17 | 1.15 | 255 | 212 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
