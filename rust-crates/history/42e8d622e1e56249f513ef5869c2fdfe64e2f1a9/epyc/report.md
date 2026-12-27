# Compiling well-known crates

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.77× |
| Compiling at `-O3` | 2.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Coverage gained: `compile-O0: nalgebra-0.33.0`, `compile-O3: nalgebra-0.33.0`.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.823× | 2.780× | -1.5% |
| Compiling at `-O3` | 2.936× | 2.963× | +0.9% |
| Standard library, CPU s | 32.1 | 28.1 | -12.6% |
| `-O0` helloworld, CPU s | 0.0 | 0.0 | -15.1% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.1 | -19.0% |
| `-O0` typenum-1.18.0, CPU s | 0.1 | 0.1 | -25.0% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | -18.3% |
| `-O0` serde-1.0.219, CPU s | 0.5 | 0.4 | -15.7% |
| `-O0` serde_derive-1.0.219, CPU s | 0.6 | 0.5 | -15.8% |
| `-O0` syn-2.0.101, CPU s | 0.4 | 0.3 | -18.2% |
| `-O0` html5ever-0.31.0, CPU s | 0.2 | 0.2 | -16.1% |
| `-O0` hyper-1.6.0, CPU s | 0.3 | 0.3 | -17.7% |
| `-O0` tokio-1.53.1, CPU s | 1.0 | 0.8 | -20.3% |
| `-O0` stm32f4-0.15.1, CPU s | 0.7 | 0.6 | -16.5% |
| `-O0` regex-automata-0.4.8, CPU s | 0.7 | 0.6 | -11.7% |
| `-O0` image-0.25.6, CPU s | 1.1 | 0.9 | -14.8% |
| `-O3` helloworld, CPU s | 0.0 | 0.0 | -10.0% |
| `-O3` stm32f4-0.15.1, CPU s | 0.7 | 0.6 | -16.6% |
| `-O3` diesel-2.2.10, CPU s | 1.6 | 1.4 | -13.4% |
| `-O3` regex-automata-0.4.8, CPU s | 3.1 | 2.5 | -19.6% |
| `-O3` ripgrep-14.1.1, CPU s | 2.8 | 2.4 | -16.3% |
| `-O3` image-0.25.6, CPU s | 8.7 | 7.5 | -13.9% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 9.3 | 7.4 | -19.7% |
| `-O3` eza-0.21.2, CPU s | 2.8 | 2.3 | -14.8% |

17 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.86 | 99 | 198 |
| libc-0.2.172 | 0.09 | 0.25 | 0.34 | 63 | 252 |
| unicode-normalization-0.1.24 | 0.09 | 0.18 | 0.48 | 64 | 269 |
| typenum-1.18.0 | 0.09 | 0.31 | 0.30 | 61 | 232 |
| bitmaps-3.2.1 | 0.08 | 0.22 | 0.36 | 55 | 269 |
| serde-1.0.219 | 0.41 | 1.16 | 0.35 | 104 | 373 |
| serde_derive-1.0.219 | 0.49 | 1.26 | 0.39 | 125 | 359 |
| syn-2.0.101 | 0.29 | 1.04 | 0.28 | 88 | 342 |
| clap_derive-4.5.32 | 0.31 | 0.74 | 0.43 | 127 | 303 |
| html5ever-0.31.0 | 0.17 | 0.36 | 0.46 | 68 | 276 |
| hyper-1.6.0 | 0.25 | 0.70 | 0.36 | 83 | 327 |
| tokio-1.53.1 | 0.80 | 2.78 | 0.29 | 158 | 533 |
| stm32f4-0.15.1 | 0.56 | 2.10 | 0.27 | 125 | 513 |
| nalgebra-0.33.0 | 1.10 | 2.75 | 0.40 | 128 | 526 |
| diesel-2.2.10 | 1.28 | 4.51 | 0.28 | 181 | 781 |
| regex-automata-0.4.8 | 0.59 | 2.06 | 0.29 | 121 | 430 |
| ripgrep-14.1.1 | 0.52 | 1.36 | 0.38 | 181 | 386 |
| image-0.25.6 | 0.94 | 2.91 | 0.32 | 200 | 552 |
| cranelift-codegen-0.119.0 | 2.39 | 8.86 | 0.27 | 365 | 884 |
| eza-0.21.2 | 0.77 | 1.83 | 0.42 | 187 | 501 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.20 | 0.36 | 0.56 | 0.5 | 0.7 |
| serde_derive-1.0.219 | 5 | 0.54 | 1.69 | 0.32 | 1.3 | 2.7 |
| syn-2.0.101 | 4 | 0.23 | 0.46 | 0.50 | 0.8 | 1.7 |
| clap_derive-4.5.32 | 6 | 0.73 | 2.49 | 0.29 | 1.3 | 2.7 |
| html5ever-0.31.0 | 39 | 3.40 | 8.12 | 0.42 | 2.6 | 3.9 |
| hyper-1.6.0 | 31 | 2.98 | 7.53 | 0.40 | 2.2 | 4.1 |
| tokio-1.53.1 | 24 | 2.06 | 5.41 | 0.38 | 2.6 | 5.6 |
| stm32f4-0.15.1 | 23 | 1.69 | 4.24 | 0.40 | 2.3 | 5.1 |
| nalgebra-0.33.0 | 26 | 3.43 | 9.53 | 0.36 | 3.1 | 6.7 |
| diesel-2.2.10 | 16 | 2.69 | 7.62 | 0.35 | 4.1 | 9.8 |
| regex-automata-0.4.8 | 3 | 0.81 | 2.34 | 0.34 | 1.1 | 3.2 |
| ripgrep-14.1.1 | 37 | 5.69 | 14.67 | 0.39 | 3.3 | 6.6 |
| image-0.25.6 | 82 | 11.46 | 29.37 | 0.39 | 6.8 | 12.5 |
| cranelift-codegen-0.119.0 | 26 | 3.93 | 11.31 | 0.35 | 6.2 | 13.6 |
| eza-0.21.2 | 139 | 19.32 | 49.65 | 0.39 | 17.2 | 25.8 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.82 | 99 | 199 |
| libc-0.2.172 | 0.09 | 0.30 | 0.31 | 66 | 250 |
| unicode-normalization-0.1.24 | 0.11 | 0.25 | 0.44 | 68 | 270 |
| typenum-1.18.0 | 0.11 | 0.38 | 0.29 | 62 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.32 | 0.33 | 58 | 270 |
| serde-1.0.219 | 0.53 | 1.36 | 0.39 | 108 | 383 |
| serde_derive-1.0.219 | 1.63 | 5.27 | 0.31 | 124 | 379 |
| syn-2.0.101 | 1.19 | 4.13 | 0.29 | 95 | 352 |
| clap_derive-4.5.32 | 1.01 | 3.34 | 0.30 | 126 | 318 |
| html5ever-0.31.0 | 0.27 | 0.65 | 0.42 | 73 | 288 |
| hyper-1.6.0 | 0.70 | 2.04 | 0.34 | 92 | 355 |
| tokio-1.53.1 | 2.02 | 5.98 | 0.34 | 169 | 548 |
| stm32f4-0.15.1 | 0.60 | 2.16 | 0.28 | 135 | 523 |
| nalgebra-0.33.0 | 1.12 | 3.35 | 0.33 | 139 | 581 |
| diesel-2.2.10 | 1.36 | 4.80 | 0.28 | 188 | 808 |
| regex-automata-0.4.8 | 2.51 | 6.67 | 0.38 | 142 | 474 |
| ripgrep-14.1.1 | 2.38 | 8.97 | 0.27 | 150 | 428 |
| image-0.25.6 | 7.49 | 28.68 | 0.26 | 302 | 751 |
| cranelift-codegen-0.119.0 | 7.43 | 26.86 | 0.28 | 379 | 976 |
| eza-0.21.2 | 2.35 | 6.58 | 0.36 | 166 | 543 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.20 | 0.45 | 0.44 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.52 | 1.72 | 0.30 | 2.4 | 6.6 |
| syn-2.0.101 | 4 | 0.66 | 1.45 | 0.45 | 1.8 | 5.0 |
| clap_derive-4.5.32 | 6 | 0.78 | 2.58 | 0.30 | 2.0 | 5.3 |
| html5ever-0.31.0 | 39 | 4.14 | 10.04 | 0.41 | 3.1 | 4.8 |
| hyper-1.6.0 | 31 | 4.91 | 12.64 | 0.39 | 3.2 | 6.5 |
| tokio-1.53.1 | 24 | 2.67 | 6.92 | 0.39 | 3.9 | 8.7 |
| stm32f4-0.15.1 | 23 | 1.70 | 4.23 | 0.40 | 2.4 | 5.1 |
| nalgebra-0.33.0 | 26 | 4.08 | 12.05 | 0.34 | 3.5 | 8.0 |
| diesel-2.2.10 | 16 | 2.53 | 7.04 | 0.36 | 4.0 | 9.6 |
| regex-automata-0.4.8 | 3 | 2.29 | 7.43 | 0.31 | 3.5 | 8.0 |
| ripgrep-14.1.1 | 37 | 14.27 | 34.95 | 0.41 | 7.6 | 20.8 |
| image-0.25.6 | 82 | 18.95 | 55.83 | 0.34 | 14.3 | 41.0 |
| cranelift-codegen-0.119.0 | 26 | 4.99 | 13.31 | 0.38 | 11.3 | 31.2 |
| eza-0.21.2 | 139 | 30.20 | 70.06 | 0.43 | 29.2 | 44.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
