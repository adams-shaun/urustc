# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.85× |
| Compiling at `-O3` | 3.47× |
| CPU time of parallel builds at `-O0` | 6.69× |
| Elapsed time of parallel builds at `-O0` | 6.65× |
| CPU time of parallel builds at `-O3` | 3.88× |
| Elapsed time of parallel builds at `-O3` | 3.35× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.781× | 5.850× | +1.2% |
| Compiling at `-O3` | 3.601× | 3.473× | -3.6% |
| CPU time of parallel builds at `-O0` | 6.272× | 6.694× | +6.7% |
| Elapsed time of parallel builds at `-O0` | 5.776× | 6.650× | +15.1% |
| CPU time of parallel builds at `-O3` | 3.990× | 3.881× | -2.7% |
| Elapsed time of parallel builds at `-O3` | 3.436× | 3.352× | -2.4% |
| Generated code at `-O3` | 0.952× | 0.950× | -0.1% |
| Standard library, CPU s | 26.3 | 29.1 | +10.9% |
| Build at `-O0`, CPU s | 54.4 | 55.1 | +1.4% |
| Build at `-O3`, CPU s | 185.7 | 176.3 | -5.1% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 55.1 | 1.00× | 17.5 | 1.00× |
| rustc, 16 units | 338.1 | 6.13× | 121.7 | 6.94× |
| **rustc, 16 units and the parallel frontend** | **369.1** | **6.69×** | **116.6** | **6.65×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 176.3 | 1.00× | 53.8 | 1.00× |
| rustc, 16 units | 660.8 | 3.75× | 182.1 | 3.38× |
| **rustc, 16 units and the parallel frontend** | **684.3** | **3.88×** | **180.4** | **3.35×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 322.6 | 55.1 | 5.85× | 210.2 | 17.5 | 11.99× |
| `-O3` | 612.2 | 176.3 | 3.47× | 343.5 | 53.8 | 6.38× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 29.1 CPU s, 9.0 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 185.121 | 195.930 | 0.94× |
| 2 | 182.131 | 190.486 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 16.20 | 67.94 | 0.24 | 1,531 | 3,494 |
| urc_frontend_cpp 0.18.5 lib | 10.70 | 174.51 | 0.06 | 857 | 6,493 |
| urc_lowir_opt 0.18.5 lib | 3.97 | 15.64 | 0.25 | 423 | 1,081 |
| urc_codegen_native 0.18.5 lib | 3.73 | 14.36 | 0.26 | 411 | 1,064 |
| urc_driver 0.18.5 lib | 1.61 | 6.80 | 0.24 | 245 | 650 |
| urc 0.18.5 bin | 1.08 | 1.57 | 0.69 | 893 | 1,034 |
| urustc 0.18.5 bin | 1.08 | 1.36 | 0.79 | 1,071 | 708 |
| cppgm 0.18.5 bin | 1.03 | 1.60 | 0.65 | 888 | 1,033 |
| lowir2native 0.18.5 bin | 0.92 | 1.02 | 0.90 | 763 | 532 |
| lowiropt 0.18.5 bin | 0.85 | 0.93 | 0.91 | 702 | 492 |
| preproc 0.18.5 bin | 0.80 | 0.90 | 0.89 | 703 | 492 |
| posttoken 0.18.5 bin | 0.79 | 0.93 | 0.85 | 683 | 485 |
| all 28 shared units | 49.54 | 302.25 | 0.16 | 1,531 | 6,493 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.5 bin | 0.78 | 0.82 | 0.96 | 686 | 487 |
| cargo_urc 0.18.5 bin | 0.78 | 0.82 | 0.95 | 694 | 490 |
| pptoken 0.18.5 bin | 0.78 | 0.83 | 0.93 | 685 | 493 |
| lowiropt 0.18.5 bin | 0.85 | 0.93 | 0.91 | 702 | 492 |
| lowir2native 0.18.5 bin | 0.92 | 1.02 | 0.90 | 763 | 532 |
| lowir 0.18.5 bin | 0.78 | 0.88 | 0.89 | 663 | 487 |
| preproc 0.18.5 bin | 0.80 | 0.90 | 0.89 | 703 | 492 |
| ppexpr 0.18.5 bin | 0.79 | 0.89 | 0.89 | 686 | 480 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 86.16 | 357.91 | 0.24 | 1,399 | 4,811 |
| urc_frontend_cpp 0.18.5 lib | 31.08 | 105.84 | 0.29 | 929 | 2,563 |
| urc_lowir_opt 0.18.5 lib | 18.53 | 67.52 | 0.27 | 402 | 1,241 |
| urc_codegen_native 0.18.5 lib | 17.26 | 56.02 | 0.31 | 415 | 1,163 |
| urc_driver 0.18.5 lib | 9.63 | 29.40 | 0.33 | 279 | 745 |
| urc_codegen_wasm 0.18.5 lib | 3.78 | 11.69 | 0.32 | 134 | 418 |
| urc_lowir 0.18.5 lib | 2.05 | 6.94 | 0.30 | 116 | 357 |
| urc_asm 0.18.5 lib | 1.04 | 3.05 | 0.34 | 81 | 269 |
| urc_memory 0.18.5 lib | 0.71 | 2.85 | 0.25 | 112 | 394 |
| urc_machine 0.18.5 lib | 0.66 | 2.09 | 0.32 | 76 | 247 |
| urc_common 0.18.5 lib | 0.38 | 1.24 | 0.30 | 76 | 240 |
| urustc 0.18.5 bin | 0.36 | 0.42 | 0.86 | 321 | 258 |
| all 28 shared units | 174.50 | 648.79 | 0.27 | 1,399 | 4,811 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.18.5 bin | 0.18 | 0.14 | 1.26 | 243 | 213 |
| pptoken 0.18.5 bin | 0.17 | 0.14 | 1.25 | 247 | 209 |
| posttoken 0.18.5 bin | 0.17 | 0.14 | 1.25 | 246 | 208 |
| lowiropt 0.18.5 bin | 0.19 | 0.15 | 1.22 | 252 | 208 |
| ppexpr 0.18.5 bin | 0.17 | 0.14 | 1.21 | 246 | 212 |
| lowir2native 0.18.5 bin | 0.21 | 0.18 | 1.21 | 263 | 231 |
| cppgm 0.18.5 bin | 0.24 | 0.20 | 1.20 | 279 | 213 |
| abimangle 0.18.5 bin | 0.17 | 0.14 | 1.19 | 248 | 215 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
