# Building urustc with rustc and with urustc

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.88× |
| Elapsed time at `-O0`, rustc with 16 units | 3.62× |
| Compiling at `-O3` | 2.43× |
| Elapsed time at `-O3`, rustc with 16 units | 3.02× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 171.4 | 59.6 | 2.88× | 97.1 | 18.8 | 5.17× |
| `-O3` | 543.8 | 224.2 | 2.43× | 282.0 | 61.1 | 4.62× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 203.0 | 67.9 | 18.8 | 3.62× |
| `-O3` | 690.2 | 184.3 | 61.1 | 3.02× |

urustc also builds its standard library once per installation: 31.9 CPU s, 10.2 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 221.215 | 232.603 | 0.95× |
| 2 | 222.347 | 227.949 | 0.98× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.982. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 15.04 | 45.17 | 0.33 | 1,240 | 3,314 |
| urc_frontend_cpp 0.18.0 lib | 9.89 | 78.02 | 0.13 | 832 | 6,661 |
| urc_lowir_opt 0.18.0 lib | 3.30 | 9.98 | 0.33 | 333 | 1,007 |
| urc_codegen_native 0.18.0 lib | 3.25 | 12.33 | 0.26 | 350 | 1,024 |
| urc_driver 0.18.0 lib | 1.79 | 5.39 | 0.33 | 216 | 624 |
| cppgm 0.18.0 bin | 1.12 | 1.15 | 0.97 | 675 | 964 |
| urc 0.18.0 bin | 1.09 | 1.15 | 0.94 | 681 | 967 |
| urustc 0.18.0 bin | 1.04 | 1.09 | 0.95 | 741 | 647 |
| lowir2native 0.18.0 bin | 1.02 | 0.83 | 1.23 | 600 | 491 |
| lowiropt 0.18.0 bin | 0.96 | 0.77 | 1.24 | 570 | 464 |
| preproc 0.18.0 bin | 0.94 | 0.77 | 1.23 | 569 | 468 |
| abimangle 0.18.0 bin | 0.92 | 0.76 | 1.21 | 560 | 461 |
| all 28 shared units | 47.60 | 168.91 | 0.28 | 1,240 | 6,661 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.0 bin | 0.91 | 0.73 | 1.26 | 566 | 455 |
| lowiropt 0.18.0 bin | 0.96 | 0.77 | 1.24 | 570 | 464 |
| lowir 0.18.0 bin | 0.91 | 0.74 | 1.23 | 555 | 449 |
| lowir2native 0.18.0 bin | 1.02 | 0.83 | 1.23 | 600 | 491 |
| preproc 0.18.0 bin | 0.94 | 0.77 | 1.23 | 569 | 468 |
| abimangle 0.18.0 bin | 0.92 | 0.76 | 1.21 | 560 | 461 |
| posttoken 0.18.0 bin | 0.90 | 0.76 | 1.18 | 566 | 456 |
| pptoken 0.18.0 bin | 0.90 | 0.76 | 1.18 | 565 | 455 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.0 lib | 86.76 | 267.33 | 0.32 | 1,304 | 3,904 |
| urc_frontend_cpp 0.18.0 lib | 35.25 | 100.20 | 0.35 | 914 | 2,583 |
| urc_lowir_opt 0.18.0 lib | 21.14 | 65.35 | 0.32 | 350 | 1,146 |
| urc_codegen_native 0.18.0 lib | 20.30 | 54.05 | 0.38 | 377 | 1,140 |
| urc_driver 0.18.0 lib | 10.23 | 27.50 | 0.37 | 246 | 718 |
| urc_codegen_wasm 0.18.0 lib | 4.18 | 10.52 | 0.40 | 122 | 416 |
| urc_lowir 0.18.0 lib | 2.08 | 6.62 | 0.31 | 110 | 379 |
| urc_asm 0.18.0 lib | 1.01 | 2.16 | 0.47 | 74 | 278 |
| urc_machine 0.18.0 lib | 0.81 | 2.22 | 0.37 | 74 | 274 |
| urc_memory 0.18.0 lib | 0.64 | 2.11 | 0.30 | 107 | 409 |
| urc_backend 0.18.0 lib | 0.47 | 0.97 | 0.49 | 69 | 244 |
| urc_common 0.18.0 lib | 0.39 | 0.96 | 0.40 | 71 | 266 |
| all 28 shared units | 186.41 | 542.92 | 0.34 | 1,304 | 3,904 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.18.0 bin | 0.23 | 0.15 | 1.55 | 256 | 246 |
| pptoken 0.18.0 bin | 0.19 | 0.13 | 1.43 | 239 | 246 |
| preproc 0.18.0 bin | 0.20 | 0.14 | 1.43 | 241 | 245 |
| posttoken 0.18.0 bin | 0.20 | 0.14 | 1.43 | 241 | 245 |
| ppexpr 0.18.0 bin | 0.19 | 0.13 | 1.42 | 239 | 246 |
| lowir 0.18.0 bin | 0.19 | 0.14 | 1.41 | 237 | 245 |
| abimangle 0.18.0 bin | 0.19 | 0.14 | 1.40 | 241 | 247 |
| cargo_urc 0.18.0 bin | 0.20 | 0.15 | 1.35 | 236 | 239 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
