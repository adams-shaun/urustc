# Compiling well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.38× |
| Compiling at `-O3` | 2.37× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.439× | 2.384× | -2.2% |
| Compiling at `-O3` | 2.577× | 2.371× | -8.0% |
| Standard library, CPU s | 35.9 | 35.2 | -2.0% |
| `-O3` image-0.25.6, CPU s | 9.9 | 11.0 | +12.1% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 9.9 | 16.9 | +70.6% |
| `-O3` eza-0.21.2, CPU s | 3.0 | 3.7 | +23.3% |

37 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.91 | 99 | 169 |
| libc-0.2.172 | 0.11 | 0.27 | 0.41 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.10 | 0.20 | 0.52 | 69 | 240 |
| typenum-1.18.0 | 0.12 | 0.34 | 0.34 | 65 | 217 |
| bitmaps-3.2.1 | 0.10 | 0.25 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.52 | 1.24 | 0.42 | 109 | 333 |
| serde_derive-1.0.219 | 0.59 | 1.35 | 0.44 | 123 | 326 |
| syn-2.0.101 | 0.37 | 1.11 | 0.33 | 93 | 314 |
| clap_derive-4.5.32 | 0.37 | 0.77 | 0.48 | 124 | 271 |
| html5ever-0.31.0 | 0.22 | 0.38 | 0.58 | 74 | 249 |
| hyper-1.6.0 | 0.30 | 0.74 | 0.41 | 88 | 297 |
| tokio-1.53.1 | 0.98 | 2.92 | 0.33 | 160 | 498 |
| stm32f4-0.15.1 | 0.67 | 2.38 | 0.28 | 128 | 476 |
| nalgebra-0.33.0 | 1.47 | 3.05 | 0.48 | 131 | 488 |
| diesel-2.2.10 | 1.57 | 5.00 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.69 | 2.05 | 0.34 | 127 | 398 |
| ripgrep-14.1.1 | 0.60 | 1.40 | 0.43 | 177 | 351 |
| image-0.25.6 | 1.18 | 3.07 | 0.38 | 205 | 518 |
| cranelift-codegen-0.119.0 | 2.74 | 6.98 | 0.39 | 370 | 832 |
| eza-0.21.2 | 0.86 | 1.73 | 0.50 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.40 | 0.57 | 0.6 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.62 | 1.76 | 0.35 | 1.5 | 2.9 |
| syn-2.0.101 | 4 | 0.27 | 0.48 | 0.56 | 1.0 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.87 | 2.61 | 0.33 | 1.5 | 2.8 |
| html5ever-0.31.0 | 39 | 4.03 | 8.62 | 0.47 | 2.9 | 4.1 |
| hyper-1.6.0 | 31 | 3.56 | 7.72 | 0.46 | 2.5 | 4.3 |
| tokio-1.53.1 | 24 | 2.51 | 5.83 | 0.43 | 3.0 | 5.8 |
| stm32f4-0.15.1 | 23 | 1.97 | 4.43 | 0.44 | 2.6 | 5.5 |
| nalgebra-0.33.0 | 26 | 4.05 | 10.06 | 0.40 | 3.8 | 7.4 |
| diesel-2.2.10 | 16 | 3.27 | 8.08 | 0.41 | 5.0 | 10.7 |
| regex-automata-0.4.8 | 3 | 0.93 | 2.32 | 0.40 | 1.4 | 3.2 |
| ripgrep-14.1.1 | 37 | 6.72 | 14.90 | 0.45 | 3.8 | 6.6 |
| image-0.25.6 | 82 | 13.68 | 30.20 | 0.45 | 7.8 | 13.0 |
| cranelift-codegen-0.119.0 | 26 | 4.95 | 11.49 | 0.43 | 7.4 | 12.6 |
| eza-0.21.2 | 139 | 22.73 | 48.95 | 0.46 | 19.1 | 26.3 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.97 | 98 | 170 |
| libc-0.2.172 | 0.11 | 0.28 | 0.39 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.13 | 0.26 | 0.50 | 74 | 239 |
| typenum-1.18.0 | 0.12 | 0.34 | 0.36 | 67 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.32 | 0.39 | 64 | 241 |
| serde-1.0.219 | 0.63 | 1.38 | 0.46 | 113 | 345 |
| serde_derive-1.0.219 | 1.97 | 4.97 | 0.40 | 130 | 345 |
| syn-2.0.101 | 1.48 | 4.01 | 0.37 | 100 | 324 |
| clap_derive-4.5.32 | 1.26 | 3.22 | 0.39 | 123 | 286 |
| html5ever-0.31.0 | 0.32 | 0.62 | 0.52 | 80 | 260 |
| hyper-1.6.0 | 0.85 | 2.04 | 0.42 | 97 | 323 |
| tokio-1.53.1 | 2.51 | 6.28 | 0.40 | 172 | 513 |
| stm32f4-0.15.1 | 0.82 | 2.73 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 1.76 | 4.68 | 0.38 | 143 | 536 |
| diesel-2.2.10 | 1.92 | 6.44 | 0.30 | 194 | 701 |
| regex-automata-0.4.8 | 3.39 | 7.50 | 0.45 | 146 | 437 |
| ripgrep-14.1.1 | 3.35 | 9.98 | 0.34 | 147 | 392 |
| image-0.25.6 | 11.05 | 31.84 | 0.35 | 297 | 685 |
| cranelift-codegen-0.119.0 | 16.87 | 30.12 | 0.56 | 377 | 900 |
| eza-0.21.2 | 3.73 | 7.12 | 0.52 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.25 | 0.49 | 0.51 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.75 | 0.37 | 2.9 | 6.6 |
| syn-2.0.101 | 4 | 0.80 | 1.40 | 0.58 | 2.2 | 4.8 |
| clap_derive-4.5.32 | 6 | 0.87 | 2.62 | 0.33 | 2.4 | 5.3 |
| html5ever-0.31.0 | 39 | 4.56 | 9.70 | 0.47 | 3.1 | 4.7 |
| hyper-1.6.0 | 31 | 5.80 | 12.25 | 0.47 | 3.5 | 6.5 |
| tokio-1.53.1 | 24 | 3.13 | 7.72 | 0.41 | 4.7 | 9.8 |
| stm32f4-0.15.1 | 23 | 2.14 | 4.83 | 0.44 | 3.0 | 6.2 |
| nalgebra-0.33.0 | 26 | 5.52 | 14.60 | 0.38 | 4.6 | 10.6 |
| diesel-2.2.10 | 16 | 3.52 | 9.26 | 0.38 | 5.6 | 13.2 |
| regex-automata-0.4.8 | 3 | 2.85 | 7.82 | 0.36 | 4.4 | 9.9 |
| ripgrep-14.1.1 | 37 | 18.43 | 40.94 | 0.45 | 9.6 | 22.4 |
| image-0.25.6 | 82 | 25.24 | 64.40 | 0.39 | 19.8 | 47.5 |
| cranelift-codegen-0.119.0 | 26 | 6.47 | 14.89 | 0.43 | 22.0 | 35.9 |
| eza-0.21.2 | 139 | 40.02 | 76.31 | 0.52 | 36.6 | 49.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
