# Compiling well-known crates

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.48× |
| Compiling at `-O3` | 2.61× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `85cf16510` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Coverage gained: `compile-O0: eza-0.21.2`, `compile-O3: eza-0.21.2`.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.91 | 99 | 169 |
| libc-0.2.172 | 0.13 | 0.33 | 0.40 | 64 | 231 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.50 | 65 | 240 |
| typenum-1.18.0 | 0.14 | 0.44 | 0.32 | 62 | 217 |
| bitmaps-3.2.1 | 0.12 | 0.29 | 0.41 | 56 | 241 |
| serde-1.0.219 | 0.60 | 1.53 | 0.39 | 104 | 333 |
| serde_derive-1.0.219 | 0.74 | 1.78 | 0.41 | 124 | 326 |
| syn-2.0.101 | 0.45 | 1.40 | 0.32 | 89 | 314 |
| clap_derive-4.5.32 | 0.45 | 0.99 | 0.45 | 124 | 270 |
| html5ever-0.31.0 | 0.25 | 0.49 | 0.50 | 69 | 249 |
| hyper-1.6.0 | 0.37 | 0.97 | 0.38 | 85 | 296 |
| tokio-1.53.1 | 1.21 | 3.79 | 0.32 | 157 | 498 |
| stm32f4-0.15.1 | 0.81 | 2.74 | 0.30 | 124 | 476 |
| nalgebra-0.33.0 | 1.67 | 3.73 | 0.45 | 128 | 488 |
| diesel-2.2.10 | 1.80 | 6.03 | 0.30 | 181 | 681 |
| regex-automata-0.4.8 | 0.87 | 2.62 | 0.33 | 122 | 398 |
| ripgrep-14.1.1 | 0.77 | 1.77 | 0.43 | 181 | 352 |
| image-0.25.6 | 1.36 | 3.78 | 0.36 | 200 | 513 |
| cranelift-codegen-0.119.0 | 3.24 | 8.60 | 0.38 | 365 | 822 |
| eza-0.21.2 | 1.05 | 2.19 | 0.48 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.26 | 0.51 | 0.52 | 0.7 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.76 | 2.27 | 0.34 | 1.9 | 3.8 |
| syn-2.0.101 | 4 | 0.33 | 0.61 | 0.54 | 1.2 | 2.3 |
| clap_derive-4.5.32 | 6 | 1.06 | 3.37 | 0.31 | 1.8 | 3.8 |
| html5ever-0.31.0 | 39 | 4.69 | 10.26 | 0.46 | 3.5 | 5.0 |
| hyper-1.6.0 | 31 | 4.29 | 9.63 | 0.45 | 2.9 | 5.5 |
| tokio-1.53.1 | 24 | 2.87 | 7.17 | 0.40 | 3.6 | 7.4 |
| stm32f4-0.15.1 | 23 | 2.32 | 5.59 | 0.41 | 3.2 | 6.6 |
| nalgebra-0.33.0 | 26 | 4.80 | 12.07 | 0.40 | 4.5 | 8.9 |
| diesel-2.2.10 | 16 | 3.89 | 10.15 | 0.38 | 5.8 | 13.0 |
| regex-automata-0.4.8 | 3 | 1.10 | 2.90 | 0.38 | 1.6 | 4.1 |
| ripgrep-14.1.1 | 37 | 7.93 | 18.17 | 0.44 | 4.6 | 8.0 |
| image-0.25.6 | 82 | 16.30 | 37.01 | 0.44 | 9.4 | 15.8 |
| cranelift-codegen-0.119.0 | 26 | 5.69 | 13.85 | 0.41 | 8.3 | 14.6 |
| eza-0.21.2 | 139 | 26.56 | 59.45 | 0.45 | 22.4 | 31.1 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 0.91 | 99 | 170 |
| libc-0.2.172 | 0.14 | 0.34 | 0.41 | 68 | 230 |
| unicode-normalization-0.1.24 | 0.16 | 0.32 | 0.50 | 67 | 239 |
| typenum-1.18.0 | 0.15 | 0.44 | 0.33 | 64 | 219 |
| bitmaps-3.2.1 | 0.15 | 0.41 | 0.38 | 60 | 241 |
| serde-1.0.219 | 0.76 | 1.74 | 0.44 | 108 | 343 |
| serde_derive-1.0.219 | 2.45 | 6.78 | 0.36 | 126 | 345 |
| syn-2.0.101 | 1.81 | 5.42 | 0.33 | 95 | 324 |
| clap_derive-4.5.32 | 1.52 | 4.35 | 0.35 | 123 | 285 |
| html5ever-0.31.0 | 0.39 | 0.81 | 0.48 | 75 | 260 |
| hyper-1.6.0 | 1.04 | 2.71 | 0.38 | 93 | 323 |
| tokio-1.53.1 | 2.96 | 7.74 | 0.38 | 168 | 513 |
| stm32f4-0.15.1 | 0.83 | 2.87 | 0.29 | 136 | 483 |
| nalgebra-0.33.0 | 1.81 | 5.01 | 0.36 | 140 | 536 |
| diesel-2.2.10 | 2.03 | 6.72 | 0.30 | 190 | 701 |
| regex-automata-0.4.8 | 4.17 | 9.77 | 0.43 | 141 | 437 |
| ripgrep-14.1.1 | 4.00 | 13.16 | 0.30 | 150 | 390 |
| image-0.25.6 | 12.26 | 41.91 | 0.29 | 292 | 685 |
| cranelift-codegen-0.119.0 | 12.16 | 39.48 | 0.31 | 372 | 901 |
| eza-0.21.2 | 3.93 | 9.67 | 0.41 | 168 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.29 | 0.62 | 0.47 | 0.7 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.77 | 2.26 | 0.34 | 3.6 | 8.7 |
| syn-2.0.101 | 4 | 1.00 | 2.04 | 0.49 | 2.6 | 6.4 |
| clap_derive-4.5.32 | 6 | 1.04 | 3.34 | 0.31 | 2.9 | 7.0 |
| html5ever-0.31.0 | 39 | 5.36 | 11.81 | 0.45 | 3.8 | 5.7 |
| hyper-1.6.0 | 31 | 6.99 | 15.58 | 0.45 | 4.2 | 8.4 |
| tokio-1.53.1 | 24 | 3.83 | 8.95 | 0.43 | 5.5 | 11.6 |
| stm32f4-0.15.1 | 23 | 2.29 | 5.42 | 0.42 | 3.2 | 6.6 |
| nalgebra-0.33.0 | 26 | 6.06 | 16.24 | 0.37 | 5.0 | 11.5 |
| diesel-2.2.10 | 16 | 3.95 | 10.41 | 0.38 | 6.1 | 13.9 |
| regex-automata-0.4.8 | 3 | 3.44 | 9.76 | 0.35 | 5.3 | 12.3 |
| ripgrep-14.1.1 | 37 | 22.80 | 50.66 | 0.45 | 12.0 | 29.8 |
| image-0.25.6 | 82 | 30.05 | 81.79 | 0.37 | 22.3 | 59.5 |
| cranelift-codegen-0.119.0 | 26 | 7.80 | 18.63 | 0.42 | 17.6 | 46.0 |
| eza-0.21.2 | 139 | 48.92 | 98.58 | 0.50 | 43.8 | 62.5 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
