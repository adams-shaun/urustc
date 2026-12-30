# Compiling well-known crates

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.43× |
| Compiling at `-O3` | 2.40× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.457× | 2.426× | -1.3% |
| Compiling at `-O3` | 2.448× | 2.401× | -1.9% |
| Standard library, CPU s | 36.6 | 35.9 | -1.8% |
| `-O0` stm32f4-0.15.1, CPU s | 0.8 | 0.7 | -11.4% |
| `-O0` regex-automata-0.4.8, CPU s | 0.8 | 0.7 | -12.0% |

38 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.91 | 99 | 169 |
| libc-0.2.172 | 0.12 | 0.31 | 0.38 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.11 | 0.21 | 0.52 | 69 | 240 |
| typenum-1.18.0 | 0.12 | 0.37 | 0.32 | 65 | 217 |
| bitmaps-3.2.1 | 0.10 | 0.26 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.54 | 1.31 | 0.41 | 109 | 336 |
| serde_derive-1.0.219 | 0.61 | 1.45 | 0.42 | 123 | 326 |
| syn-2.0.101 | 0.38 | 1.13 | 0.33 | 93 | 314 |
| clap_derive-4.5.32 | 0.38 | 0.83 | 0.46 | 123 | 271 |
| html5ever-0.31.0 | 0.22 | 0.41 | 0.54 | 73 | 250 |
| hyper-1.6.0 | 0.32 | 0.80 | 0.40 | 89 | 297 |
| tokio-1.53.1 | 1.10 | 3.13 | 0.35 | 160 | 498 |
| stm32f4-0.15.1 | 0.73 | 2.44 | 0.30 | 128 | 476 |
| nalgebra-0.33.0 | 1.54 | 3.17 | 0.49 | 131 | 488 |
| diesel-2.2.10 | 1.66 | 5.30 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.71 | 2.18 | 0.33 | 127 | 398 |
| ripgrep-14.1.1 | 0.63 | 1.46 | 0.43 | 178 | 352 |
| image-0.25.6 | 1.15 | 3.16 | 0.37 | 205 | 515 |
| cranelift-codegen-0.119.0 | 2.77 | 7.24 | 0.38 | 370 | 833 |
| eza-0.21.2 | 0.90 | 1.89 | 0.48 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.24 | 0.43 | 0.56 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.67 | 1.89 | 0.35 | 1.6 | 3.1 |
| syn-2.0.101 | 4 | 0.27 | 0.51 | 0.54 | 1.0 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.92 | 2.66 | 0.34 | 1.6 | 2.9 |
| html5ever-0.31.0 | 39 | 4.14 | 8.74 | 0.47 | 3.0 | 4.3 |
| hyper-1.6.0 | 31 | 3.70 | 8.19 | 0.45 | 2.6 | 4.6 |
| tokio-1.53.1 | 24 | 2.49 | 6.08 | 0.41 | 3.1 | 6.1 |
| stm32f4-0.15.1 | 23 | 2.03 | 4.55 | 0.45 | 2.9 | 5.6 |
| nalgebra-0.33.0 | 26 | 4.25 | 9.99 | 0.43 | 3.8 | 7.6 |
| diesel-2.2.10 | 16 | 3.31 | 8.58 | 0.39 | 5.0 | 11.4 |
| regex-automata-0.4.8 | 3 | 0.91 | 2.44 | 0.37 | 1.4 | 3.4 |
| ripgrep-14.1.1 | 37 | 6.94 | 14.80 | 0.47 | 4.0 | 6.7 |
| image-0.25.6 | 82 | 14.17 | 30.74 | 0.46 | 7.9 | 13.1 |
| cranelift-codegen-0.119.0 | 26 | 5.05 | 12.12 | 0.42 | 7.4 | 12.8 |
| eza-0.21.2 | 139 | 22.94 | 50.56 | 0.45 | 19.0 | 26.8 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.89 | 98 | 170 |
| libc-0.2.172 | 0.11 | 0.30 | 0.37 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.13 | 0.26 | 0.51 | 74 | 239 |
| typenum-1.18.0 | 0.13 | 0.38 | 0.34 | 67 | 219 |
| bitmaps-3.2.1 | 0.13 | 0.33 | 0.39 | 64 | 241 |
| serde-1.0.219 | 0.65 | 1.46 | 0.45 | 113 | 345 |
| serde_derive-1.0.219 | 2.01 | 5.19 | 0.39 | 130 | 345 |
| syn-2.0.101 | 1.51 | 4.15 | 0.36 | 100 | 325 |
| clap_derive-4.5.32 | 1.27 | 3.34 | 0.38 | 122 | 288 |
| html5ever-0.31.0 | 0.33 | 0.65 | 0.51 | 80 | 260 |
| hyper-1.6.0 | 0.88 | 2.12 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.45 | 6.17 | 0.40 | 172 | 513 |
| stm32f4-0.15.1 | 0.82 | 2.65 | 0.31 | 140 | 483 |
| nalgebra-0.33.0 | 1.60 | 4.23 | 0.38 | 142 | 536 |
| diesel-2.2.10 | 1.77 | 5.70 | 0.31 | 194 | 701 |
| regex-automata-0.4.8 | 3.31 | 7.44 | 0.44 | 146 | 437 |
| ripgrep-14.1.1 | 3.23 | 9.65 | 0.33 | 146 | 392 |
| image-0.25.6 | 11.02 | 31.63 | 0.35 | 298 | 685 |
| cranelift-codegen-0.119.0 | 17.06 | 30.44 | 0.56 | 377 | 913 |
| eza-0.21.2 | 3.76 | 7.14 | 0.53 | 172 | 479 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.25 | 0.50 | 0.50 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.65 | 1.92 | 0.34 | 3.0 | 7.0 |
| syn-2.0.101 | 4 | 0.84 | 1.42 | 0.60 | 2.3 | 4.9 |
| clap_derive-4.5.32 | 6 | 0.90 | 2.71 | 0.33 | 2.5 | 5.4 |
| html5ever-0.31.0 | 39 | 4.59 | 9.91 | 0.46 | 3.3 | 4.8 |
| hyper-1.6.0 | 31 | 5.83 | 12.53 | 0.47 | 3.5 | 6.7 |
| tokio-1.53.1 | 24 | 3.26 | 7.32 | 0.44 | 4.7 | 9.2 |
| stm32f4-0.15.1 | 23 | 2.09 | 4.75 | 0.44 | 2.9 | 6.0 |
| nalgebra-0.33.0 | 26 | 5.47 | 13.92 | 0.39 | 4.4 | 10.0 |
| diesel-2.2.10 | 16 | 3.25 | 8.61 | 0.38 | 5.1 | 12.1 |
| regex-automata-0.4.8 | 3 | 2.79 | 7.34 | 0.38 | 4.4 | 9.3 |
| ripgrep-14.1.1 | 37 | 18.61 | 38.41 | 0.48 | 9.7 | 23.2 |
| image-0.25.6 | 82 | 24.51 | 63.47 | 0.39 | 19.1 | 46.4 |
| cranelift-codegen-0.119.0 | 26 | 6.16 | 15.13 | 0.41 | 21.9 | 37.0 |
| eza-0.21.2 | 139 | 39.70 | 76.67 | 0.52 | 36.0 | 49.5 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
