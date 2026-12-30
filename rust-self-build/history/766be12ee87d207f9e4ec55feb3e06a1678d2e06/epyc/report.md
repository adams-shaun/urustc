# Building urustc with rustc and with urustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.03× |
| Elapsed time at `-O0`, rustc with 16 units | 3.94× |
| Compiling at `-O3` | 2.33× |
| Elapsed time at `-O3`, rustc with 16 units | 2.88× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 221.6 | 73.3 | 3.03× | 127.8 | 23.0 | 5.55× |
| `-O3` | 594.2 | 254.6 | 2.33× | 303.3 | 72.4 | 4.19× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 265.1 | 90.6 | 23.0 | 3.94× |
| `-O3` | 763.5 | 208.4 | 72.4 | 2.88× |

urustc also builds its standard library once per installation: 36.1 CPU s, 11.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 261.088 | 263.730 | 0.99× |
| 2 | 263.040 | 262.950 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 18.73 | 56.97 | 0.33 | 1,316 | 3,498 |
| urc_frontend_cpp 0.18.4 lib | 12.48 | 107.40 | 0.12 | 835 | 6,657 |
| urc_codegen_native 0.18.4 lib | 5.64 | 15.56 | 0.36 | 376 | 1,091 |
| urc_lowir_opt 0.18.4 lib | 4.48 | 13.73 | 0.33 | 384 | 1,100 |
| urc_driver 0.18.4 lib | 2.38 | 7.35 | 0.32 | 235 | 665 |
| cppgm 0.18.4 bin | 1.29 | 1.53 | 0.85 | 737 | 1,007 |
| urc 0.18.4 bin | 1.29 | 1.49 | 0.87 | 735 | 1,013 |
| urustc 0.18.4 bin | 1.19 | 1.41 | 0.84 | 808 | 712 |
| lowir2native 0.18.4 bin | 1.19 | 1.12 | 1.06 | 659 | 535 |
| urc_codegen_wasm 0.18.4 lib | 1.14 | 3.48 | 0.33 | 126 | 419 |
| lowiropt 0.18.4 bin | 1.07 | 1.03 | 1.03 | 629 | 517 |
| preproc 0.18.4 bin | 1.07 | 1.01 | 1.06 | 630 | 518 |
| all 28 shared units | 60.71 | 224.55 | 0.27 | 1,316 | 6,657 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.4 bin | 1.05 | 0.98 | 1.07 | 626 | 506 |
| abimangle 0.18.4 bin | 1.05 | 0.98 | 1.07 | 621 | 509 |
| lowir2native 0.18.4 bin | 1.19 | 1.12 | 1.06 | 659 | 535 |
| preproc 0.18.4 bin | 1.07 | 1.01 | 1.06 | 630 | 518 |
| pptoken 0.18.4 bin | 1.05 | 1.00 | 1.05 | 617 | 500 |
| ppexpr 0.18.4 bin | 1.04 | 0.99 | 1.04 | 619 | 507 |
| lowiropt 0.18.4 bin | 1.07 | 1.03 | 1.03 | 629 | 517 |
| cargo_urc 0.18.4 bin | 1.05 | 1.03 | 1.03 | 629 | 505 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 102.56 | 299.81 | 0.34 | 1,370 | 4,116 |
| urc_frontend_cpp 0.18.4 lib | 41.20 | 102.61 | 0.40 | 916 | 2,587 |
| urc_lowir_opt 0.18.4 lib | 25.73 | 72.84 | 0.35 | 398 | 1,256 |
| urc_codegen_native 0.18.4 lib | 25.58 | 62.30 | 0.41 | 407 | 1,199 |
| urc_driver 0.18.4 lib | 15.99 | 31.77 | 0.50 | 281 | 769 |
| urc_codegen_wasm 0.18.4 lib | 5.56 | 12.61 | 0.44 | 136 | 445 |
| urc_lowir 0.18.4 lib | 2.26 | 7.04 | 0.32 | 116 | 382 |
| urc_asm 0.18.4 lib | 1.18 | 2.51 | 0.47 | 82 | 284 |
| urc_machine 0.18.4 lib | 1.01 | 2.38 | 0.42 | 80 | 275 |
| urc_memory 0.18.4 lib | 0.79 | 2.40 | 0.33 | 110 | 407 |
| urc_backend 0.18.4 lib | 0.54 | 0.99 | 0.54 | 73 | 245 |
| urustc 0.18.4 bin | 0.49 | 0.42 | 1.18 | 323 | 274 |
| all 28 shared units | 226.87 | 601.89 | 0.38 | 1,370 | 4,116 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.18.4 bin | 0.25 | 0.17 | 1.50 | 257 | 247 |
| preproc 0.18.4 bin | 0.25 | 0.17 | 1.45 | 257 | 246 |
| lowir 0.18.4 bin | 0.25 | 0.17 | 1.44 | 255 | 247 |
| pptoken 0.18.4 bin | 0.24 | 0.17 | 1.41 | 255 | 247 |
| ppexpr 0.18.4 bin | 0.25 | 0.18 | 1.41 | 255 | 247 |
| lowir2native 0.18.4 bin | 0.29 | 0.21 | 1.39 | 272 | 247 |
| lowiropt 0.18.4 bin | 0.26 | 0.19 | 1.36 | 261 | 247 |
| cargo_urc 0.18.4 bin | 0.26 | 0.20 | 1.33 | 255 | 237 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
