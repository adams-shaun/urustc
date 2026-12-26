# Compiling well-known crates

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.66× |
| Compiling at `-O3` | 2.66× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.87 | 100 | 199 |
| libc-0.2.172 | 0.13 | 0.36 | 0.35 | 65 | 252 |
| unicode-normalization-0.1.24 | 0.12 | 0.27 | 0.46 | 64 | 269 |
| typenum-1.18.0 | 0.16 | 0.49 | 0.32 | 60 | 232 |
| bitmaps-3.2.1 | 0.12 | 0.32 | 0.36 | 54 | 269 |
| serde-1.0.219 | 0.63 | 1.65 | 0.38 | 104 | 373 |
| serde_derive-1.0.219 | 0.72 | 1.82 | 0.40 | 128 | 359 |
| syn-2.0.101 | 0.44 | 1.48 | 0.30 | 87 | 342 |
| clap_derive-4.5.32 | 0.44 | 1.03 | 0.43 | 129 | 303 |
| html5ever-0.31.0 | 0.25 | 0.53 | 0.48 | 68 | 276 |
| hyper-1.6.0 | 0.37 | 1.03 | 0.36 | 83 | 327 |
| tokio-1.53.1 | 1.20 | 3.91 | 0.31 | 156 | 533 |
| stm32f4-0.15.1 | 0.84 | 2.91 | 0.29 | 124 | 513 |
| nalgebra-0.33.0 | 1.68 | 3.94 | 0.43 | 127 | 526 |
| diesel-2.2.10 | 1.86 | 6.34 | 0.29 | 181 | 781 |
| regex-automata-0.4.8 | 0.84 | 2.70 | 0.31 | 121 | 430 |
| ripgrep-14.1.1 | 0.73 | 1.93 | 0.38 | 180 | 386 |
| image-0.25.6 | 1.32 | 4.06 | 0.33 | 199 | 548 |
| cranelift-codegen-0.119.0 | 3.27 | 10.81 | 0.30 | 366 | 868 |
| eza-0.21.2 | 1.04 | 2.28 | 0.46 | 188 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.25 | 0.52 | 0.49 | 0.7 | 1.1 |
| serde_derive-1.0.219 | 5 | 0.76 | 2.51 | 0.30 | 1.8 | 3.9 |
| syn-2.0.101 | 4 | 0.31 | 0.65 | 0.48 | 1.1 | 2.4 |
| clap_derive-4.5.32 | 6 | 1.01 | 3.67 | 0.27 | 1.8 | 3.8 |
| html5ever-0.31.0 | 39 | 4.71 | 11.24 | 0.42 | 3.5 | 5.3 |
| hyper-1.6.0 | 31 | 4.28 | 10.34 | 0.41 | 2.9 | 5.8 |
| tokio-1.53.1 | 24 | 2.98 | 7.95 | 0.37 | 3.6 | 7.8 |
| stm32f4-0.15.1 | 23 | 2.27 | 6.08 | 0.37 | 3.2 | 7.1 |
| nalgebra-0.33.0 | 26 | 4.93 | 13.57 | 0.36 | 4.5 | 9.4 |
| diesel-2.2.10 | 16 | 3.88 | 11.30 | 0.34 | 5.9 | 13.9 |
| regex-automata-0.4.8 | 3 | 1.13 | 3.24 | 0.35 | 1.6 | 4.3 |
| ripgrep-14.1.1 | 37 | 8.10 | 19.83 | 0.41 | 4.7 | 8.8 |
| image-0.25.6 | 82 | 16.58 | 40.49 | 0.41 | 9.4 | 17.0 |
| cranelift-codegen-0.119.0 | 26 | 5.76 | 15.49 | 0.37 | 9.0 | 17.9 |
| eza-0.21.2 | 139 | 26.81 | 65.18 | 0.41 | 22.4 | 32.8 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.91 | 100 | 199 |
| libc-0.2.172 | 0.14 | 0.37 | 0.37 | 68 | 250 |
| unicode-normalization-0.1.24 | 0.16 | 0.34 | 0.47 | 66 | 270 |
| typenum-1.18.0 | 0.16 | 0.49 | 0.33 | 62 | 235 |
| bitmaps-3.2.1 | 0.15 | 0.43 | 0.36 | 58 | 269 |
| serde-1.0.219 | 0.78 | 1.86 | 0.42 | 108 | 383 |
| serde_derive-1.0.219 | 2.37 | 7.21 | 0.33 | 126 | 379 |
| syn-2.0.101 | 1.83 | 5.51 | 0.33 | 94 | 353 |
| clap_derive-4.5.32 | 1.58 | 4.61 | 0.34 | 128 | 318 |
| html5ever-0.31.0 | 0.38 | 0.84 | 0.45 | 73 | 289 |
| hyper-1.6.0 | 1.05 | 2.79 | 0.38 | 91 | 355 |
| tokio-1.53.1 | 2.96 | 7.90 | 0.37 | 168 | 548 |
| stm32f4-0.15.1 | 0.92 | 3.20 | 0.29 | 135 | 523 |
| nalgebra-0.33.0 | 1.82 | 5.22 | 0.35 | 139 | 581 |
| diesel-2.2.10 | 2.06 | 7.14 | 0.29 | 188 | 807 |
| regex-automata-0.4.8 | 4.44 | 10.12 | 0.44 | 141 | 473 |
| ripgrep-14.1.1 | 4.06 | 13.84 | 0.29 | 157 | 431 |
| image-0.25.6 | 12.98 | 42.76 | 0.30 | 301 | 749 |
| cranelift-codegen-0.119.0 | 12.99 | 39.82 | 0.33 | 378 | 986 |
| eza-0.21.2 | 4.36 | 9.87 | 0.44 | 165 | 543 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.29 | 0.61 | 0.48 | 0.7 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.75 | 2.49 | 0.30 | 3.5 | 9.2 |
| syn-2.0.101 | 4 | 0.85 | 2.17 | 0.39 | 2.6 | 6.5 |
| clap_derive-4.5.32 | 6 | 1.00 | 3.71 | 0.27 | 2.9 | 7.3 |
| html5ever-0.31.0 | 39 | 5.48 | 12.86 | 0.43 | 3.9 | 6.0 |
| hyper-1.6.0 | 31 | 7.06 | 16.61 | 0.42 | 4.2 | 8.6 |
| tokio-1.53.1 | 24 | 3.79 | 9.65 | 0.39 | 5.5 | 12.1 |
| stm32f4-0.15.1 | 23 | 2.30 | 6.01 | 0.38 | 3.3 | 7.2 |
| nalgebra-0.33.0 | 26 | 6.27 | 17.98 | 0.35 | 5.2 | 12.3 |
| diesel-2.2.10 | 16 | 3.83 | 11.29 | 0.34 | 6.1 | 14.6 |
| regex-automata-0.4.8 | 3 | 3.58 | 10.07 | 0.36 | 5.7 | 13.0 |
| ripgrep-14.1.1 | 37 | 24.02 | 53.68 | 0.45 | 12.3 | 31.6 |
| image-0.25.6 | 82 | 30.58 | 85.98 | 0.36 | 23.2 | 62.0 |
| cranelift-codegen-0.119.0 | 26 | 8.01 | 20.09 | 0.40 | 19.2 | 46.2 |
| eza-0.21.2 | 139 | 51.66 | 105.45 | 0.49 | 45.8 | 65.4 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
