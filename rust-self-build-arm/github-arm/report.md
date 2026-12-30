# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.59× |
| Elapsed time at `-O0`, rustc with 16 units | 6.23× |
| Compiling at `-O3` | 3.51× |
| Elapsed time at `-O3`, rustc with 16 units | 3.37× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.579× | 5.593× | +0.2% |
| Elapsed time at `-O0`, rustc with 16 units | 6.223× | 6.228× | +0.1% |
| Compiling at `-O3` | 3.617× | 3.512× | -2.9% |
| Elapsed time at `-O3`, rustc with 16 units | 3.511× | 3.373× | -3.9% |
| Generated code at `-O3` | 0.919× | 0.942× | +2.5% |
| Standard library, CPU s | 24.6 | 25.0 | +1.6% |
| Build at `-O0`, CPU s | 51.4 | 50.9 | -1.1% |
| Build at `-O3`, CPU s | 177.5 | 183.6 | +3.4% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 284.6 | 50.9 | 5.59× | 181.9 | 16.3 | 11.15× |
| `-O3` | 644.8 | 183.6 | 3.51× | 363.5 | 56.4 | 6.45× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 289.0 | 101.6 | 16.3 | 6.23× |
| `-O3` | 688.9 | 190.2 | 56.4 | 3.37× |

urustc also builds its standard library once per installation: 25.0 CPU s, 7.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 184.944 | 196.505 | 0.94× |
| 2 | 187.898 | 199.108 | 0.94× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 15.39 | 66.00 | 0.23 | 1,523 | 3,502 |
| urc_frontend_cpp 0.18.3 lib | 10.16 | 168.62 | 0.06 | 860 | 6,503 |
| urc_lowir_opt 0.18.3 lib | 3.75 | 15.41 | 0.24 | 424 | 1,081 |
| urc_codegen_native 0.18.3 lib | 3.56 | 14.07 | 0.25 | 413 | 1,106 |
| urc_driver 0.18.3 lib | 1.58 | 6.71 | 0.24 | 242 | 654 |
| urustc 0.18.3 bin | 1.07 | 1.35 | 0.79 | 1,031 | 705 |
| urc 0.18.3 bin | 1.03 | 1.63 | 0.63 | 891 | 1,031 |
| cppgm 0.18.3 bin | 1.03 | 1.58 | 0.65 | 889 | 1,035 |
| lowir2native 0.18.3 bin | 0.87 | 1.03 | 0.84 | 762 | 532 |
| lowiropt 0.18.3 bin | 0.79 | 0.95 | 0.83 | 703 | 490 |
| cargo_urc 0.18.3 bin | 0.74 | 0.89 | 0.83 | 695 | 485 |
| abimangle 0.18.3 bin | 0.74 | 0.87 | 0.85 | 684 | 489 |
| all 28 shared units | 47.09 | 293.77 | 0.16 | 1,523 | 6,503 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.3 bin | 0.73 | 0.80 | 0.92 | 689 | 492 |
| pptoken 0.18.3 bin | 0.71 | 0.82 | 0.87 | 686 | 479 |
| abimangle 0.18.3 bin | 0.74 | 0.87 | 0.85 | 684 | 489 |
| lowir2native 0.18.3 bin | 0.87 | 1.03 | 0.84 | 762 | 532 |
| cargo_urc 0.18.3 bin | 0.74 | 0.89 | 0.83 | 695 | 485 |
| lowiropt 0.18.3 bin | 0.79 | 0.95 | 0.83 | 703 | 490 |
| preproc 0.18.3 bin | 0.74 | 0.90 | 0.83 | 702 | 487 |
| lowir 0.18.3 bin | 0.73 | 0.89 | 0.82 | 667 | 486 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 87.11 | 356.21 | 0.24 | 1,407 | 4,808 |
| urc_frontend_cpp 0.18.3 lib | 31.06 | 104.53 | 0.30 | 933 | 2,559 |
| urc_lowir_opt 0.18.3 lib | 18.65 | 68.44 | 0.27 | 407 | 1,223 |
| urc_codegen_native 0.18.3 lib | 17.17 | 55.76 | 0.31 | 408 | 1,164 |
| urc_driver 0.18.3 lib | 9.95 | 28.91 | 0.34 | 288 | 747 |
| urc_codegen_wasm 0.18.3 lib | 3.80 | 11.30 | 0.34 | 134 | 420 |
| urc_lowir 0.18.3 lib | 2.04 | 7.07 | 0.29 | 116 | 358 |
| urc_asm 0.18.3 lib | 1.05 | 3.03 | 0.35 | 79 | 254 |
| urc_memory 0.18.3 lib | 0.74 | 2.93 | 0.25 | 111 | 394 |
| urc_machine 0.18.3 lib | 0.69 | 2.10 | 0.33 | 77 | 291 |
| urc_common 0.18.3 lib | 0.42 | 1.36 | 0.30 | 75 | 239 |
| urustc 0.18.3 bin | 0.35 | 0.43 | 0.83 | 319 | 245 |
| all 28 shared units | 175.93 | 645.94 | 0.27 | 1,407 | 4,808 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.3 bin | 0.25 | 0.19 | 1.34 | 263 | 212 |
| ppexpr 0.18.3 bin | 0.17 | 0.15 | 1.18 | 246 | 214 |
| pptoken 0.18.3 bin | 0.17 | 0.15 | 1.17 | 247 | 210 |
| lowir 0.18.3 bin | 0.17 | 0.15 | 1.16 | 245 | 214 |
| lowiropt 0.18.3 bin | 0.19 | 0.16 | 1.16 | 251 | 213 |
| cargo_urc 0.18.3 bin | 0.20 | 0.17 | 1.16 | 243 | 207 |
| abimangle 0.18.3 bin | 0.16 | 0.14 | 1.16 | 248 | 216 |
| cppgm 0.18.3 bin | 0.23 | 0.20 | 1.15 | 277 | 214 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
