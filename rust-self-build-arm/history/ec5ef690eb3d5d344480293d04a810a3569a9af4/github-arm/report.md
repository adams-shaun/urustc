# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.46× |
| Elapsed time at `-O0`, rustc with 16 units | 6.00× |
| Compiling at `-O3` | 3.43× |
| Elapsed time at `-O3`, rustc with 16 units | 3.30× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.579× | 5.462× | -2.1% |
| Elapsed time at `-O0`, rustc with 16 units | 6.223× | 5.995× | -3.7% |
| Compiling at `-O3` | 3.617× | 3.433× | -5.1% |
| Elapsed time at `-O3`, rustc with 16 units | 3.511× | 3.299× | -6.0% |
| Generated code at `-O3` | 0.919× | 0.950× | +3.4% |
| Standard library, CPU s | 24.6 | 24.5 | -0.4% |
| Build at `-O0`, CPU s | 51.4 | 50.9 | -1.1% |
| Build at `-O3`, CPU s | 177.5 | 179.5 | +1.1% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 277.9 | 50.9 | 5.46× | 179.9 | 16.3 | 11.03× |
| `-O3` | 616.0 | 179.5 | 3.43× | 345.6 | 55.2 | 6.27× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 275.5 | 97.8 | 16.3 | 6.00× |
| `-O3` | 654.7 | 182.0 | 55.2 | 3.30× |

urustc also builds its standard library once per installation: 24.5 CPU s, 7.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 185.397 | 196.379 | 0.94× |
| 2 | 186.809 | 195.240 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 14.55 | 63.59 | 0.23 | 1,526 | 3,492 |
| urc_frontend_cpp 0.18.3 lib | 9.54 | 151.20 | 0.06 | 856 | 6,500 |
| urc_lowir_opt 0.18.3 lib | 3.65 | 14.33 | 0.25 | 425 | 1,079 |
| urc_codegen_native 0.18.3 lib | 3.41 | 13.27 | 0.26 | 411 | 1,064 |
| urc_driver 0.18.3 lib | 1.48 | 6.41 | 0.23 | 241 | 658 |
| urustc 0.18.3 bin | 0.99 | 1.29 | 0.76 | 1,034 | 747 |
| cppgm 0.18.3 bin | 0.96 | 1.60 | 0.60 | 887 | 1,034 |
| urc 0.18.3 bin | 0.93 | 1.48 | 0.63 | 893 | 1,037 |
| lowir2native 0.18.3 bin | 0.80 | 0.97 | 0.82 | 761 | 531 |
| lowiropt 0.18.3 bin | 0.72 | 0.89 | 0.81 | 702 | 490 |
| urc_codegen_wasm 0.18.3 lib | 0.68 | 2.88 | 0.24 | 130 | 392 |
| preproc 0.18.3 bin | 0.67 | 0.85 | 0.79 | 746 | 498 |
| all 28 shared units | 44.23 | 270.42 | 0.16 | 1,526 | 6,500 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.3 bin | 0.67 | 0.74 | 0.90 | 688 | 489 |
| abimangle 0.18.3 bin | 0.65 | 0.76 | 0.86 | 686 | 488 |
| lowir 0.18.3 bin | 0.66 | 0.78 | 0.85 | 663 | 486 |
| ppexpr 0.18.3 bin | 0.66 | 0.79 | 0.83 | 689 | 483 |
| lowir2native 0.18.3 bin | 0.80 | 0.97 | 0.82 | 761 | 531 |
| cargo_urc 0.18.3 bin | 0.65 | 0.81 | 0.81 | 692 | 480 |
| lowiropt 0.18.3 bin | 0.72 | 0.89 | 0.81 | 702 | 490 |
| preproc 0.18.3 bin | 0.67 | 0.85 | 0.79 | 746 | 498 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 86.70 | 352.96 | 0.25 | 1,406 | 4,812 |
| urc_frontend_cpp 0.18.3 lib | 30.22 | 104.25 | 0.29 | 931 | 2,559 |
| urc_lowir_opt 0.18.3 lib | 18.28 | 69.16 | 0.26 | 408 | 1,224 |
| urc_codegen_native 0.18.3 lib | 16.79 | 55.96 | 0.30 | 411 | 1,164 |
| urc_driver 0.18.3 lib | 9.67 | 29.14 | 0.33 | 285 | 746 |
| urc_codegen_wasm 0.18.3 lib | 3.72 | 11.48 | 0.32 | 135 | 441 |
| urc_lowir 0.18.3 lib | 2.03 | 6.91 | 0.29 | 113 | 361 |
| urc_asm 0.18.3 lib | 0.99 | 2.96 | 0.33 | 79 | 254 |
| urc_memory 0.18.3 lib | 0.74 | 2.87 | 0.26 | 110 | 395 |
| urc_machine 0.18.3 lib | 0.67 | 2.10 | 0.32 | 77 | 244 |
| urc_common 0.18.3 lib | 0.39 | 1.24 | 0.31 | 75 | 239 |
| urustc 0.18.3 bin | 0.36 | 0.42 | 0.85 | 319 | 243 |
| all 28 shared units | 173.38 | 643.25 | 0.27 | 1,406 | 4,812 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.18.3 bin | 0.17 | 0.14 | 1.23 | 245 | 210 |
| pptoken 0.18.3 bin | 0.17 | 0.14 | 1.22 | 245 | 212 |
| posttoken 0.18.3 bin | 0.17 | 0.14 | 1.21 | 248 | 208 |
| abimangle 0.18.3 bin | 0.17 | 0.14 | 1.20 | 247 | 212 |
| lowir 0.18.3 bin | 0.17 | 0.14 | 1.19 | 246 | 252 |
| ppexpr 0.18.3 bin | 0.17 | 0.14 | 1.18 | 245 | 214 |
| lowiropt 0.18.3 bin | 0.18 | 0.16 | 1.18 | 248 | 213 |
| lowir2native 0.18.3 bin | 0.20 | 0.18 | 1.16 | 263 | 210 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
