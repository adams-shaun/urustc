# Compiling well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.45× |
| Compiling at `-O3` | 2.47× |
| CPU time of parallel builds at `-O0` | 2.45× |
| Elapsed time of parallel builds at `-O0` | 1.48× |
| CPU time of parallel builds at `-O3` | 2.83× |
| Elapsed time of parallel builds at `-O3` | 1.56× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `67b440b29` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.451× | 2.447× | -0.2% |
| Compiling at `-O3` | 2.425× | 2.467× | +1.7% |
| Standard library, CPU s | 31.2 | 31.0 | -0.6% |

40 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 120.1 | 1.00× | 57.1 | 1.00× |
| rustc, 16 units | 231.6 | 1.95× | 96.0 | 1.71× |
| **rustc, 16 units and the parallel frontend** | **277.1** | **2.45×** | **86.9** | **1.48×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 232.8 | 1.00× | 113.1 | 1.00× |
| rustc, 16 units | 565.2 | 2.43× | 186.6 | 1.76× |
| **rustc, 16 units and the parallel frontend** | **612.3** | **2.83×** | **177.6** | **1.56×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.94 | 98 | 169 |
| libc-0.2.172 | 0.10 | 0.22 | 0.44 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.10 | 0.18 | 0.54 | 69 | 240 |
| typenum-1.18.0 | 0.10 | 0.28 | 0.36 | 65 | 217 |
| bitmaps-3.2.1 | 0.09 | 0.21 | 0.41 | 60 | 241 |
| serde-1.0.219 | 0.44 | 1.09 | 0.40 | 108 | 336 |
| serde_derive-1.0.219 | 0.54 | 1.29 | 0.42 | 123 | 325 |
| syn-2.0.101 | 0.34 | 1.05 | 0.32 | 93 | 314 |
| clap_derive-4.5.32 | 0.33 | 0.73 | 0.45 | 124 | 271 |
| html5ever-0.31.0 | 0.20 | 0.36 | 0.54 | 74 | 249 |
| hyper-1.6.0 | 0.27 | 0.72 | 0.38 | 88 | 296 |
| tokio-1.53.1 | 0.89 | 2.89 | 0.31 | 161 | 498 |
| stm32f4-0.15.1 | 0.56 | 1.96 | 0.29 | 128 | 476 |
| nalgebra-0.33.0 | 1.25 | 2.72 | 0.46 | 131 | 488 |
| diesel-2.2.10 | 1.29 | 4.28 | 0.30 | 185 | 681 |
| regex-automata-0.4.8 | 0.61 | 1.91 | 0.32 | 126 | 398 |
| ripgrep-14.1.1 | 0.56 | 1.31 | 0.43 | 179 | 351 |
| image-0.25.6 | 1.04 | 2.84 | 0.36 | 205 | 518 |
| cranelift-codegen-0.119.0 | 2.40 | 6.50 | 0.37 | 371 | 833 |
| eza-0.21.2 | 0.76 | 1.66 | 0.46 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.18 | 0.38 | 0.48 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.63 | 0.34 | 1.3 | 2.7 |
| syn-2.0.101 | 4 | 0.24 | 0.44 | 0.53 | 0.9 | 1.7 |
| clap_derive-4.5.32 | 6 | 0.77 | 2.44 | 0.32 | 1.4 | 2.7 |
| html5ever-0.31.0 | 39 | 3.43 | 7.50 | 0.46 | 2.6 | 3.7 |
| hyper-1.6.0 | 31 | 2.99 | 6.84 | 0.44 | 2.1 | 4.0 |
| tokio-1.53.1 | 24 | 2.08 | 5.13 | 0.40 | 2.6 | 5.4 |
| stm32f4-0.15.1 | 23 | 1.67 | 3.96 | 0.42 | 2.3 | 4.8 |
| nalgebra-0.33.0 | 26 | 3.37 | 8.52 | 0.39 | 3.4 | 6.3 |
| diesel-2.2.10 | 16 | 2.78 | 7.15 | 0.39 | 4.2 | 9.2 |
| regex-automata-0.4.8 | 3 | 0.76 | 2.10 | 0.36 | 1.2 | 2.9 |
| ripgrep-14.1.1 | 37 | 5.55 | 13.12 | 0.42 | 3.3 | 6.0 |
| image-0.25.6 | 82 | 11.48 | 26.51 | 0.43 | 6.6 | 11.5 |
| cranelift-codegen-0.119.0 | 26 | 4.13 | 10.40 | 0.40 | 6.3 | 11.1 |
| eza-0.21.2 | 139 | 18.61 | 43.95 | 0.42 | 16.5 | 23.5 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.86 | 98 | 170 |
| libc-0.2.172 | 0.10 | 0.24 | 0.39 | 74 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.48 | 74 | 239 |
| typenum-1.18.0 | 0.11 | 0.30 | 0.35 | 67 | 219 |
| bitmaps-3.2.1 | 0.11 | 0.30 | 0.37 | 64 | 241 |
| serde-1.0.219 | 0.56 | 1.30 | 0.43 | 113 | 343 |
| serde_derive-1.0.219 | 2.00 | 5.10 | 0.39 | 130 | 345 |
| syn-2.0.101 | 1.43 | 4.03 | 0.36 | 98 | 324 |
| clap_derive-4.5.32 | 1.26 | 3.29 | 0.38 | 122 | 286 |
| html5ever-0.31.0 | 0.29 | 0.61 | 0.48 | 80 | 259 |
| hyper-1.6.0 | 0.84 | 2.07 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.20 | 5.84 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.60 | 2.14 | 0.28 | 140 | 483 |
| nalgebra-0.33.0 | 1.43 | 3.78 | 0.38 | 143 | 536 |
| diesel-2.2.10 | 1.54 | 4.90 | 0.31 | 194 | 701 |
| regex-automata-0.4.8 | 3.20 | 7.14 | 0.45 | 145 | 437 |
| ripgrep-14.1.1 | 3.12 | 9.66 | 0.32 | 148 | 392 |
| image-0.25.6 | 10.53 | 31.25 | 0.34 | 297 | 685 |
| cranelift-codegen-0.119.0 | 14.95 | 29.55 | 0.51 | 376 | 917 |
| eza-0.21.2 | 3.50 | 7.05 | 0.50 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.47 | 0.47 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.56 | 1.65 | 0.34 | 2.8 | 6.6 |
| syn-2.0.101 | 4 | 0.78 | 1.49 | 0.53 | 2.0 | 4.7 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.35 | 0.32 | 2.3 | 5.1 |
| html5ever-0.31.0 | 39 | 3.90 | 8.53 | 0.46 | 2.8 | 4.2 |
| hyper-1.6.0 | 31 | 5.16 | 11.69 | 0.44 | 3.1 | 6.3 |
| tokio-1.53.1 | 24 | 2.62 | 6.77 | 0.39 | 4.2 | 8.8 |
| stm32f4-0.15.1 | 23 | 1.70 | 3.97 | 0.43 | 2.4 | 4.8 |
| nalgebra-0.33.0 | 26 | 4.48 | 12.13 | 0.37 | 3.7 | 8.6 |
| diesel-2.2.10 | 16 | 2.88 | 7.40 | 0.39 | 4.5 | 10.1 |
| regex-automata-0.4.8 | 3 | 2.69 | 6.93 | 0.39 | 4.1 | 8.9 |
| ripgrep-14.1.1 | 37 | 17.05 | 37.29 | 0.46 | 9.0 | 21.0 |
| image-0.25.6 | 82 | 21.92 | 58.05 | 0.38 | 17.5 | 44.4 |
| cranelift-codegen-0.119.0 | 26 | 5.43 | 13.72 | 0.40 | 19.4 | 35.0 |
| eza-0.21.2 | 139 | 35.04 | 69.76 | 0.50 | 32.8 | 45.4 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
