# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.78× |
| Compiling at `-O3` | 3.60× |
| CPU time of parallel builds at `-O0` | 6.27× |
| Elapsed time of parallel builds at `-O0` | 5.78× |
| CPU time of parallel builds at `-O3` | 3.99× |
| Elapsed time of parallel builds at `-O3` | 3.44× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.576× | 5.781× | +3.7% |
| Compiling at `-O3` | 3.490× | 3.601× | +3.2% |
| Generated code at `-O3` | 0.950× | 0.952× | +0.1% |
| Standard library, CPU s | 25.9 | 26.3 | +1.3% |
| Build at `-O0`, CPU s | 51.8 | 54.4 | +4.9% |
| Build at `-O3`, CPU s | 181.4 | 185.7 | +2.4% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 54.4 | 1.00× | 17.2 | 1.00× |
| rustc, 16 units | 310.8 | 5.72× | 111.1 | 6.44× |
| **rustc, 16 units and the parallel frontend** | **340.9** | **6.27×** | **99.6** | **5.78×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 185.7 | 1.00× | 57.0 | 1.00× |
| rustc, 16 units | 713.6 | 3.84× | 197.5 | 3.47× |
| **rustc, 16 units and the parallel frontend** | **741.1** | **3.99×** | **195.7** | **3.44×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 314.2 | 54.4 | 5.78× | 202.1 | 17.2 | 11.72× |
| `-O3` | 668.8 | 185.7 | 3.60× | 375.3 | 57.0 | 6.59× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 26.3 CPU s, 8.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 186.320 | 195.856 | 0.95× |
| 2 | 185.914 | 195.311 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 16.40 | 72.25 | 0.23 | 1,524 | 3,493 |
| urc_frontend_cpp 0.18.5 lib | 11.09 | 184.04 | 0.06 | 859 | 6,492 |
| urc_lowir_opt 0.18.5 lib | 3.89 | 16.38 | 0.24 | 422 | 1,079 |
| urc_codegen_native 0.18.5 lib | 3.75 | 15.14 | 0.25 | 412 | 1,063 |
| urc_driver 0.18.5 lib | 1.69 | 7.11 | 0.24 | 240 | 650 |
| urustc 0.18.5 bin | 1.07 | 1.39 | 0.77 | 1,028 | 713 |
| urc 0.18.5 bin | 1.05 | 1.66 | 0.63 | 895 | 1,034 |
| cppgm 0.18.5 bin | 1.04 | 1.75 | 0.60 | 891 | 1,028 |
| lowir2native 0.18.5 bin | 0.90 | 1.09 | 0.82 | 811 | 516 |
| urc_codegen_wasm 0.18.5 lib | 0.77 | 3.17 | 0.24 | 130 | 399 |
| lowir 0.18.5 bin | 0.76 | 0.84 | 0.91 | 662 | 479 |
| pptoken 0.18.5 bin | 0.76 | 0.95 | 0.80 | 687 | 490 |
| all 28 shared units | 49.76 | 318.92 | 0.16 | 1,524 | 6,492 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.18.5 bin | 0.76 | 0.84 | 0.91 | 662 | 479 |
| ppexpr 0.18.5 bin | 0.73 | 0.84 | 0.86 | 732 | 486 |
| preproc 0.18.5 bin | 0.74 | 0.87 | 0.85 | 697 | 493 |
| lowir2native 0.18.5 bin | 0.90 | 1.09 | 0.82 | 811 | 516 |
| lowiropt 0.18.5 bin | 0.75 | 0.92 | 0.82 | 707 | 502 |
| posttoken 0.18.5 bin | 0.75 | 0.94 | 0.80 | 688 | 491 |
| pptoken 0.18.5 bin | 0.76 | 0.95 | 0.80 | 687 | 490 |
| cargo_urc 0.18.5 bin | 0.75 | 0.94 | 0.79 | 693 | 491 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.5 lib | 88.90 | 371.42 | 0.24 | 1,401 | 4,813 |
| urc_frontend_cpp 0.18.5 lib | 31.74 | 107.75 | 0.29 | 932 | 2,572 |
| urc_lowir_opt 0.18.5 lib | 18.94 | 70.33 | 0.27 | 403 | 1,225 |
| urc_codegen_native 0.18.5 lib | 17.34 | 56.78 | 0.31 | 415 | 1,161 |
| urc_driver 0.18.5 lib | 9.68 | 29.27 | 0.33 | 283 | 745 |
| urc_codegen_wasm 0.18.5 lib | 3.75 | 11.40 | 0.33 | 134 | 424 |
| urc_lowir 0.18.5 lib | 2.05 | 7.18 | 0.28 | 114 | 358 |
| urc_asm 0.18.5 lib | 1.04 | 3.10 | 0.33 | 81 | 258 |
| urc_memory 0.18.5 lib | 0.76 | 2.98 | 0.26 | 111 | 395 |
| urc_machine 0.18.5 lib | 0.68 | 2.14 | 0.32 | 76 | 244 |
| urc_common 0.18.5 lib | 0.40 | 1.22 | 0.33 | 75 | 239 |
| urustc 0.18.5 bin | 0.36 | 0.44 | 0.83 | 319 | 245 |
| all 28 shared units | 178.46 | 667.93 | 0.27 | 1,401 | 4,813 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.5 bin | 0.17 | 0.15 | 1.20 | 247 | 211 |
| pptoken 0.18.5 bin | 0.17 | 0.15 | 1.17 | 256 | 213 |
| lowiropt 0.18.5 bin | 0.19 | 0.16 | 1.16 | 299 | 212 |
| posttoken 0.18.5 bin | 0.17 | 0.15 | 1.14 | 248 | 205 |
| ppexpr 0.18.5 bin | 0.17 | 0.15 | 1.14 | 246 | 213 |
| preproc 0.18.5 bin | 0.17 | 0.15 | 1.14 | 244 | 211 |
| lowir2native 0.18.5 bin | 0.21 | 0.19 | 1.11 | 262 | 209 |
| lowir 0.18.5 bin | 0.17 | 0.15 | 1.10 | 246 | 209 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
