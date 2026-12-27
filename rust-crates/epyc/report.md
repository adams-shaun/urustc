# Compiling well-known crates

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.70× |
| Compiling at `-O3` | 2.69× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.83 | 100 | 198 |
| libc-0.2.172 | 0.11 | 0.30 | 0.37 | 63 | 252 |
| unicode-normalization-0.1.24 | 0.10 | 0.22 | 0.46 | 64 | 269 |
| typenum-1.18.0 | 0.11 | 0.38 | 0.30 | 60 | 232 |
| bitmaps-3.2.1 | 0.09 | 0.26 | 0.36 | 54 | 269 |
| serde-1.0.219 | 0.50 | 1.34 | 0.38 | 104 | 373 |
| serde_derive-1.0.219 | 0.59 | 1.46 | 0.40 | 129 | 359 |
| syn-2.0.101 | 0.36 | 1.20 | 0.30 | 88 | 342 |
| clap_derive-4.5.32 | 0.36 | 0.86 | 0.42 | 129 | 304 |
| html5ever-0.31.0 | 0.21 | 0.42 | 0.50 | 68 | 276 |
| hyper-1.6.0 | 0.29 | 0.80 | 0.36 | 83 | 327 |
| tokio-1.53.1 | 0.97 | 3.16 | 0.31 | 156 | 540 |
| stm32f4-0.15.1 | 0.68 | 2.55 | 0.26 | 125 | 513 |
| nalgebra-0.33.0 | 1.37 | 3.28 | 0.42 | 128 | 526 |
| diesel-2.2.10 | 1.54 | 5.39 | 0.29 | 181 | 780 |
| regex-automata-0.4.8 | 0.67 | 2.24 | 0.30 | 121 | 431 |
| ripgrep-14.1.1 | 0.59 | 1.57 | 0.37 | 178 | 386 |
| image-0.25.6 | 1.09 | 3.31 | 0.33 | 199 | 552 |
| cranelift-codegen-0.119.0 | 2.64 | 9.32 | 0.28 | 366 | 870 |
| eza-0.21.2 | 0.86 | 1.95 | 0.44 | 188 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.43 | 0.51 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.62 | 2.00 | 0.31 | 1.5 | 3.2 |
| syn-2.0.101 | 4 | 0.25 | 0.53 | 0.47 | 1.0 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.85 | 2.88 | 0.30 | 1.5 | 3.1 |
| html5ever-0.31.0 | 39 | 4.00 | 9.43 | 0.42 | 3.0 | 4.4 |
| hyper-1.6.0 | 31 | 3.55 | 8.55 | 0.41 | 2.4 | 4.7 |
| tokio-1.53.1 | 24 | 2.44 | 6.39 | 0.38 | 2.9 | 6.3 |
| stm32f4-0.15.1 | 23 | 1.90 | 4.98 | 0.38 | 2.7 | 6.0 |
| nalgebra-0.33.0 | 26 | 4.02 | 11.06 | 0.36 | 3.8 | 8.0 |
| diesel-2.2.10 | 16 | 3.19 | 9.06 | 0.35 | 4.9 | 11.6 |
| regex-automata-0.4.8 | 3 | 0.92 | 2.66 | 0.35 | 1.3 | 3.5 |
| ripgrep-14.1.1 | 37 | 6.60 | 16.59 | 0.40 | 3.8 | 7.4 |
| image-0.25.6 | 82 | 13.38 | 33.78 | 0.40 | 7.7 | 14.1 |
| cranelift-codegen-0.119.0 | 26 | 4.73 | 12.61 | 0.38 | 7.3 | 15.6 |
| eza-0.21.2 | 139 | 21.78 | 53.89 | 0.40 | 18.9 | 27.8 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.93 | 100 | 199 |
| libc-0.2.172 | 0.12 | 0.31 | 0.37 | 66 | 250 |
| unicode-normalization-0.1.24 | 0.13 | 0.29 | 0.47 | 67 | 270 |
| typenum-1.18.0 | 0.12 | 0.38 | 0.30 | 62 | 235 |
| bitmaps-3.2.1 | 0.13 | 0.35 | 0.36 | 57 | 269 |
| serde-1.0.219 | 0.63 | 1.52 | 0.41 | 107 | 383 |
| serde_derive-1.0.219 | 1.84 | 5.60 | 0.33 | 126 | 379 |
| syn-2.0.101 | 1.44 | 4.38 | 0.33 | 94 | 353 |
| clap_derive-4.5.32 | 1.19 | 3.54 | 0.34 | 128 | 318 |
| html5ever-0.31.0 | 0.31 | 0.67 | 0.47 | 73 | 288 |
| hyper-1.6.0 | 0.82 | 2.14 | 0.38 | 91 | 355 |
| tokio-1.53.1 | 2.35 | 6.34 | 0.37 | 168 | 548 |
| stm32f4-0.15.1 | 0.74 | 2.70 | 0.27 | 134 | 523 |
| nalgebra-0.33.0 | 1.50 | 4.36 | 0.34 | 139 | 581 |
| diesel-2.2.10 | 1.75 | 6.10 | 0.29 | 188 | 808 |
| regex-automata-0.4.8 | 3.51 | 7.95 | 0.44 | 141 | 474 |
| ripgrep-14.1.1 | 3.22 | 10.83 | 0.30 | 157 | 429 |
| image-0.25.6 | 10.35 | 34.71 | 0.30 | 300 | 748 |
| cranelift-codegen-0.119.0 | 10.22 | 31.92 | 0.32 | 378 | 965 |
| eza-0.21.2 | 3.46 | 7.84 | 0.44 | 164 | 543 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.24 | 0.52 | 0.46 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.62 | 1.99 | 0.31 | 2.8 | 7.3 |
| syn-2.0.101 | 4 | 0.71 | 1.56 | 0.46 | 2.1 | 5.3 |
| clap_derive-4.5.32 | 6 | 0.84 | 2.86 | 0.29 | 2.3 | 5.8 |
| html5ever-0.31.0 | 39 | 4.48 | 10.44 | 0.43 | 3.1 | 5.0 |
| hyper-1.6.0 | 31 | 5.67 | 13.20 | 0.43 | 3.4 | 7.0 |
| tokio-1.53.1 | 24 | 3.04 | 7.75 | 0.39 | 4.5 | 9.7 |
| stm32f4-0.15.1 | 23 | 1.92 | 4.93 | 0.39 | 2.8 | 6.1 |
| nalgebra-0.33.0 | 26 | 5.24 | 14.73 | 0.36 | 4.0 | 10.1 |
| diesel-2.2.10 | 16 | 3.27 | 9.37 | 0.35 | 5.1 | 12.4 |
| regex-automata-0.4.8 | 3 | 2.73 | 8.83 | 0.31 | 4.5 | 9.7 |
| ripgrep-14.1.1 | 37 | 18.85 | 42.29 | 0.45 | 9.8 | 25.0 |
| image-0.25.6 | 82 | 24.57 | 68.30 | 0.36 | 18.8 | 49.7 |
| cranelift-codegen-0.119.0 | 26 | 6.49 | 16.78 | 0.39 | 15.3 | 38.3 |
| eza-0.21.2 | 139 | 41.00 | 83.80 | 0.49 | 36.6 | 52.8 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
