# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.58× |
| Elapsed time at `-O0`, rustc with 16 units | 6.22× |
| Compiling at `-O3` | 3.62× |
| Elapsed time at `-O3`, rustc with 16 units | 3.51× |
| Generated code at `-O3` | 0.92× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.832× | 5.579× | -4.3% |
| Elapsed time at `-O0`, rustc with 16 units | 6.234× | 6.223× | -0.2% |
| Compiling at `-O3` | 3.731× | 3.617× | -3.1% |
| Elapsed time at `-O3`, rustc with 16 units | 3.596× | 3.511× | -2.4% |
| Generated code at `-O3` | 0.928× | 0.919× | -0.9% |
| Standard library, CPU s | 25.3 | 24.6 | -2.8% |
| Build at `-O0`, CPU s | 51.5 | 51.4 | -0.1% |
| Build at `-O3`, CPU s | 173.0 | 177.5 | +2.6% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 287.0 | 51.4 | 5.58× | 183.8 | 16.6 | 11.08× |
| `-O3` | 642.1 | 177.5 | 3.62× | 364.1 | 52.7 | 6.91× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 288.1 | 103.3 | 16.6 | 6.22× |
| `-O3` | 680.0 | 184.9 | 52.7 | 3.51× |

urustc also builds its standard library once per installation: 24.6 CPU s, 7.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 177.159 | 191.760 | 0.92× |
| 2 | 173.604 | 189.716 | 0.92× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 15.07 | 67.40 | 0.22 | 1,518 | 3,483 |
| urc_frontend_cpp 0.18.3 lib | 10.31 | 168.52 | 0.06 | 856 | 6,495 |
| urc_lowir_opt 0.18.3 lib | 3.74 | 15.18 | 0.25 | 414 | 1,067 |
| urc_codegen_native 0.18.3 lib | 3.34 | 13.51 | 0.25 | 399 | 1,027 |
| urc_driver 0.18.3 lib | 1.46 | 6.08 | 0.24 | 230 | 611 |
| urc 0.18.3 bin | 1.01 | 1.61 | 0.63 | 874 | 1,026 |
| urustc 0.18.3 bin | 1.01 | 1.35 | 0.75 | 1,000 | 733 |
| cppgm 0.18.3 bin | 0.97 | 1.53 | 0.64 | 881 | 1,029 |
| lowir2native 0.18.3 bin | 0.81 | 1.03 | 0.79 | 746 | 515 |
| lowiropt 0.18.3 bin | 0.77 | 0.94 | 0.81 | 695 | 481 |
| urc_codegen_wasm 0.18.3 lib | 0.71 | 2.81 | 0.25 | 128 | 396 |
| pptoken 0.18.3 bin | 0.71 | 0.82 | 0.86 | 678 | 485 |
| all 28 shared units | 46.04 | 293.44 | 0.16 | 1,518 | 6,495 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.3 bin | 0.71 | 0.82 | 0.86 | 678 | 485 |
| lowiropt 0.18.3 bin | 0.77 | 0.94 | 0.81 | 695 | 481 |
| lowir 0.18.3 bin | 0.69 | 0.85 | 0.81 | 657 | 469 |
| abimangle 0.18.3 bin | 0.70 | 0.88 | 0.79 | 680 | 483 |
| lowir2native 0.18.3 bin | 0.81 | 1.03 | 0.79 | 746 | 515 |
| posttoken 0.18.3 bin | 0.69 | 0.88 | 0.78 | 678 | 486 |
| ppexpr 0.18.3 bin | 0.70 | 0.90 | 0.78 | 685 | 480 |
| preproc 0.18.3 bin | 0.69 | 0.89 | 0.77 | 691 | 488 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 85.59 | 362.23 | 0.24 | 1,423 | 4,799 |
| urc_frontend_cpp 0.18.3 lib | 30.08 | 105.88 | 0.28 | 931 | 2,559 |
| urc_lowir_opt 0.18.3 lib | 17.74 | 66.85 | 0.27 | 400 | 1,208 |
| urc_codegen_native 0.18.3 lib | 15.67 | 52.42 | 0.30 | 398 | 1,131 |
| urc_driver 0.18.3 lib | 8.61 | 25.91 | 0.33 | 259 | 712 |
| urc_codegen_wasm 0.18.3 lib | 3.64 | 10.83 | 0.34 | 134 | 439 |
| urc_lowir 0.18.3 lib | 1.97 | 7.02 | 0.28 | 113 | 360 |
| urc_asm 0.18.3 lib | 0.97 | 3.00 | 0.32 | 77 | 254 |
| urc_memory 0.18.3 lib | 0.74 | 2.96 | 0.25 | 109 | 395 |
| urc_machine 0.18.3 lib | 0.65 | 2.07 | 0.31 | 75 | 244 |
| urc_common 0.18.3 lib | 0.39 | 1.22 | 0.32 | 74 | 238 |
| urustc 0.18.3 bin | 0.34 | 0.43 | 0.81 | 313 | 242 |
| all 28 shared units | 169.13 | 644.54 | 0.26 | 1,423 | 4,799 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.3 bin | 0.16 | 0.14 | 1.19 | 244 | 215 |
| ppexpr 0.18.3 bin | 0.17 | 0.14 | 1.18 | 244 | 213 |
| pptoken 0.18.3 bin | 0.16 | 0.14 | 1.18 | 244 | 213 |
| lowiropt 0.18.3 bin | 0.18 | 0.16 | 1.18 | 251 | 213 |
| preproc 0.18.3 bin | 0.17 | 0.14 | 1.16 | 247 | 208 |
| posttoken 0.18.3 bin | 0.16 | 0.14 | 1.13 | 246 | 213 |
| lowir 0.18.3 bin | 0.16 | 0.14 | 1.13 | 243 | 214 |
| cppgm 0.18.3 bin | 0.23 | 0.21 | 1.09 | 275 | 213 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
