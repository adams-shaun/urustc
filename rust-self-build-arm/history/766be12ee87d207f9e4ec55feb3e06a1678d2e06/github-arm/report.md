# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.58× |
| Elapsed time at `-O0`, rustc with 16 units | 6.32× |
| Compiling at `-O3` | 3.49× |
| Elapsed time at `-O3`, rustc with 16 units | 3.35× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `766be12ee` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.866× | 5.576× | -4.9% |
| Elapsed time at `-O0`, rustc with 16 units | 6.532× | 6.325× | -3.2% |
| Compiling at `-O3` | 3.555× | 3.490× | -1.8% |
| Elapsed time at `-O3`, rustc with 16 units | 3.451× | 3.354× | -2.8% |
| Generated code at `-O3` | 0.945× | 0.950× | +0.6% |
| Standard library, CPU s | 26.0 | 25.9 | -0.4% |
| Build at `-O0`, CPU s | 51.3 | 51.8 | +0.9% |
| Build at `-O3`, CPU s | 190.6 | 181.4 | -4.8% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 288.8 | 51.8 | 5.58× | 186.9 | 16.4 | 11.38× |
| `-O3` | 633.1 | 181.4 | 3.49× | 356.2 | 55.7 | 6.39× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 289.1 | 103.8 | 16.4 | 6.32× |
| `-O3` | 676.1 | 186.8 | 55.7 | 3.35× |

urustc also builds its standard library once per installation: 25.9 CPU s, 8.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 183.016 | 191.556 | 0.96× |
| 2 | 183.823 | 194.491 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 14.98 | 64.06 | 0.23 | 1,526 | 3,493 |
| urc_frontend_cpp 0.18.4 lib | 10.09 | 168.14 | 0.06 | 855 | 6,495 |
| urc_lowir_opt 0.18.4 lib | 3.83 | 14.49 | 0.26 | 424 | 1,080 |
| urc_codegen_native 0.18.4 lib | 3.55 | 14.09 | 0.25 | 413 | 1,062 |
| urc_driver 0.18.4 lib | 1.57 | 6.46 | 0.24 | 241 | 651 |
| urustc 0.18.4 bin | 1.03 | 1.33 | 0.77 | 1,026 | 706 |
| urc 0.18.4 bin | 1.01 | 1.70 | 0.60 | 888 | 1,031 |
| cppgm 0.18.4 bin | 0.98 | 1.73 | 0.57 | 894 | 1,031 |
| lowir2native 0.18.4 bin | 0.84 | 0.98 | 0.86 | 764 | 532 |
| lowiropt 0.18.4 bin | 0.76 | 0.93 | 0.82 | 704 | 484 |
| abimangle 0.18.4 bin | 0.74 | 0.79 | 0.94 | 729 | 484 |
| lowir 0.18.4 bin | 0.73 | 0.88 | 0.83 | 661 | 477 |
| all 28 shared units | 46.41 | 290.18 | 0.16 | 1,526 | 6,495 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.4 bin | 0.74 | 0.79 | 0.94 | 729 | 484 |
| posttoken 0.18.4 bin | 0.71 | 0.81 | 0.88 | 684 | 490 |
| lowir2native 0.18.4 bin | 0.84 | 0.98 | 0.86 | 764 | 532 |
| ppexpr 0.18.4 bin | 0.71 | 0.86 | 0.83 | 691 | 491 |
| lowir 0.18.4 bin | 0.73 | 0.88 | 0.83 | 661 | 477 |
| lowiropt 0.18.4 bin | 0.76 | 0.93 | 0.82 | 704 | 484 |
| pptoken 0.18.4 bin | 0.71 | 0.89 | 0.80 | 679 | 482 |
| cargo_urc 0.18.4 bin | 0.69 | 0.90 | 0.77 | 695 | 485 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 85.55 | 346.33 | 0.25 | 1,408 | 4,811 |
| urc_frontend_cpp 0.18.4 lib | 30.22 | 100.37 | 0.30 | 928 | 2,561 |
| urc_lowir_opt 0.18.4 lib | 18.46 | 67.49 | 0.27 | 408 | 1,224 |
| urc_codegen_native 0.18.4 lib | 16.73 | 53.14 | 0.31 | 409 | 1,164 |
| urc_driver 0.18.4 lib | 9.55 | 27.85 | 0.34 | 281 | 746 |
| urc_codegen_wasm 0.18.4 lib | 3.71 | 10.77 | 0.34 | 134 | 461 |
| urc_lowir 0.18.4 lib | 2.02 | 6.66 | 0.30 | 115 | 360 |
| urc_asm 0.18.4 lib | 1.00 | 2.96 | 0.34 | 79 | 254 |
| urc_memory 0.18.4 lib | 0.73 | 2.91 | 0.25 | 111 | 396 |
| urc_machine 0.18.4 lib | 0.67 | 1.99 | 0.33 | 77 | 245 |
| urc_common 0.18.4 lib | 0.38 | 1.21 | 0.32 | 75 | 239 |
| urustc 0.18.4 bin | 0.36 | 0.41 | 0.88 | 318 | 236 |
| all 28 shared units | 172.15 | 625.83 | 0.28 | 1,408 | 4,811 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.4 bin | 0.17 | 0.14 | 1.21 | 247 | 213 |
| pptoken 0.18.4 bin | 0.17 | 0.14 | 1.21 | 246 | 215 |
| posttoken 0.18.4 bin | 0.17 | 0.14 | 1.21 | 246 | 201 |
| lowir 0.18.4 bin | 0.16 | 0.14 | 1.20 | 243 | 208 |
| lowiropt 0.18.4 bin | 0.18 | 0.15 | 1.20 | 253 | 213 |
| abimangle 0.18.4 bin | 0.17 | 0.14 | 1.17 | 246 | 216 |
| preproc 0.18.4 bin | 0.17 | 0.15 | 1.13 | 248 | 214 |
| urc 0.18.4 bin | 0.23 | 0.20 | 1.13 | 280 | 209 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
