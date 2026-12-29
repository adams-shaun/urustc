# Compiling well-known crates

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.53× |
| Compiling at `-O3` | 2.68× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `85cf16510` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Coverage gained: `compile-O0: eza-0.21.2`, `compile-O3: eza-0.21.2`.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.546× | 2.544× | -0.1% |
| Compiling at `-O3` | 2.704× | 2.681× | -0.9% |
| Standard library, CPU s | 28.7 | 28.3 | -1.5% |
| `-O0` helloworld, CPU s | 0.0 | 0.0 | -12.6% |
| `-O0` typenum-1.18.0, CPU s | 0.1 | 0.1 | +10.6% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | +12.3% |
| `-O0` image-0.25.6, CPU s | 0.9 | 0.8 | -11.2% |
| `-O3` serde-1.0.219, CPU s | 0.5 | 0.4 | -13.7% |
| `-O3` stm32f4-0.15.1, CPU s | 0.6 | 0.5 | -11.2% |
| `-O3` nalgebra-0.33.0, CPU s | 1.2 | 1.1 | -10.8% |

31 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.91 | 98 | 169 |
| libc-0.2.172 | 0.08 | 0.22 | 0.38 | 65 | 231 |
| unicode-normalization-0.1.24 | 0.08 | 0.16 | 0.53 | 66 | 240 |
| typenum-1.18.0 | 0.09 | 0.26 | 0.35 | 62 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.18 | 0.41 | 56 | 241 |
| serde-1.0.219 | 0.37 | 0.96 | 0.39 | 104 | 333 |
| serde_derive-1.0.219 | 0.46 | 1.08 | 0.42 | 124 | 326 |
| syn-2.0.101 | 0.28 | 0.87 | 0.32 | 89 | 314 |
| clap_derive-4.5.32 | 0.29 | 0.64 | 0.45 | 124 | 271 |
| html5ever-0.31.0 | 0.16 | 0.31 | 0.51 | 70 | 250 |
| hyper-1.6.0 | 0.22 | 0.59 | 0.38 | 85 | 297 |
| tokio-1.53.1 | 0.71 | 2.37 | 0.30 | 157 | 497 |
| stm32f4-0.15.1 | 0.49 | 1.83 | 0.27 | 124 | 476 |
| nalgebra-0.33.0 | 0.99 | 2.52 | 0.39 | 128 | 487 |
| diesel-2.2.10 | 1.16 | 3.71 | 0.31 | 181 | 681 |
| regex-automata-0.4.8 | 0.53 | 1.62 | 0.33 | 122 | 398 |
| ripgrep-14.1.1 | 0.45 | 1.08 | 0.41 | 179 | 351 |
| image-0.25.6 | 0.82 | 2.36 | 0.35 | 201 | 521 |
| cranelift-codegen-0.119.0 | 1.99 | 5.49 | 0.36 | 365 | 836 |
| eza-0.21.2 | 0.64 | 1.41 | 0.45 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.16 | 0.32 | 0.50 | 0.5 | 0.7 |
| serde_derive-1.0.219 | 5 | 0.50 | 1.37 | 0.36 | 1.2 | 2.3 |
| syn-2.0.101 | 4 | 0.21 | 0.39 | 0.55 | 0.8 | 1.4 |
| clap_derive-4.5.32 | 6 | 0.72 | 2.09 | 0.34 | 1.3 | 2.4 |
| html5ever-0.31.0 | 39 | 3.38 | 7.05 | 0.48 | 2.5 | 3.5 |
| hyper-1.6.0 | 31 | 2.95 | 6.45 | 0.46 | 2.1 | 3.6 |
| tokio-1.53.1 | 24 | 1.95 | 4.45 | 0.44 | 2.3 | 4.7 |
| stm32f4-0.15.1 | 23 | 1.52 | 3.47 | 0.44 | 2.0 | 4.3 |
| nalgebra-0.33.0 | 26 | 3.10 | 7.92 | 0.39 | 2.9 | 5.7 |
| diesel-2.2.10 | 16 | 2.53 | 6.20 | 0.41 | 3.8 | 8.0 |
| regex-automata-0.4.8 | 3 | 0.71 | 1.87 | 0.38 | 1.0 | 2.6 |
| ripgrep-14.1.1 | 37 | 5.22 | 11.61 | 0.45 | 3.0 | 5.3 |
| image-0.25.6 | 82 | 10.39 | 23.65 | 0.44 | 6.3 | 10.1 |
| cranelift-codegen-0.119.0 | 26 | 3.70 | 8.85 | 0.42 | 5.5 | 9.5 |
| eza-0.21.2 | 139 | 17.18 | 39.16 | 0.44 | 15.6 | 21.5 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.90 | 98 | 170 |
| libc-0.2.172 | 0.09 | 0.22 | 0.40 | 68 | 230 |
| unicode-normalization-0.1.24 | 0.10 | 0.21 | 0.50 | 67 | 240 |
| typenum-1.18.0 | 0.09 | 0.26 | 0.35 | 64 | 219 |
| bitmaps-3.2.1 | 0.10 | 0.25 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.45 | 1.10 | 0.40 | 108 | 343 |
| serde_derive-1.0.219 | 1.41 | 4.14 | 0.34 | 125 | 345 |
| syn-2.0.101 | 1.06 | 3.31 | 0.32 | 95 | 324 |
| clap_derive-4.5.32 | 0.87 | 2.59 | 0.34 | 123 | 286 |
| html5ever-0.31.0 | 0.23 | 0.49 | 0.48 | 75 | 260 |
| hyper-1.6.0 | 0.63 | 1.65 | 0.38 | 93 | 323 |
| tokio-1.53.1 | 1.77 | 4.90 | 0.36 | 168 | 513 |
| stm32f4-0.15.1 | 0.52 | 1.93 | 0.27 | 136 | 483 |
| nalgebra-0.33.0 | 1.07 | 3.07 | 0.35 | 139 | 536 |
| diesel-2.2.10 | 1.26 | 4.15 | 0.30 | 190 | 701 |
| regex-automata-0.4.8 | 2.45 | 6.07 | 0.40 | 141 | 437 |
| ripgrep-14.1.1 | 2.52 | 8.18 | 0.31 | 150 | 389 |
| image-0.25.6 | 7.37 | 26.18 | 0.28 | 292 | 684 |
| cranelift-codegen-0.119.0 | 7.31 | 24.21 | 0.30 | 372 | 921 |
| eza-0.21.2 | 2.33 | 6.01 | 0.39 | 168 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.18 | 0.41 | 0.45 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.47 | 1.36 | 0.35 | 2.2 | 5.3 |
| syn-2.0.101 | 4 | 0.62 | 1.21 | 0.51 | 1.7 | 4.0 |
| clap_derive-4.5.32 | 6 | 0.67 | 2.21 | 0.30 | 1.8 | 4.4 |
| html5ever-0.31.0 | 39 | 3.46 | 7.49 | 0.46 | 2.5 | 3.7 |
| hyper-1.6.0 | 31 | 4.34 | 9.94 | 0.44 | 2.7 | 5.2 |
| tokio-1.53.1 | 24 | 2.34 | 5.69 | 0.41 | 3.5 | 7.4 |
| stm32f4-0.15.1 | 23 | 1.57 | 3.43 | 0.46 | 2.1 | 4.4 |
| nalgebra-0.33.0 | 26 | 3.97 | 10.35 | 0.38 | 3.1 | 7.3 |
| diesel-2.2.10 | 16 | 2.41 | 6.24 | 0.39 | 3.8 | 8.6 |
| regex-automata-0.4.8 | 3 | 2.04 | 6.60 | 0.31 | 3.2 | 7.3 |
| ripgrep-14.1.1 | 37 | 13.75 | 31.10 | 0.44 | 7.4 | 18.6 |
| image-0.25.6 | 82 | 18.39 | 50.62 | 0.36 | 14.0 | 37.9 |
| cranelift-codegen-0.119.0 | 26 | 4.78 | 12.12 | 0.39 | 11.0 | 28.9 |
| eza-0.21.2 | 139 | 29.75 | 61.68 | 0.48 | 28.7 | 40.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
