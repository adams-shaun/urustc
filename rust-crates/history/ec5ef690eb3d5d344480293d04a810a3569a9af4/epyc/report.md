# Compiling well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.49× |
| Compiling at `-O3` | 2.45× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `d0c3ed3a7` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.526× | 2.494× | -1.3% |
| Compiling at `-O3` | 2.676× | 2.449× | -8.5% |
| Standard library, CPU s | 28.3 | 29.5 | +4.3% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.1 | +12.4% |
| `-O0` html5ever-0.31.0, CPU s | 0.2 | 0.2 | +11.4% |
| `-O0` tokio-1.53.1, CPU s | 0.7 | 0.8 | +11.3% |
| `-O0` nalgebra-0.33.0, CPU s | 1.0 | 1.1 | +11.7% |
| `-O0` ripgrep-14.1.1, CPU s | 0.4 | 0.5 | +14.7% |
| `-O0` image-0.25.6, CPU s | 0.8 | 0.9 | +15.5% |
| `-O3` serde-1.0.219, CPU s | 0.4 | 0.5 | +10.7% |
| `-O3` serde_derive-1.0.219, CPU s | 1.4 | 1.7 | +17.4% |
| `-O3` syn-2.0.101, CPU s | 1.1 | 1.2 | +16.7% |
| `-O3` clap_derive-4.5.32, CPU s | 0.9 | 1.1 | +21.3% |
| `-O3` html5ever-0.31.0, CPU s | 0.2 | 0.3 | +12.7% |
| `-O3` hyper-1.6.0, CPU s | 0.6 | 0.8 | +22.2% |
| `-O3` tokio-1.53.1, CPU s | 1.8 | 2.1 | +20.6% |
| `-O3` stm32f4-0.15.1, CPU s | 0.5 | 0.6 | +25.1% |
| `-O3` nalgebra-0.33.0, CPU s | 1.1 | 1.2 | +15.9% |
| `-O3` diesel-2.2.10, CPU s | 1.3 | 1.5 | +19.0% |
| `-O3` regex-automata-0.4.8, CPU s | 2.5 | 2.8 | +15.2% |
| `-O3` ripgrep-14.1.1, CPU s | 2.5 | 2.9 | +15.8% |
| `-O3` image-0.25.6, CPU s | 7.4 | 9.3 | +26.8% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 7.3 | 15.5 | +111.6% |
| `-O3` eza-0.21.2, CPU s | 2.3 | 3.3 | +42.6% |

19 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.85 | 98 | 169 |
| libc-0.2.172 | 0.09 | 0.22 | 0.42 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.17 | 0.52 | 69 | 240 |
| typenum-1.18.0 | 0.09 | 0.27 | 0.35 | 65 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.19 | 0.41 | 60 | 241 |
| serde-1.0.219 | 0.39 | 1.00 | 0.39 | 109 | 335 |
| serde_derive-1.0.219 | 0.46 | 1.10 | 0.42 | 123 | 325 |
| syn-2.0.101 | 0.29 | 0.96 | 0.30 | 93 | 314 |
| clap_derive-4.5.32 | 0.30 | 0.69 | 0.43 | 124 | 270 |
| html5ever-0.31.0 | 0.18 | 0.32 | 0.55 | 73 | 250 |
| hyper-1.6.0 | 0.24 | 0.64 | 0.38 | 89 | 297 |
| tokio-1.53.1 | 0.79 | 2.57 | 0.31 | 160 | 498 |
| stm32f4-0.15.1 | 0.49 | 1.90 | 0.26 | 129 | 476 |
| nalgebra-0.33.0 | 1.11 | 2.52 | 0.44 | 131 | 488 |
| diesel-2.2.10 | 1.23 | 3.97 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.54 | 1.68 | 0.32 | 127 | 398 |
| ripgrep-14.1.1 | 0.51 | 1.17 | 0.44 | 179 | 352 |
| image-0.25.6 | 0.95 | 2.57 | 0.37 | 205 | 521 |
| cranelift-codegen-0.119.0 | 2.08 | 5.62 | 0.37 | 370 | 848 |
| eza-0.21.2 | 0.69 | 1.43 | 0.48 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.17 | 0.33 | 0.51 | 0.5 | 0.7 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.38 | 0.40 | 1.3 | 2.4 |
| syn-2.0.101 | 4 | 0.24 | 0.40 | 0.60 | 0.8 | 1.5 |
| clap_derive-4.5.32 | 6 | 0.73 | 2.14 | 0.34 | 1.3 | 2.3 |
| html5ever-0.31.0 | 39 | 3.48 | 7.33 | 0.47 | 2.7 | 3.7 |
| hyper-1.6.0 | 31 | 3.01 | 6.79 | 0.44 | 2.1 | 3.8 |
| tokio-1.53.1 | 24 | 2.08 | 4.64 | 0.45 | 2.5 | 4.9 |
| stm32f4-0.15.1 | 23 | 1.64 | 3.55 | 0.46 | 2.2 | 4.4 |
| nalgebra-0.33.0 | 26 | 3.27 | 8.19 | 0.40 | 3.0 | 6.0 |
| diesel-2.2.10 | 16 | 2.66 | 6.74 | 0.39 | 4.0 | 8.7 |
| regex-automata-0.4.8 | 3 | 0.78 | 1.91 | 0.41 | 1.1 | 2.6 |
| ripgrep-14.1.1 | 37 | 5.44 | 12.49 | 0.44 | 3.2 | 5.6 |
| image-0.25.6 | 82 | 11.40 | 24.82 | 0.46 | 6.6 | 10.8 |
| cranelift-codegen-0.119.0 | 26 | 3.97 | 9.51 | 0.42 | 5.8 | 10.1 |
| eza-0.21.2 | 139 | 17.93 | 39.80 | 0.45 | 16.0 | 22.0 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.88 | 98 | 170 |
| libc-0.2.172 | 0.09 | 0.23 | 0.40 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.11 | 0.21 | 0.51 | 74 | 239 |
| typenum-1.18.0 | 0.09 | 0.28 | 0.33 | 67 | 219 |
| bitmaps-3.2.1 | 0.10 | 0.26 | 0.39 | 64 | 241 |
| serde-1.0.219 | 0.49 | 1.14 | 0.43 | 113 | 343 |
| serde_derive-1.0.219 | 1.65 | 4.30 | 0.38 | 130 | 345 |
| syn-2.0.101 | 1.24 | 3.47 | 0.36 | 100 | 324 |
| clap_derive-4.5.32 | 1.05 | 2.82 | 0.37 | 123 | 286 |
| html5ever-0.31.0 | 0.26 | 0.54 | 0.49 | 80 | 260 |
| hyper-1.6.0 | 0.76 | 1.86 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.14 | 5.58 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.65 | 2.15 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 1.24 | 3.40 | 0.37 | 142 | 536 |
| diesel-2.2.10 | 1.50 | 4.87 | 0.31 | 194 | 701 |
| regex-automata-0.4.8 | 2.82 | 6.85 | 0.41 | 146 | 437 |
| ripgrep-14.1.1 | 2.91 | 9.02 | 0.32 | 147 | 392 |
| image-0.25.6 | 9.35 | 28.80 | 0.32 | 297 | 685 |
| cranelift-codegen-0.119.0 | 15.47 | 27.73 | 0.56 | 377 | 898 |
| eza-0.21.2 | 3.32 | 6.39 | 0.52 | 172 | 479 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.41 | 0.46 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.51 | 1.43 | 0.36 | 2.5 | 5.6 |
| syn-2.0.101 | 4 | 0.68 | 1.24 | 0.54 | 1.8 | 4.2 |
| clap_derive-4.5.32 | 6 | 0.70 | 2.13 | 0.33 | 2.0 | 4.6 |
| html5ever-0.31.0 | 39 | 3.82 | 7.79 | 0.49 | 2.8 | 3.8 |
| hyper-1.6.0 | 31 | 4.97 | 11.12 | 0.45 | 3.0 | 6.0 |
| tokio-1.53.1 | 24 | 2.75 | 6.09 | 0.45 | 4.1 | 8.1 |
| stm32f4-0.15.1 | 23 | 1.74 | 4.01 | 0.43 | 2.4 | 5.0 |
| nalgebra-0.33.0 | 26 | 4.34 | 11.29 | 0.38 | 3.5 | 7.9 |
| diesel-2.2.10 | 16 | 2.66 | 7.21 | 0.37 | 4.2 | 10.1 |
| regex-automata-0.4.8 | 3 | 2.39 | 6.65 | 0.36 | 3.8 | 8.6 |
| ripgrep-14.1.1 | 37 | 16.24 | 35.84 | 0.45 | 8.7 | 21.1 |
| image-0.25.6 | 82 | 22.30 | 57.53 | 0.39 | 17.6 | 42.7 |
| cranelift-codegen-0.119.0 | 26 | 5.42 | 13.42 | 0.40 | 18.8 | 32.2 |
| eza-0.21.2 | 139 | 34.04 | 69.39 | 0.49 | 31.8 | 44.9 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
