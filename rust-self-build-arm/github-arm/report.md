# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.60× |
| Compiling at `-O3` | 3.48× |
| CPU time of parallel builds at `-O0` | 6.25× |
| Elapsed time of parallel builds at `-O0` | 6.37× |
| CPU time of parallel builds at `-O3` | 3.82× |
| Elapsed time of parallel builds at `-O3` | 3.27× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.850× | 5.598× | -4.3% |
| Compiling at `-O3` | 3.473× | 3.476× | +0.1% |
| CPU time of parallel builds at `-O0` | 6.694× | 6.245× | -6.7% |
| Elapsed time of parallel builds at `-O0` | 6.650× | 6.367× | -4.3% |
| CPU time of parallel builds at `-O3` | 3.881× | 3.816× | -1.7% |
| Elapsed time of parallel builds at `-O3` | 3.352× | 3.269× | -2.5% |
| Generated code at `-O3` | 0.950× | 0.948× | -0.3% |
| Standard library, CPU s | 29.1 | 25.7 | -11.8% |
| Build at `-O0`, CPU s | 55.1 | 50.0 | -9.4% |
| Build at `-O3`, CPU s | 176.3 | 178.7 | +1.3% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 50.0 | 1.00× | 15.9 | 1.00× |
| rustc, 16 units | 282.7 | 5.66× | 102.4 | 6.46× |
| **rustc, 16 units and the parallel frontend** | **312.0** | **6.25×** | **101.0** | **6.37×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 178.7 | 1.00× | 55.0 | 1.00× |
| rustc, 16 units | 666.7 | 3.73× | 183.1 | 3.33× |
| **rustc, 16 units and the parallel frontend** | **681.8** | **3.82×** | **179.7** | **3.27×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 279.7 | 50.0 | 5.60× | 178.8 | 15.9 | 11.28× |
| `-O3` | 621.0 | 178.7 | 3.48× | 350.5 | 55.0 | 6.37× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 25.7 CPU s, 8.0 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 176.767 | 186.367 | 0.95× |
| 2 | 176.443 | 186.315 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 15.03 | 63.98 | 0.23 | 1,525 | 3,494 |
| urc_frontend_cpp 0.18.5 lib | 10.24 | 158.12 | 0.06 | 857 | 6,494 |
| urc_lowir_opt 0.18.5 lib | 3.65 | 15.09 | 0.24 | 423 | 1,082 |
| urc_codegen_native 0.18.5 lib | 3.48 | 13.34 | 0.26 | 410 | 1,062 |
| urc_driver 0.18.5 lib | 1.60 | 6.59 | 0.24 | 240 | 651 |
| urustc 0.18.5 bin | 1.03 | 1.36 | 0.75 | 1,020 | 710 |
| cppgm 0.18.5 bin | 1.00 | 1.63 | 0.61 | 886 | 1,033 |
| urc 0.18.5 bin | 0.98 | 1.64 | 0.60 | 892 | 1,027 |
| lowir2native 0.18.5 bin | 0.85 | 0.94 | 0.91 | 758 | 532 |
| lowiropt 0.18.5 bin | 0.75 | 0.86 | 0.87 | 711 | 494 |
| posttoken 0.18.5 bin | 0.74 | 0.82 | 0.90 | 683 | 490 |
| pptoken 0.18.5 bin | 0.73 | 0.83 | 0.88 | 685 | 491 |
| all 28 shared units | 46.26 | 279.69 | 0.17 | 1,525 | 6,494 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.5 bin | 0.85 | 0.94 | 0.91 | 758 | 532 |
| posttoken 0.18.5 bin | 0.74 | 0.82 | 0.90 | 683 | 490 |
| pptoken 0.18.5 bin | 0.73 | 0.83 | 0.88 | 685 | 491 |
| lowiropt 0.18.5 bin | 0.75 | 0.86 | 0.87 | 711 | 494 |
| preproc 0.18.5 bin | 0.72 | 0.89 | 0.81 | 699 | 494 |
| abimangle 0.18.5 bin | 0.70 | 0.87 | 0.81 | 688 | 490 |
| ppexpr 0.18.5 bin | 0.70 | 0.87 | 0.80 | 700 | 492 |
| lowir 0.18.5 bin | 0.71 | 0.90 | 0.79 | 665 | 488 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 84.23 | 333.26 | 0.25 | 1,401 | 4,811 |
| urc_frontend_cpp 0.18.5 lib | 29.66 | 98.66 | 0.30 | 928 | 2,561 |
| urc_lowir_opt 0.18.5 lib | 18.10 | 65.34 | 0.28 | 403 | 1,223 |
| urc_codegen_native 0.18.5 lib | 16.77 | 53.20 | 0.32 | 413 | 1,163 |
| urc_driver 0.18.5 lib | 9.41 | 27.71 | 0.34 | 283 | 745 |
| urc_codegen_wasm 0.18.5 lib | 3.67 | 10.81 | 0.34 | 136 | 440 |
| urc_lowir 0.18.5 lib | 2.00 | 6.67 | 0.30 | 114 | 360 |
| urc_asm 0.18.5 lib | 1.02 | 2.94 | 0.35 | 81 | 257 |
| urc_memory 0.18.5 lib | 0.70 | 2.80 | 0.25 | 110 | 394 |
| urc_machine 0.18.5 lib | 0.67 | 2.03 | 0.33 | 76 | 247 |
| urc_common 0.18.5 lib | 0.39 | 1.17 | 0.33 | 75 | 238 |
| urustc 0.18.5 bin | 0.34 | 0.40 | 0.84 | 321 | 239 |
| all 28 shared units | 169.65 | 608.65 | 0.28 | 1,401 | 4,811 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.5 bin | 0.16 | 0.13 | 1.22 | 245 | 235 |
| pptoken 0.18.5 bin | 0.16 | 0.13 | 1.22 | 246 | 213 |
| abimangle 0.18.5 bin | 0.16 | 0.13 | 1.22 | 248 | 215 |
| lowir 0.18.5 bin | 0.17 | 0.14 | 1.21 | 245 | 225 |
| preproc 0.18.5 bin | 0.16 | 0.14 | 1.20 | 250 | 204 |
| lowiropt 0.18.5 bin | 0.18 | 0.15 | 1.17 | 251 | 209 |
| posttoken 0.18.5 bin | 0.16 | 0.14 | 1.17 | 257 | 208 |
| lowir2native 0.18.5 bin | 0.20 | 0.17 | 1.15 | 264 | 204 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
