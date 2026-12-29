# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 5.75× |
| Elapsed time at `-O0`, rustc with 16 units | 6.54× |
| Compiling at `-O3` | 3.79× |
| Elapsed time at `-O3`, rustc with 16 units | 3.72× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 282.0 | 49.1 | 5.75× | 187.0 | 15.7 | 11.91× |
| `-O3` | 640.7 | 169.2 | 3.79× | 356.2 | 50.3 | 7.08× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 289.8 | 102.6 | 15.7 | 6.54× |
| `-O3` | 679.0 | 187.1 | 50.3 | 3.72× |

urustc also builds its standard library once per installation: 25.4 CPU s, 8.2 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 166.142 | 179.848 | 0.92× |
| 2 | 167.594 | 179.329 | 0.93× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.995. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.1 lib | 14.95 | 65.82 | 0.23 | 1,434 | 3,312 |
| urc_frontend_cpp 0.18.1 lib | 10.33 | 184.01 | 0.06 | 855 | 6,492 |
| urc_lowir_opt 0.18.1 lib | 3.75 | 15.67 | 0.24 | 406 | 1,046 |
| urc_codegen_native 0.18.1 lib | 3.42 | 13.46 | 0.25 | 379 | 1,004 |
| urc_driver 0.18.1 lib | 1.46 | 6.32 | 0.23 | 223 | 606 |
| urustc 0.18.1 bin | 1.02 | 1.23 | 0.82 | 965 | 665 |
| urc 0.18.1 bin | 0.99 | 1.42 | 0.70 | 847 | 1,000 |
| cppgm 0.18.1 bin | 0.99 | 1.39 | 0.71 | 846 | 1,011 |
| lowir2native 0.18.1 bin | 0.86 | 0.78 | 1.10 | 721 | 513 |
| lowiropt 0.18.1 bin | 0.76 | 0.69 | 1.10 | 670 | 483 |
| preproc 0.18.1 bin | 0.72 | 0.68 | 1.06 | 668 | 476 |
| pptoken 0.18.1 bin | 0.71 | 0.64 | 1.11 | 659 | 462 |
| all 28 shared units | 46.12 | 305.67 | 0.15 | 1,434 | 6,492 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.18.1 bin | 0.71 | 0.64 | 1.11 | 659 | 462 |
| lowiropt 0.18.1 bin | 0.76 | 0.69 | 1.10 | 670 | 483 |
| posttoken 0.18.1 bin | 0.71 | 0.64 | 1.10 | 655 | 465 |
| lowir2native 0.18.1 bin | 0.86 | 0.78 | 1.10 | 721 | 513 |
| lowir 0.18.1 bin | 0.70 | 0.65 | 1.09 | 634 | 458 |
| ppexpr 0.18.1 bin | 0.70 | 0.65 | 1.07 | 661 | 467 |
| preproc 0.18.1 bin | 0.72 | 0.68 | 1.06 | 668 | 476 |
| cargo_urc 0.18.1 bin | 0.70 | 0.66 | 1.06 | 659 | 461 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.1 lib | 79.81 | 351.84 | 0.23 | 1,335 | 4,543 |
| urc_frontend_cpp 0.18.1 lib | 30.49 | 114.80 | 0.27 | 925 | 2,558 |
| urc_lowir_opt 0.18.1 lib | 17.50 | 72.78 | 0.24 | 397 | 1,184 |
| urc_codegen_native 0.18.1 lib | 15.28 | 55.90 | 0.27 | 387 | 1,106 |
| urc_driver 0.18.1 lib | 7.48 | 27.84 | 0.27 | 253 | 686 |
| urc_codegen_wasm 0.18.1 lib | 3.20 | 10.58 | 0.30 | 124 | 436 |
| urc_lowir 0.18.1 lib | 1.95 | 7.51 | 0.26 | 116 | 356 |
| urc_asm 0.18.1 lib | 0.89 | 2.88 | 0.31 | 74 | 248 |
| urc_memory 0.18.1 lib | 0.76 | 3.13 | 0.24 | 113 | 396 |
| urc_machine 0.18.1 lib | 0.66 | 2.22 | 0.30 | 75 | 289 |
| urc_common 0.18.1 lib | 0.38 | 1.28 | 0.30 | 70 | 235 |
| urustc 0.18.1 bin | 0.36 | 0.42 | 0.84 | 304 | 241 |
| all 28 shared units | 161.55 | 655.24 | 0.25 | 1,335 | 4,543 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.18.1 bin | 0.17 | 0.14 | 1.17 | 234 | 224 |
| posttoken 0.18.1 bin | 0.17 | 0.15 | 1.16 | 231 | 213 |
| lowir2native 0.18.1 bin | 0.21 | 0.18 | 1.14 | 247 | 210 |
| abimangle 0.18.1 bin | 0.16 | 0.14 | 1.14 | 279 | 237 |
| lowir 0.18.1 bin | 0.17 | 0.15 | 1.12 | 229 | 211 |
| pptoken 0.18.1 bin | 0.17 | 0.15 | 1.12 | 231 | 206 |
| lowiropt 0.18.1 bin | 0.18 | 0.16 | 1.12 | 238 | 208 |
| ppexpr 0.18.1 bin | 0.16 | 0.15 | 1.12 | 232 | 208 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
