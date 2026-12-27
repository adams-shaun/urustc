# Compiling well-known crates

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.74× |
| Compiling at `-O3` | 2.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.713× | 2.739× | +1.0% |
| Compiling at `-O3` | 2.744× | 2.876× | +4.8% |
| Standard library, CPU s | 24.7 | 30.4 | +23.1% |
| `-O3` regex-automata-0.4.8, CPU s | 3.5 | 3.1 | -11.4% |
| `-O3` image-0.25.6, CPU s | 10.4 | 9.3 | -10.9% |
| `-O3` eza-0.21.2, CPU s | 3.4 | 2.9 | -15.8% |

37 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.88 | 99 | 199 |
| libc-0.2.172 | 0.10 | 0.25 | 0.38 | 63 | 252 |
| unicode-normalization-0.1.24 | 0.09 | 0.20 | 0.44 | 64 | 269 |
| typenum-1.18.0 | 0.10 | 0.33 | 0.31 | 61 | 232 |
| bitmaps-3.2.1 | 0.08 | 0.25 | 0.33 | 55 | 269 |
| serde-1.0.219 | 0.44 | 1.21 | 0.36 | 104 | 373 |
| serde_derive-1.0.219 | 0.54 | 1.39 | 0.39 | 125 | 359 |
| syn-2.0.101 | 0.32 | 1.13 | 0.28 | 88 | 342 |
| clap_derive-4.5.32 | 0.33 | 0.80 | 0.41 | 127 | 304 |
| html5ever-0.31.0 | 0.18 | 0.39 | 0.46 | 68 | 276 |
| hyper-1.6.0 | 0.27 | 0.77 | 0.35 | 83 | 327 |
| tokio-1.53.1 | 0.90 | 2.96 | 0.30 | 158 | 540 |
| stm32f4-0.15.1 | 0.55 | 2.04 | 0.27 | 125 | 512 |
| nalgebra-0.33.0 | 1.24 | 2.94 | 0.42 | 129 | 526 |
| diesel-2.2.10 | 1.38 | 4.83 | 0.29 | 181 | 781 |
| regex-automata-0.4.8 | 0.64 | 2.17 | 0.29 | 121 | 430 |
| ripgrep-14.1.1 | 0.54 | 1.47 | 0.37 | 178 | 385 |
| image-0.25.6 | 1.00 | 3.13 | 0.32 | 200 | 552 |
| cranelift-codegen-0.119.0 | 2.38 | 7.95 | 0.30 | 365 | 869 |
| eza-0.21.2 | 0.75 | 1.73 | 0.43 | 187 | 501 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.42 | 0.45 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.80 | 0.31 | 1.4 | 2.9 |
| syn-2.0.101 | 4 | 0.23 | 0.51 | 0.45 | 0.8 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.76 | 0.27 | 1.4 | 2.9 |
| html5ever-0.31.0 | 39 | 3.43 | 8.18 | 0.42 | 2.6 | 3.9 |
| hyper-1.6.0 | 31 | 2.92 | 7.50 | 0.39 | 2.2 | 4.3 |
| tokio-1.53.1 | 24 | 2.05 | 5.53 | 0.37 | 2.6 | 5.7 |
| stm32f4-0.15.1 | 23 | 1.61 | 4.29 | 0.38 | 2.2 | 5.0 |
| nalgebra-0.33.0 | 26 | 3.27 | 9.22 | 0.35 | 3.2 | 6.8 |
| diesel-2.2.10 | 16 | 2.85 | 8.26 | 0.35 | 4.4 | 10.4 |
| regex-automata-0.4.8 | 3 | 0.77 | 2.49 | 0.31 | 1.2 | 3.4 |
| ripgrep-14.1.1 | 37 | 5.68 | 14.62 | 0.39 | 3.4 | 6.6 |
| image-0.25.6 | 82 | 11.34 | 29.35 | 0.39 | 6.7 | 12.4 |
| cranelift-codegen-0.119.0 | 26 | 3.95 | 11.06 | 0.36 | 6.2 | 12.7 |
| eza-0.21.2 | 139 | 18.22 | 46.59 | 0.39 | 16.3 | 24.3 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.84 | 98 | 199 |
| libc-0.2.172 | 0.10 | 0.26 | 0.39 | 66 | 249 |
| unicode-normalization-0.1.24 | 0.11 | 0.27 | 0.43 | 66 | 270 |
| typenum-1.18.0 | 0.10 | 0.32 | 0.32 | 62 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.32 | 0.33 | 58 | 269 |
| serde-1.0.219 | 0.54 | 1.38 | 0.39 | 108 | 383 |
| serde_derive-1.0.219 | 1.84 | 5.72 | 0.32 | 124 | 379 |
| syn-2.0.101 | 1.34 | 4.48 | 0.30 | 94 | 352 |
| clap_derive-4.5.32 | 1.14 | 3.64 | 0.31 | 126 | 318 |
| html5ever-0.31.0 | 0.28 | 0.66 | 0.42 | 74 | 288 |
| hyper-1.6.0 | 0.77 | 2.15 | 0.36 | 92 | 355 |
| tokio-1.53.1 | 2.16 | 6.44 | 0.34 | 169 | 548 |
| stm32f4-0.15.1 | 0.63 | 2.24 | 0.28 | 135 | 523 |
| nalgebra-0.33.0 | 1.35 | 4.00 | 0.34 | 140 | 580 |
| diesel-2.2.10 | 1.51 | 5.29 | 0.29 | 189 | 807 |
| regex-automata-0.4.8 | 3.10 | 8.14 | 0.38 | 140 | 477 |
| ripgrep-14.1.1 | 2.94 | 11.08 | 0.26 | 151 | 428 |
| image-0.25.6 | 9.31 | 35.53 | 0.26 | 302 | 749 |
| cranelift-codegen-0.119.0 | 9.32 | 32.65 | 0.29 | 371 | 978 |
| eza-0.21.2 | 2.90 | 7.87 | 0.37 | 166 | 543 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.50 | 0.44 | 0.5 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.80 | 0.31 | 2.7 | 7.2 |
| syn-2.0.101 | 4 | 0.72 | 1.56 | 0.46 | 1.9 | 5.3 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.66 | 0.28 | 2.2 | 5.7 |
| html5ever-0.31.0 | 39 | 3.81 | 9.30 | 0.41 | 2.8 | 4.5 |
| hyper-1.6.0 | 31 | 4.89 | 12.49 | 0.39 | 3.0 | 6.5 |
| tokio-1.53.1 | 24 | 2.63 | 7.04 | 0.37 | 4.0 | 9.3 |
| stm32f4-0.15.1 | 23 | 1.68 | 4.32 | 0.39 | 2.3 | 5.2 |
| nalgebra-0.33.0 | 26 | 4.34 | 13.07 | 0.33 | 3.6 | 8.8 |
| diesel-2.2.10 | 16 | 2.86 | 8.12 | 0.35 | 4.5 | 10.8 |
| regex-automata-0.4.8 | 3 | 2.56 | 7.86 | 0.33 | 3.9 | 10.2 |
| ripgrep-14.1.1 | 37 | 16.53 | 41.12 | 0.40 | 8.7 | 24.8 |
| image-0.25.6 | 82 | 21.13 | 64.53 | 0.33 | 16.5 | 49.5 |
| cranelift-codegen-0.119.0 | 26 | 5.41 | 14.99 | 0.36 | 13.3 | 37.7 |
| eza-0.21.2 | 139 | 35.27 | 76.54 | 0.46 | 32.0 | 48.6 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
