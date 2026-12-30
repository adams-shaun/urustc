# Compiling well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.41× |
| Compiling at `-O3` | 2.36× |
| CPU time of parallel builds at `-O0` | 2.30× |
| Elapsed time of parallel builds at `-O0` | 1.41× |
| CPU time of parallel builds at `-O3` | 2.67× |
| Elapsed time of parallel builds at `-O3` | 1.50× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.426× | 2.406× | -0.8% |
| Compiling at `-O3` | 2.401× | 2.361× | -1.6% |
| Standard library, CPU s | 35.9 | 35.0 | -2.5% |

40 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 140.7 | 1.00× | 66.4 | 1.00× |
| rustc, 16 units | 261.8 | 1.88× | 108.8 | 1.66× |
| **rustc, 16 units and the parallel frontend** | **309.5** | **2.30×** | **97.8** | **1.41×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 261.1 | 1.00× | 125.2 | 1.00× |
| rustc, 16 units | 600.3 | 2.32× | 201.5 | 1.71× |
| **rustc, 16 units and the parallel frontend** | **650.9** | **2.67×** | **190.6** | **1.50×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.94 | 98 | 169 |
| libc-0.2.172 | 0.11 | 0.28 | 0.38 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.11 | 0.21 | 0.53 | 69 | 240 |
| typenum-1.18.0 | 0.11 | 0.35 | 0.32 | 65 | 217 |
| bitmaps-3.2.1 | 0.10 | 0.25 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.52 | 1.24 | 0.41 | 108 | 333 |
| serde_derive-1.0.219 | 0.60 | 1.37 | 0.44 | 123 | 326 |
| syn-2.0.101 | 0.37 | 1.12 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.37 | 0.78 | 0.47 | 124 | 271 |
| html5ever-0.31.0 | 0.22 | 0.39 | 0.55 | 73 | 250 |
| hyper-1.6.0 | 0.30 | 0.74 | 0.41 | 88 | 297 |
| tokio-1.53.1 | 1.01 | 2.98 | 0.34 | 161 | 498 |
| stm32f4-0.15.1 | 0.69 | 2.39 | 0.29 | 128 | 476 |
| nalgebra-0.33.0 | 1.49 | 3.10 | 0.48 | 131 | 488 |
| diesel-2.2.10 | 1.60 | 5.09 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.70 | 2.05 | 0.34 | 126 | 398 |
| ripgrep-14.1.1 | 0.60 | 1.40 | 0.43 | 179 | 351 |
| image-0.25.6 | 1.11 | 3.01 | 0.37 | 205 | 519 |
| cranelift-codegen-0.119.0 | 2.68 | 7.00 | 0.38 | 371 | 850 |
| eza-0.21.2 | 0.87 | 1.76 | 0.49 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.40 | 0.55 | 0.6 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.84 | 0.35 | 1.6 | 3.1 |
| syn-2.0.101 | 4 | 0.26 | 0.49 | 0.53 | 1.0 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.88 | 2.63 | 0.34 | 1.5 | 2.9 |
| html5ever-0.31.0 | 39 | 4.05 | 8.57 | 0.47 | 3.0 | 4.1 |
| hyper-1.6.0 | 31 | 3.62 | 7.80 | 0.46 | 2.5 | 4.3 |
| tokio-1.53.1 | 24 | 2.47 | 5.74 | 0.43 | 3.0 | 6.0 |
| stm32f4-0.15.1 | 23 | 2.00 | 4.45 | 0.45 | 2.7 | 5.6 |
| nalgebra-0.33.0 | 26 | 4.17 | 10.17 | 0.41 | 3.9 | 7.3 |
| diesel-2.2.10 | 16 | 3.27 | 8.19 | 0.40 | 5.0 | 10.8 |
| regex-automata-0.4.8 | 3 | 0.93 | 2.30 | 0.40 | 1.3 | 3.2 |
| ripgrep-14.1.1 | 37 | 6.71 | 14.62 | 0.46 | 4.1 | 6.6 |
| image-0.25.6 | 82 | 13.72 | 29.92 | 0.46 | 7.7 | 12.7 |
| cranelift-codegen-0.119.0 | 26 | 4.88 | 11.66 | 0.42 | 7.4 | 12.3 |
| eza-0.21.2 | 139 | 22.51 | 48.55 | 0.46 | 18.9 | 26.3 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.96 | 98 | 170 |
| libc-0.2.172 | 0.11 | 0.29 | 0.39 | 75 | 230 |
| unicode-normalization-0.1.24 | 0.13 | 0.26 | 0.51 | 74 | 240 |
| typenum-1.18.0 | 0.12 | 0.36 | 0.32 | 67 | 219 |
| bitmaps-3.2.1 | 0.13 | 0.32 | 0.40 | 64 | 241 |
| serde-1.0.219 | 0.64 | 1.41 | 0.45 | 113 | 343 |
| serde_derive-1.0.219 | 1.99 | 5.07 | 0.39 | 130 | 345 |
| syn-2.0.101 | 1.50 | 4.03 | 0.37 | 98 | 324 |
| clap_derive-4.5.32 | 1.30 | 3.22 | 0.40 | 123 | 286 |
| html5ever-0.31.0 | 0.32 | 0.62 | 0.52 | 80 | 260 |
| hyper-1.6.0 | 0.86 | 2.01 | 0.43 | 97 | 323 |
| tokio-1.53.1 | 2.40 | 5.83 | 0.41 | 172 | 513 |
| stm32f4-0.15.1 | 0.76 | 2.56 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 1.62 | 4.15 | 0.39 | 143 | 537 |
| diesel-2.2.10 | 1.79 | 5.61 | 0.32 | 194 | 703 |
| regex-automata-0.4.8 | 3.29 | 7.30 | 0.45 | 145 | 437 |
| ripgrep-14.1.1 | 3.24 | 9.68 | 0.33 | 146 | 392 |
| image-0.25.6 | 10.90 | 31.34 | 0.35 | 297 | 685 |
| cranelift-codegen-0.119.0 | 17.03 | 30.01 | 0.57 | 376 | 901 |
| eza-0.21.2 | 3.74 | 7.20 | 0.52 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.25 | 0.50 | 0.51 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.63 | 1.79 | 0.35 | 3.0 | 6.7 |
| syn-2.0.101 | 4 | 0.81 | 1.52 | 0.53 | 2.2 | 4.8 |
| clap_derive-4.5.32 | 6 | 0.87 | 2.64 | 0.33 | 2.4 | 5.3 |
| html5ever-0.31.0 | 39 | 4.52 | 9.69 | 0.47 | 3.2 | 4.7 |
| hyper-1.6.0 | 31 | 5.77 | 12.16 | 0.47 | 3.4 | 6.4 |
| tokio-1.53.1 | 24 | 3.09 | 7.15 | 0.43 | 4.5 | 9.0 |
| stm32f4-0.15.1 | 23 | 2.05 | 4.51 | 0.45 | 2.8 | 5.7 |
| nalgebra-0.33.0 | 26 | 5.28 | 13.44 | 0.39 | 4.3 | 9.4 |
| diesel-2.2.10 | 16 | 3.27 | 8.16 | 0.40 | 5.2 | 11.3 |
| regex-automata-0.4.8 | 3 | 2.72 | 7.75 | 0.35 | 4.2 | 8.9 |
| ripgrep-14.1.1 | 37 | 18.69 | 37.93 | 0.49 | 9.7 | 22.5 |
| image-0.25.6 | 82 | 24.75 | 62.33 | 0.40 | 19.1 | 45.8 |
| cranelift-codegen-0.119.0 | 26 | 6.12 | 14.89 | 0.41 | 21.8 | 36.0 |
| eza-0.21.2 | 139 | 40.38 | 76.56 | 0.53 | 36.3 | 49.9 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
