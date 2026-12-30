# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.10× |
| Elapsed time at `-O0`, rustc with 16 units | 5.56× |
| Compiling at `-O3` | 3.23× |
| Elapsed time at `-O3`, rustc with 16 units | 3.00× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 181.2 | 35.5 | 5.10× | 119.3 | 11.7 | 10.23× |
| `-O3` | 422.5 | 130.7 | 3.23× | 238.0 | 40.6 | 5.86× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 182.6 | 64.8 | 11.7 | 5.56× |
| `-O3` | 443.9 | 121.8 | 40.6 | 3.00× |

urustc also builds its standard library once per installation: 17.9 CPU s, 5.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 132.070 | 138.141 | 0.96× |
| 2 | 131.208 | 137.738 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.001. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 10.13 | 37.68 | 0.27 | 1,523 | 3,538 |
| urc_frontend_cpp 0.18.3 lib | 6.72 | 102.96 | 0.07 | 858 | 6,498 |
| urc_lowir_opt 0.18.3 lib | 2.50 | 8.93 | 0.28 | 422 | 1,081 |
| urc_codegen_native 0.18.3 lib | 2.37 | 8.28 | 0.29 | 410 | 1,084 |
| urc_driver 0.18.3 lib | 1.06 | 3.86 | 0.27 | 242 | 660 |
| cppgm 0.18.3 bin | 0.82 | 1.25 | 0.66 | 885 | 1,035 |
| urustc 0.18.3 bin | 0.78 | 1.00 | 0.78 | 1,022 | 701 |
| urc 0.18.3 bin | 0.77 | 1.21 | 0.64 | 891 | 1,035 |
| lowir2native 0.18.3 bin | 0.67 | 0.76 | 0.88 | 764 | 533 |
| lowiropt 0.18.3 bin | 0.60 | 0.62 | 0.96 | 702 | 495 |
| preproc 0.18.3 bin | 0.57 | 0.68 | 0.83 | 709 | 486 |
| ppexpr 0.18.3 bin | 0.57 | 0.63 | 0.90 | 688 | 481 |
| all 28 shared units | 32.17 | 176.82 | 0.18 | 1,523 | 6,498 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowiropt 0.18.3 bin | 0.60 | 0.62 | 0.96 | 702 | 495 |
| pptoken 0.18.3 bin | 0.54 | 0.57 | 0.95 | 682 | 488 |
| abimangle 0.18.3 bin | 0.56 | 0.61 | 0.92 | 684 | 480 |
| lowir 0.18.3 bin | 0.56 | 0.61 | 0.92 | 664 | 478 |
| posttoken 0.18.3 bin | 0.55 | 0.61 | 0.91 | 682 | 485 |
| ppexpr 0.18.3 bin | 0.57 | 0.63 | 0.90 | 688 | 481 |
| lowir2native 0.18.3 bin | 0.67 | 0.76 | 0.88 | 764 | 533 |
| cargo_urc 0.18.3 bin | 0.53 | 0.63 | 0.84 | 695 | 482 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 61.97 | 231.40 | 0.27 | 1,403 | 4,855 |
| urc_frontend_cpp 0.18.3 lib | 21.90 | 64.95 | 0.34 | 934 | 2,577 |
| urc_lowir_opt 0.18.3 lib | 13.82 | 45.11 | 0.31 | 406 | 1,224 |
| urc_codegen_native 0.18.3 lib | 12.58 | 36.43 | 0.35 | 407 | 1,165 |
| urc_driver 0.18.3 lib | 6.73 | 18.03 | 0.37 | 284 | 745 |
| urc_codegen_wasm 0.18.3 lib | 2.74 | 7.28 | 0.38 | 135 | 477 |
| urc_lowir 0.18.3 lib | 1.51 | 4.62 | 0.33 | 115 | 373 |
| urc_asm 0.18.3 lib | 0.76 | 1.99 | 0.38 | 81 | 254 |
| urc_memory 0.18.3 lib | 0.51 | 1.68 | 0.30 | 110 | 397 |
| urc_machine 0.18.3 lib | 0.50 | 1.41 | 0.36 | 77 | 247 |
| urc_common 0.18.3 lib | 0.29 | 0.80 | 0.36 | 76 | 239 |
| urustc 0.18.3 bin | 0.27 | 0.29 | 0.95 | 320 | 237 |
| all 28 shared units | 125.72 | 416.52 | 0.30 | 1,403 | 4,855 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.3 bin | 0.13 | 0.10 | 1.33 | 244 | 214 |
| posttoken 0.18.3 bin | 0.13 | 0.10 | 1.33 | 245 | 212 |
| abimangle 0.18.3 bin | 0.13 | 0.10 | 1.29 | 246 | 256 |
| ppexpr 0.18.3 bin | 0.13 | 0.10 | 1.29 | 249 | 212 |
| preproc 0.18.3 bin | 0.13 | 0.10 | 1.29 | 249 | 214 |
| lowiropt 0.18.3 bin | 0.14 | 0.11 | 1.26 | 251 | 203 |
| lowir 0.18.3 bin | 0.13 | 0.10 | 1.25 | 243 | 254 |
| lowir2native 0.18.3 bin | 0.16 | 0.13 | 1.22 | 261 | 215 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
