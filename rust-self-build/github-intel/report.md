# Building urustc with rustc and with urustc

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.70× |
| Elapsed time at `-O0`, rustc with 16 units | 3.47× |
| Compiling at `-O3` | 2.29× |
| Elapsed time at `-O3`, rustc with 16 units | 2.88× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 247.5 | 91.6 | 2.70× | 140.8 | 28.1 | 5.01× |
| `-O3` | 757.6 | 330.8 | 2.29× | 388.2 | 93.1 | 4.17× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 294.0 | 97.5 | 28.1 | 3.47× |
| `-O3` | 987.1 | 268.4 | 93.1 | 2.88× |

urustc also builds its standard library once per installation: 45.8 CPU s, 14.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 335.369 | 327.983 | 1.02× |
| 2 | 335.750 | 330.269 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.022. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 21.91 | 63.56 | 0.34 | 1,311 | 3,487 |
| urc_frontend_cpp 0.18.3 lib | 12.83 | 108.58 | 0.12 | 836 | 6,662 |
| urc_codegen_native 0.18.3 lib | 6.14 | 17.65 | 0.35 | 364 | 1,053 |
| urc_lowir_opt 0.18.3 lib | 5.07 | 15.30 | 0.33 | 376 | 1,085 |
| urc_driver 0.18.3 lib | 2.19 | 7.70 | 0.29 | 224 | 634 |
| cppgm 0.18.3 bin | 1.60 | 1.70 | 0.94 | 725 | 996 |
| urc 0.18.3 bin | 1.58 | 1.71 | 0.93 | 724 | 1,005 |
| urustc 0.18.3 bin | 1.44 | 1.55 | 0.93 | 791 | 693 |
| urc_codegen_wasm 0.18.3 lib | 1.41 | 3.88 | 0.36 | 125 | 415 |
| lowir2native 0.18.3 bin | 1.40 | 1.28 | 1.10 | 643 | 533 |
| lowiropt 0.18.3 bin | 1.34 | 1.20 | 1.12 | 612 | 512 |
| lowir 0.18.3 bin | 1.32 | 1.15 | 1.15 | 595 | 484 |
| all 28 shared units | 69.01 | 239.53 | 0.29 | 1,311 | 6,662 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.3 bin | 1.30 | 1.09 | 1.20 | 606 | 502 |
| cargo_urc 0.18.3 bin | 1.32 | 1.11 | 1.19 | 614 | 498 |
| lowir 0.18.3 bin | 1.32 | 1.15 | 1.15 | 595 | 484 |
| abimangle 0.18.3 bin | 1.29 | 1.13 | 1.14 | 602 | 504 |
| pptoken 0.18.3 bin | 1.29 | 1.14 | 1.13 | 606 | 500 |
| lowiropt 0.18.3 bin | 1.34 | 1.20 | 1.12 | 612 | 512 |
| ppexpr 0.18.3 bin | 1.30 | 1.16 | 1.11 | 608 | 501 |
| lowir2native 0.18.3 bin | 1.40 | 1.28 | 1.10 | 643 | 533 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.3 lib | 132.73 | 377.29 | 0.35 | 1,366 | 4,101 |
| urc_frontend_cpp 0.18.3 lib | 53.17 | 127.02 | 0.42 | 917 | 2,591 |
| urc_lowir_opt 0.18.3 lib | 34.10 | 97.52 | 0.35 | 396 | 1,238 |
| urc_codegen_native 0.18.3 lib | 32.85 | 78.07 | 0.42 | 393 | 1,164 |
| urc_driver 0.18.3 lib | 18.01 | 39.33 | 0.46 | 255 | 734 |
| urc_codegen_wasm 0.18.3 lib | 7.22 | 16.60 | 0.44 | 134 | 447 |
| urc_lowir 0.18.3 lib | 2.91 | 9.44 | 0.31 | 115 | 381 |
| urc_asm 0.18.3 lib | 1.60 | 3.26 | 0.49 | 81 | 283 |
| urc_machine 0.18.3 lib | 1.34 | 3.20 | 0.42 | 79 | 275 |
| urc_memory 0.18.3 lib | 1.00 | 2.89 | 0.35 | 110 | 407 |
| urc_backend 0.18.3 lib | 0.67 | 1.41 | 0.47 | 74 | 247 |
| urc_common 0.18.3 lib | 0.61 | 1.27 | 0.48 | 77 | 269 |
| all 28 shared units | 291.04 | 761.47 | 0.38 | 1,366 | 4,101 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.18.3 bin | 0.31 | 0.16 | 1.98 | 254 | 248 |
| posttoken 0.18.3 bin | 0.31 | 0.19 | 1.63 | 255 | 239 |
| pptoken 0.18.3 bin | 0.30 | 0.19 | 1.63 | 254 | 246 |
| lowir 0.18.3 bin | 0.31 | 0.19 | 1.58 | 252 | 247 |
| ppexpr 0.18.3 bin | 0.30 | 0.20 | 1.53 | 254 | 244 |
| preproc 0.18.3 bin | 0.30 | 0.20 | 1.50 | 256 | 247 |
| cargo_urc 0.18.3 bin | 0.32 | 0.22 | 1.49 | 254 | 240 |
| lowiropt 0.18.3 bin | 0.32 | 0.21 | 1.49 | 258 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
