# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.87× |
| Elapsed time at `-O0`, rustc with 16 units | 6.53× |
| Compiling at `-O3` | 3.56× |
| Elapsed time at `-O3`, rustc with 16 units | 3.45× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.593× | 5.866× | +4.9% |
| Elapsed time at `-O0`, rustc with 16 units | 6.228× | 6.532× | +4.9% |
| Compiling at `-O3` | 3.512× | 3.555× | +1.2% |
| Elapsed time at `-O3`, rustc with 16 units | 3.373× | 3.451× | +2.3% |
| Generated code at `-O3` | 0.942× | 0.945× | +0.2% |
| Standard library, CPU s | 25.0 | 26.0 | +4.1% |
| Build at `-O0`, CPU s | 50.9 | 51.3 | +0.8% |
| Build at `-O3`, CPU s | 183.6 | 190.6 | +3.8% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 301.0 | 51.3 | 5.87× | 195.5 | 16.3 | 11.98× |
| `-O3` | 677.5 | 190.6 | 3.56× | 378.6 | 56.8 | 6.66× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 302.7 | 106.6 | 16.3 | 6.53× |
| `-O3` | 708.5 | 196.1 | 56.8 | 3.45× |

urustc also builds its standard library once per installation: 26.0 CPU s, 8.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 184.638 | 196.410 | 0.94× |
| 2 | 184.688 | 194.509 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.014. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 15.28 | 71.20 | 0.21 | 1,525 | 3,493 |
| urc_frontend_cpp 0.18.4 lib | 10.12 | 176.34 | 0.06 | 859 | 6,493 |
| urc_lowir_opt 0.18.4 lib | 3.70 | 15.80 | 0.23 | 425 | 1,080 |
| urc_codegen_native 0.18.4 lib | 3.60 | 13.98 | 0.26 | 414 | 1,062 |
| urc_driver 0.18.4 lib | 1.61 | 7.32 | 0.22 | 241 | 659 |
| urustc 0.18.4 bin | 1.05 | 1.41 | 0.74 | 1,026 | 704 |
| cppgm 0.18.4 bin | 1.04 | 1.71 | 0.61 | 885 | 1,034 |
| urc 0.18.4 bin | 1.04 | 1.69 | 0.62 | 902 | 1,036 |
| lowir2native 0.18.4 bin | 0.90 | 1.07 | 0.84 | 764 | 541 |
| lowiropt 0.18.4 bin | 0.79 | 0.94 | 0.84 | 702 | 490 |
| preproc 0.18.4 bin | 0.78 | 0.85 | 0.92 | 696 | 487 |
| abimangle 0.18.4 bin | 0.76 | 0.82 | 0.93 | 685 | 489 |
| all 28 shared units | 47.09 | 308.41 | 0.15 | 1,525 | 6,493 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.4 bin | 0.76 | 0.82 | 0.93 | 685 | 489 |
| preproc 0.18.4 bin | 0.78 | 0.85 | 0.92 | 696 | 487 |
| lowir2native 0.18.4 bin | 0.90 | 1.07 | 0.84 | 764 | 541 |
| lowiropt 0.18.4 bin | 0.79 | 0.94 | 0.84 | 702 | 490 |
| pptoken 0.18.4 bin | 0.74 | 0.93 | 0.80 | 684 | 533 |
| lowir 0.18.4 bin | 0.75 | 0.94 | 0.80 | 658 | 482 |
| posttoken 0.18.4 bin | 0.72 | 0.92 | 0.78 | 688 | 488 |
| cargo_urc 0.18.4 bin | 0.71 | 0.92 | 0.76 | 699 | 489 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 86.66 | 353.74 | 0.24 | 1,407 | 4,813 |
| urc_frontend_cpp 0.18.4 lib | 31.58 | 105.85 | 0.30 | 934 | 2,562 |
| urc_lowir_opt 0.18.4 lib | 18.90 | 68.37 | 0.28 | 408 | 1,244 |
| urc_codegen_native 0.18.4 lib | 17.43 | 55.51 | 0.31 | 412 | 1,206 |
| urc_driver 0.18.4 lib | 9.90 | 29.53 | 0.34 | 283 | 746 |
| urc_codegen_wasm 0.18.4 lib | 3.86 | 10.90 | 0.35 | 135 | 427 |
| urc_lowir 0.18.4 lib | 2.11 | 6.92 | 0.30 | 113 | 361 |
| urc_asm 0.18.4 lib | 1.04 | 3.04 | 0.34 | 79 | 254 |
| urc_memory 0.18.4 lib | 0.79 | 2.90 | 0.27 | 113 | 395 |
| urc_machine 0.18.4 lib | 0.68 | 2.03 | 0.33 | 77 | 245 |
| urc_common 0.18.4 lib | 0.41 | 1.25 | 0.33 | 75 | 239 |
| urustc 0.18.4 bin | 0.37 | 0.43 | 0.86 | 318 | 239 |
| all 28 shared units | 176.64 | 644.36 | 0.27 | 1,407 | 4,813 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.4 bin | 0.17 | 0.14 | 1.24 | 246 | 209 |
| preproc 0.18.4 bin | 0.17 | 0.14 | 1.22 | 246 | 214 |
| posttoken 0.18.4 bin | 0.17 | 0.14 | 1.21 | 248 | 214 |
| lowir 0.18.4 bin | 0.17 | 0.15 | 1.19 | 245 | 209 |
| lowiropt 0.18.4 bin | 0.19 | 0.16 | 1.17 | 254 | 210 |
| abimangle 0.18.4 bin | 0.17 | 0.15 | 1.17 | 245 | 216 |
| ppexpr 0.18.4 bin | 0.17 | 0.15 | 1.17 | 245 | 214 |
| lowir2native 0.18.4 bin | 0.22 | 0.19 | 1.15 | 262 | 213 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
