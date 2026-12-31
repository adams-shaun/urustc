# Compiling well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.45× |
| Compiling at `-O3` | 2.41× |
| CPU time of parallel builds at `-O0` | 2.43× |
| Elapsed time of parallel builds at `-O0` | 1.47× |
| CPU time of parallel builds at `-O3` | 2.83× |
| Elapsed time of parallel builds at `-O3` | 1.56× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `7acb7850c` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.480× | 2.454× | -1.0% |
| Compiling at `-O3` | 2.614× | 2.412× | -7.7% |
| Standard library, CPU s | 44.6 | 43.4 | -2.6% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | -11.1% |
| `-O3` clap_derive-4.5.32, CPU s | 1.5 | 1.7 | +11.4% |
| `-O3` image-0.25.6, CPU s | 12.3 | 14.3 | +16.3% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 12.2 | 20.1 | +65.0% |
| `-O3` eza-0.21.2, CPU s | 3.9 | 4.7 | +18.9% |

35 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 167.0 | 1.00× | 77.7 | 1.00× |
| rustc, 16 units | 315.4 | 1.93× | 129.5 | 1.69× |
| **rustc, 16 units and the parallel frontend** | **382.7** | **2.43×** | **118.0** | **1.47×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 324.5 | 1.00× | 154.6 | 1.00× |
| rustc, 16 units | 780.3 | 2.41× | 255.3 | 1.75× |
| **rustc, 16 units and the parallel frontend** | **850.4** | **2.83×** | **245.2** | **1.56×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.94 | 98 | 169 |
| libc-0.2.172 | 0.13 | 0.33 | 0.40 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.12 | 0.23 | 0.51 | 69 | 240 |
| typenum-1.18.0 | 0.13 | 0.39 | 0.34 | 65 | 217 |
| bitmaps-3.2.1 | 0.11 | 0.28 | 0.39 | 60 | 241 |
| serde-1.0.219 | 0.58 | 1.47 | 0.40 | 108 | 333 |
| serde_derive-1.0.219 | 0.73 | 1.70 | 0.43 | 124 | 326 |
| syn-2.0.101 | 0.45 | 1.41 | 0.32 | 93 | 314 |
| clap_derive-4.5.32 | 0.44 | 0.97 | 0.45 | 125 | 270 |
| html5ever-0.31.0 | 0.26 | 0.48 | 0.54 | 74 | 249 |
| hyper-1.6.0 | 0.37 | 0.97 | 0.38 | 89 | 296 |
| tokio-1.53.1 | 1.23 | 3.76 | 0.33 | 161 | 498 |
| stm32f4-0.15.1 | 0.77 | 2.69 | 0.29 | 128 | 476 |
| nalgebra-0.33.0 | 1.74 | 3.69 | 0.47 | 131 | 488 |
| diesel-2.2.10 | 1.81 | 5.91 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.85 | 2.57 | 0.33 | 126 | 397 |
| ripgrep-14.1.1 | 0.76 | 1.77 | 0.43 | 180 | 351 |
| image-0.25.6 | 1.38 | 3.75 | 0.37 | 205 | 515 |
| cranelift-codegen-0.119.0 | 3.19 | 8.38 | 0.38 | 371 | 828 |
| eza-0.21.2 | 1.03 | 2.15 | 0.48 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.28 | 0.52 | 0.55 | 0.7 | 1.1 |
| serde_derive-1.0.219 | 5 | 0.76 | 2.22 | 0.34 | 1.8 | 3.6 |
| syn-2.0.101 | 4 | 0.33 | 0.60 | 0.54 | 1.1 | 2.2 |
| clap_derive-4.5.32 | 6 | 1.04 | 3.25 | 0.32 | 1.8 | 3.5 |
| html5ever-0.31.0 | 39 | 4.71 | 10.22 | 0.46 | 3.5 | 5.1 |
| hyper-1.6.0 | 31 | 4.27 | 9.35 | 0.46 | 3.0 | 5.3 |
| tokio-1.53.1 | 24 | 2.91 | 7.09 | 0.41 | 3.6 | 7.3 |
| stm32f4-0.15.1 | 23 | 2.33 | 5.43 | 0.43 | 3.1 | 6.4 |
| nalgebra-0.33.0 | 26 | 4.67 | 11.83 | 0.39 | 4.4 | 8.6 |
| diesel-2.2.10 | 16 | 3.89 | 10.26 | 0.38 | 5.8 | 12.9 |
| regex-automata-0.4.8 | 3 | 1.05 | 2.89 | 0.36 | 1.6 | 3.9 |
| ripgrep-14.1.1 | 37 | 8.06 | 18.08 | 0.45 | 4.6 | 8.1 |
| image-0.25.6 | 82 | 16.29 | 36.31 | 0.45 | 9.5 | 15.3 |
| cranelift-codegen-0.119.0 | 26 | 5.72 | 14.10 | 0.41 | 8.4 | 14.1 |
| eza-0.21.2 | 139 | 26.65 | 58.70 | 0.45 | 22.1 | 30.7 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 0.95 | 98 | 170 |
| libc-0.2.172 | 0.13 | 0.33 | 0.39 | 75 | 230 |
| unicode-normalization-0.1.24 | 0.16 | 0.32 | 0.50 | 74 | 239 |
| typenum-1.18.0 | 0.14 | 0.42 | 0.34 | 67 | 219 |
| bitmaps-3.2.1 | 0.16 | 0.40 | 0.40 | 64 | 241 |
| serde-1.0.219 | 0.77 | 1.72 | 0.45 | 113 | 343 |
| serde_derive-1.0.219 | 2.69 | 6.76 | 0.40 | 130 | 345 |
| syn-2.0.101 | 1.95 | 5.38 | 0.36 | 98 | 324 |
| clap_derive-4.5.32 | 1.69 | 4.34 | 0.39 | 122 | 285 |
| html5ever-0.31.0 | 0.40 | 0.80 | 0.50 | 80 | 260 |
| hyper-1.6.0 | 1.12 | 2.69 | 0.42 | 97 | 323 |
| tokio-1.53.1 | 3.02 | 7.72 | 0.39 | 172 | 513 |
| stm32f4-0.15.1 | 0.82 | 2.90 | 0.28 | 140 | 483 |
| nalgebra-0.33.0 | 1.90 | 4.96 | 0.38 | 142 | 536 |
| diesel-2.2.10 | 2.06 | 6.59 | 0.31 | 194 | 701 |
| regex-automata-0.4.8 | 4.34 | 9.67 | 0.45 | 145 | 437 |
| ripgrep-14.1.1 | 4.29 | 13.01 | 0.33 | 146 | 392 |
| image-0.25.6 | 14.25 | 41.40 | 0.34 | 297 | 684 |
| cranelift-codegen-0.119.0 | 20.05 | 39.07 | 0.51 | 376 | 900 |
| eza-0.21.2 | 4.68 | 9.36 | 0.50 | 172 | 479 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.30 | 0.62 | 0.48 | 0.7 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.76 | 2.26 | 0.34 | 3.8 | 8.7 |
| syn-2.0.101 | 4 | 1.03 | 1.91 | 0.54 | 2.7 | 6.4 |
| clap_derive-4.5.32 | 6 | 1.04 | 3.34 | 0.31 | 3.1 | 7.0 |
| html5ever-0.31.0 | 39 | 5.33 | 11.71 | 0.45 | 3.8 | 5.6 |
| hyper-1.6.0 | 31 | 7.19 | 15.72 | 0.46 | 4.3 | 8.2 |
| tokio-1.53.1 | 24 | 3.72 | 9.09 | 0.41 | 5.5 | 11.4 |
| stm32f4-0.15.1 | 23 | 2.32 | 5.46 | 0.42 | 3.1 | 6.7 |
| nalgebra-0.33.0 | 26 | 6.26 | 16.36 | 0.38 | 5.0 | 11.3 |
| diesel-2.2.10 | 16 | 3.91 | 10.15 | 0.38 | 6.1 | 13.4 |
| regex-automata-0.4.8 | 3 | 3.73 | 10.56 | 0.35 | 5.6 | 11.6 |
| ripgrep-14.1.1 | 37 | 24.12 | 50.53 | 0.48 | 12.7 | 29.7 |
| image-0.25.6 | 82 | 31.58 | 81.29 | 0.39 | 24.7 | 60.0 |
| cranelift-codegen-0.119.0 | 26 | 7.51 | 18.07 | 0.42 | 25.2 | 45.4 |
| eza-0.21.2 | 139 | 50.05 | 97.43 | 0.51 | 45.3 | 62.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
