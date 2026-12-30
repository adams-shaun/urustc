# Building urustc with rustc and with urustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.75× |
| Elapsed time at `-O0`, rustc with 16 units | 3.65× |
| Compiling at `-O3` | 2.34× |
| Elapsed time at `-O3`, rustc with 16 units | 2.79× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `7acb7850c` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.876× | 2.747× | -4.5% |
| Elapsed time at `-O0`, rustc with 16 units | 3.616× | 3.646× | +0.8% |
| Compiling at `-O3` | 2.426× | 2.339× | -3.6% |
| Elapsed time at `-O3`, rustc with 16 units | 3.019× | 2.791× | -7.5% |
| Generated code at `-O3` | 0.963× | 1.001× | +4.0% |
| Standard library, CPU s | 31.9 | 30.5 | -4.3% |
| Build at `-O0`, CPU s | 59.6 | 64.5 | +8.2% |
| Build at `-O3`, CPU s | 224.2 | 251.6 | +12.2% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 177.2 | 64.5 | 2.75× | 97.9 | 19.8 | 4.96× |
| `-O3` | 588.5 | 251.6 | 2.34× | 299.8 | 71.0 | 4.22× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

### Against rustc’s default units

Where a workspace says nothing, Cargo has rustc split each crate into 16 codegen units and compile them side by side, with ThinLTO between them at `-O3`. urustc works on one unit with several threads in every build. Cargo runs 4 jobs for both. rustc’s times are means of a build before and one after those above.

| Build | rustc, 16 units (CPU s) | rustc, 16 units (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| `-O0` | 218.1 | 72.0 | 19.8 | 3.65× |
| `-O3` | 741.2 | 198.1 | 71.0 | 2.79× |

urustc also builds its standard library once per installation: 30.5 CPU s, 9.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 257.541 | 255.482 | 1.01× |
| 2 | 254.703 | 256.056 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.991. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 16.38 | 47.36 | 0.35 | 1,316 | 3,502 |
| urc_frontend_cpp 0.18.4 lib | 9.48 | 78.32 | 0.12 | 836 | 6,658 |
| urc_codegen_native 0.18.4 lib | 4.72 | 13.39 | 0.35 | 376 | 1,095 |
| urc_lowir_opt 0.18.4 lib | 3.94 | 11.45 | 0.34 | 384 | 1,101 |
| urc_driver 0.18.4 lib | 1.79 | 5.79 | 0.31 | 235 | 674 |
| cppgm 0.18.4 bin | 1.27 | 1.31 | 0.97 | 735 | 1,008 |
| urc 0.18.4 bin | 1.23 | 1.33 | 0.93 | 731 | 998 |
| urustc 0.18.4 bin | 1.14 | 1.28 | 0.89 | 809 | 709 |
| lowir2native 0.18.4 bin | 1.11 | 1.00 | 1.11 | 660 | 541 |
| preproc 0.18.4 bin | 1.01 | 0.90 | 1.12 | 630 | 516 |
| lowiropt 0.18.4 bin | 0.99 | 0.91 | 1.09 | 629 | 517 |
| urc_codegen_wasm 0.18.4 lib | 0.96 | 2.76 | 0.35 | 127 | 419 |
| all 28 shared units | 51.69 | 176.76 | 0.29 | 1,316 | 6,658 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.18.4 bin | 1.01 | 0.90 | 1.12 | 630 | 516 |
| lowir2native 0.18.4 bin | 1.11 | 1.00 | 1.11 | 660 | 541 |
| abimangle 0.18.4 bin | 0.95 | 0.87 | 1.10 | 617 | 509 |
| lowiropt 0.18.4 bin | 0.99 | 0.91 | 1.09 | 629 | 517 |
| ppexpr 0.18.4 bin | 0.96 | 0.89 | 1.07 | 619 | 506 |
| lowir 0.18.4 bin | 0.95 | 0.90 | 1.07 | 610 | 489 |
| pptoken 0.18.4 bin | 0.93 | 0.89 | 1.04 | 617 | 495 |
| posttoken 0.18.4 bin | 0.95 | 0.95 | 1.00 | 626 | 499 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.18.4 lib | 101.49 | 299.02 | 0.34 | 1,371 | 4,116 |
| urc_frontend_cpp 0.18.4 lib | 40.50 | 100.83 | 0.40 | 916 | 2,586 |
| urc_lowir_opt 0.18.4 lib | 25.80 | 73.60 | 0.35 | 398 | 1,256 |
| urc_codegen_native 0.18.4 lib | 25.55 | 60.23 | 0.42 | 407 | 1,200 |
| urc_driver 0.18.4 lib | 15.27 | 22.86 | 0.67 | 281 | 761 |
| urc_codegen_wasm 0.18.4 lib | 5.40 | 12.31 | 0.44 | 136 | 445 |
| urc_lowir 0.18.4 lib | 2.63 | 5.48 | 0.48 | 116 | 382 |
| urc_asm 0.18.4 lib | 1.20 | 2.52 | 0.48 | 82 | 284 |
| urc_machine 0.18.4 lib | 0.96 | 2.28 | 0.42 | 80 | 275 |
| urc_memory 0.18.4 lib | 0.70 | 2.16 | 0.32 | 110 | 404 |
| urc_backend 0.18.4 lib | 0.50 | 0.97 | 0.52 | 73 | 250 |
| urc_common 0.18.4 lib | 0.45 | 0.97 | 0.47 | 77 | 268 |
| all 28 shared units | 223.92 | 586.26 | 0.38 | 1,371 | 4,116 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.18.4 bin | 0.21 | 0.13 | 1.66 | 255 | 247 |
| lowir 0.18.4 bin | 0.22 | 0.13 | 1.63 | 255 | 246 |
| posttoken 0.18.4 bin | 0.22 | 0.14 | 1.55 | 257 | 244 |
| abimangle 0.18.4 bin | 0.22 | 0.14 | 1.52 | 257 | 248 |
| preproc 0.18.4 bin | 0.22 | 0.14 | 1.52 | 257 | 247 |
| lowiropt 0.18.4 bin | 0.23 | 0.15 | 1.51 | 261 | 247 |
| pptoken 0.18.4 bin | 0.21 | 0.14 | 1.50 | 255 | 239 |
| cargo_urc 0.18.4 bin | 0.23 | 0.16 | 1.48 | 252 | 238 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
