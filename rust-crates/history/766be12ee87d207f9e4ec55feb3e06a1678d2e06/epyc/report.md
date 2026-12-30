# Compiling well-known crates

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.46× |
| Compiling at `-O3` | 2.45× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.384× | 2.457× | +3.1% |
| Compiling at `-O3` | 2.371× | 2.448× | +3.2% |
| Standard library, CPU s | 35.2 | 36.6 | +3.9% |
| `-O0` syn-2.0.101, CPU s | 0.4 | 0.4 | +12.5% |
| `-O0` hyper-1.6.0, CPU s | 0.3 | 0.3 | +14.5% |
| `-O0` tokio-1.53.1, CPU s | 1.0 | 1.1 | +16.4% |
| `-O0` stm32f4-0.15.1, CPU s | 0.7 | 0.8 | +22.1% |
| `-O0` nalgebra-0.33.0, CPU s | 1.5 | 1.6 | +10.9% |
| `-O0` diesel-2.2.10, CPU s | 1.6 | 1.8 | +14.9% |
| `-O0` regex-automata-0.4.8, CPU s | 0.7 | 0.8 | +16.9% |
| `-O0` cranelift-codegen-0.119.0, CPU s | 2.7 | 3.1 | +11.6% |
| `-O3` serde-1.0.219, CPU s | 0.6 | 0.7 | +10.1% |

31 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.93 | 98 | 169 |
| libc-0.2.172 | 0.11 | 0.30 | 0.39 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.11 | 0.21 | 0.52 | 69 | 239 |
| typenum-1.18.0 | 0.13 | 0.39 | 0.32 | 65 | 217 |
| bitmaps-3.2.1 | 0.11 | 0.27 | 0.38 | 60 | 241 |
| serde-1.0.219 | 0.56 | 1.36 | 0.41 | 109 | 335 |
| serde_derive-1.0.219 | 0.64 | 1.51 | 0.43 | 124 | 326 |
| syn-2.0.101 | 0.42 | 1.27 | 0.33 | 93 | 314 |
| clap_derive-4.5.32 | 0.39 | 0.87 | 0.45 | 123 | 273 |
| html5ever-0.31.0 | 0.23 | 0.44 | 0.53 | 73 | 250 |
| hyper-1.6.0 | 0.34 | 0.87 | 0.39 | 88 | 297 |
| tokio-1.53.1 | 1.14 | 3.40 | 0.33 | 160 | 498 |
| stm32f4-0.15.1 | 0.82 | 2.64 | 0.31 | 129 | 476 |
| nalgebra-0.33.0 | 1.63 | 3.56 | 0.46 | 131 | 488 |
| diesel-2.2.10 | 1.80 | 6.00 | 0.30 | 185 | 681 |
| regex-automata-0.4.8 | 0.81 | 2.40 | 0.34 | 127 | 398 |
| ripgrep-14.1.1 | 0.64 | 1.52 | 0.42 | 178 | 352 |
| image-0.25.6 | 1.19 | 3.50 | 0.34 | 205 | 518 |
| cranelift-codegen-0.119.0 | 3.06 | 8.09 | 0.38 | 370 | 829 |
| eza-0.21.2 | 0.93 | 1.93 | 0.48 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.43 | 0.54 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.68 | 1.97 | 0.35 | 1.6 | 3.3 |
| syn-2.0.101 | 4 | 0.28 | 0.54 | 0.53 | 1.0 | 2.0 |
| clap_derive-4.5.32 | 6 | 0.95 | 2.90 | 0.33 | 1.6 | 3.2 |
| html5ever-0.31.0 | 39 | 4.47 | 9.66 | 0.46 | 3.2 | 4.7 |
| hyper-1.6.0 | 31 | 3.92 | 8.64 | 0.45 | 2.8 | 4.9 |
| tokio-1.53.1 | 24 | 2.74 | 6.59 | 0.42 | 3.3 | 6.7 |
| stm32f4-0.15.1 | 23 | 2.13 | 4.83 | 0.44 | 3.0 | 6.0 |
| nalgebra-0.33.0 | 26 | 4.41 | 11.34 | 0.39 | 4.2 | 8.4 |
| diesel-2.2.10 | 16 | 3.66 | 9.45 | 0.39 | 5.6 | 12.7 |
| regex-automata-0.4.8 | 3 | 1.02 | 2.61 | 0.39 | 1.5 | 3.7 |
| ripgrep-14.1.1 | 37 | 7.11 | 16.38 | 0.43 | 4.0 | 7.3 |
| image-0.25.6 | 82 | 14.45 | 33.15 | 0.44 | 8.3 | 14.3 |
| cranelift-codegen-0.119.0 | 26 | 5.38 | 12.67 | 0.42 | 8.0 | 13.9 |
| eza-0.21.2 | 139 | 24.27 | 53.00 | 0.46 | 20.5 | 28.1 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.97 | 98 | 170 |
| libc-0.2.172 | 0.12 | 0.32 | 0.36 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.14 | 0.27 | 0.52 | 74 | 240 |
| typenum-1.18.0 | 0.12 | 0.40 | 0.30 | 67 | 219 |
| bitmaps-3.2.1 | 0.13 | 0.35 | 0.37 | 64 | 241 |
| serde-1.0.219 | 0.70 | 1.55 | 0.45 | 113 | 343 |
| serde_derive-1.0.219 | 2.08 | 5.43 | 0.38 | 130 | 345 |
| syn-2.0.101 | 1.56 | 4.36 | 0.36 | 100 | 325 |
| clap_derive-4.5.32 | 1.30 | 3.45 | 0.38 | 122 | 286 |
| html5ever-0.31.0 | 0.34 | 0.69 | 0.49 | 80 | 260 |
| hyper-1.6.0 | 0.90 | 2.19 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.55 | 6.35 | 0.40 | 172 | 513 |
| stm32f4-0.15.1 | 0.85 | 2.82 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 1.74 | 4.59 | 0.38 | 143 | 537 |
| diesel-2.2.10 | 1.93 | 6.32 | 0.30 | 194 | 702 |
| regex-automata-0.4.8 | 3.46 | 7.87 | 0.44 | 146 | 437 |
| ripgrep-14.1.1 | 3.37 | 10.37 | 0.33 | 146 | 392 |
| image-0.25.6 | 11.09 | 33.65 | 0.33 | 297 | 684 |
| cranelift-codegen-0.119.0 | 17.45 | 32.29 | 0.54 | 377 | 914 |
| eza-0.21.2 | 3.85 | 7.60 | 0.51 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.26 | 0.51 | 0.52 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.68 | 1.92 | 0.35 | 3.1 | 7.1 |
| syn-2.0.101 | 4 | 0.83 | 1.60 | 0.52 | 2.3 | 5.1 |
| clap_derive-4.5.32 | 6 | 0.95 | 2.84 | 0.34 | 2.5 | 5.6 |
| html5ever-0.31.0 | 39 | 4.84 | 10.43 | 0.46 | 3.4 | 5.1 |
| hyper-1.6.0 | 31 | 6.02 | 13.27 | 0.45 | 3.7 | 7.0 |
| tokio-1.53.1 | 24 | 3.28 | 7.90 | 0.42 | 4.8 | 9.8 |
| stm32f4-0.15.1 | 23 | 2.17 | 4.96 | 0.44 | 3.3 | 6.3 |
| nalgebra-0.33.0 | 26 | 5.78 | 15.06 | 0.38 | 4.7 | 10.7 |
| diesel-2.2.10 | 16 | 3.43 | 8.76 | 0.39 | 5.6 | 12.2 |
| regex-automata-0.4.8 | 3 | 2.89 | 7.79 | 0.37 | 4.6 | 10.0 |
| ripgrep-14.1.1 | 37 | 19.06 | 40.39 | 0.47 | 10.1 | 23.9 |
| image-0.25.6 | 82 | 25.63 | 67.87 | 0.38 | 19.9 | 48.7 |
| cranelift-codegen-0.119.0 | 26 | 6.50 | 15.83 | 0.41 | 22.4 | 38.8 |
| eza-0.21.2 | 139 | 41.75 | 84.80 | 0.49 | 37.9 | 54.0 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
