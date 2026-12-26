# Compiling well-known crates

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.71× |
| Compiling at `-O3` | 2.74× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.89 | 100 | 199 |
| libc-0.2.172 | 0.10 | 0.24 | 0.41 | 65 | 252 |
| unicode-normalization-0.1.24 | 0.09 | 0.19 | 0.46 | 64 | 269 |
| typenum-1.18.0 | 0.11 | 0.33 | 0.32 | 60 | 232 |
| bitmaps-3.2.1 | 0.09 | 0.24 | 0.37 | 54 | 269 |
| serde-1.0.219 | 0.43 | 1.18 | 0.36 | 104 | 373 |
| serde_derive-1.0.219 | 0.52 | 1.33 | 0.39 | 128 | 359 |
| syn-2.0.101 | 0.31 | 1.09 | 0.29 | 87 | 342 |
| clap_derive-4.5.32 | 0.32 | 0.77 | 0.41 | 129 | 303 |
| html5ever-0.31.0 | 0.19 | 0.38 | 0.48 | 68 | 278 |
| hyper-1.6.0 | 0.26 | 0.76 | 0.34 | 83 | 327 |
| tokio-1.53.1 | 0.86 | 2.96 | 0.29 | 156 | 534 |
| stm32f4-0.15.1 | 0.56 | 2.06 | 0.27 | 124 | 513 |
| nalgebra-0.33.0 | 1.17 | 2.93 | 0.40 | 127 | 526 |
| diesel-2.2.10 | 1.31 | 4.73 | 0.28 | 181 | 781 |
| regex-automata-0.4.8 | 0.61 | 2.12 | 0.29 | 121 | 430 |
| ripgrep-14.1.1 | 0.53 | 1.45 | 0.37 | 179 | 386 |
| image-0.25.6 | 0.97 | 3.04 | 0.32 | 199 | 552 |
| cranelift-codegen-0.119.0 | 2.36 | 7.95 | 0.30 | 365 | 882 |
| eza-0.21.2 | 0.75 | 1.71 | 0.44 | 189 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.18 | 0.41 | 0.44 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.52 | 1.77 | 0.30 | 1.3 | 2.8 |
| syn-2.0.101 | 4 | 0.23 | 0.46 | 0.49 | 0.8 | 1.7 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.67 | 0.28 | 1.3 | 2.8 |
| html5ever-0.31.0 | 39 | 3.33 | 7.92 | 0.42 | 2.5 | 3.8 |
| hyper-1.6.0 | 31 | 2.95 | 7.49 | 0.39 | 2.2 | 4.2 |
| tokio-1.53.1 | 24 | 1.98 | 5.59 | 0.35 | 2.5 | 5.7 |
| stm32f4-0.15.1 | 23 | 1.68 | 4.32 | 0.39 | 2.3 | 5.0 |
| nalgebra-0.33.0 | 26 | 3.34 | 9.33 | 0.36 | 3.2 | 6.8 |
| diesel-2.2.10 | 16 | 2.83 | 8.07 | 0.35 | 4.3 | 10.2 |
| regex-automata-0.4.8 | 3 | 0.77 | 2.42 | 0.32 | 1.1 | 3.2 |
| ripgrep-14.1.1 | 37 | 5.59 | 14.57 | 0.38 | 3.3 | 6.5 |
| image-0.25.6 | 82 | 11.13 | 28.87 | 0.39 | 6.6 | 12.1 |
| cranelift-codegen-0.119.0 | 26 | 3.93 | 10.90 | 0.36 | 6.2 | 12.7 |
| eza-0.21.2 | 139 | 18.29 | 46.73 | 0.39 | 16.5 | 24.4 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.94 | 99 | 199 |
| libc-0.2.172 | 0.09 | 0.26 | 0.37 | 68 | 250 |
| unicode-normalization-0.1.24 | 0.12 | 0.27 | 0.45 | 66 | 269 |
| typenum-1.18.0 | 0.11 | 0.35 | 0.32 | 61 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.33 | 0.33 | 58 | 270 |
| serde-1.0.219 | 0.57 | 1.41 | 0.41 | 108 | 383 |
| serde_derive-1.0.219 | 1.88 | 5.73 | 0.33 | 126 | 378 |
| syn-2.0.101 | 1.43 | 4.48 | 0.32 | 94 | 352 |
| clap_derive-4.5.32 | 1.23 | 3.64 | 0.34 | 128 | 318 |
| html5ever-0.31.0 | 0.29 | 0.66 | 0.44 | 73 | 288 |
| hyper-1.6.0 | 0.81 | 2.17 | 0.37 | 91 | 355 |
| tokio-1.53.1 | 2.20 | 6.32 | 0.35 | 168 | 548 |
| stm32f4-0.15.1 | 0.61 | 2.26 | 0.27 | 134 | 523 |
| nalgebra-0.33.0 | 1.33 | 4.05 | 0.33 | 139 | 581 |
| diesel-2.2.10 | 1.54 | 5.39 | 0.29 | 188 | 807 |
| regex-automata-0.4.8 | 3.50 | 8.20 | 0.43 | 141 | 474 |
| ripgrep-14.1.1 | 3.21 | 11.14 | 0.29 | 157 | 428 |
| image-0.25.6 | 10.45 | 35.73 | 0.29 | 301 | 749 |
| cranelift-codegen-0.119.0 | 10.27 | 32.58 | 0.32 | 378 | 962 |
| eza-0.21.2 | 3.44 | 7.94 | 0.43 | 165 | 542 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.21 | 0.51 | 0.42 | 0.5 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.54 | 1.84 | 0.30 | 2.7 | 7.3 |
| syn-2.0.101 | 4 | 0.65 | 1.52 | 0.43 | 2.0 | 5.3 |
| clap_derive-4.5.32 | 6 | 0.77 | 2.71 | 0.28 | 2.3 | 5.7 |
| html5ever-0.31.0 | 39 | 3.82 | 9.30 | 0.41 | 2.8 | 4.4 |
| hyper-1.6.0 | 31 | 5.15 | 12.56 | 0.41 | 3.1 | 6.5 |
| tokio-1.53.1 | 24 | 2.68 | 7.10 | 0.38 | 4.1 | 9.3 |
| stm32f4-0.15.1 | 23 | 1.69 | 4.40 | 0.38 | 2.4 | 5.3 |
| nalgebra-0.33.0 | 26 | 4.38 | 13.01 | 0.34 | 3.6 | 8.9 |
| diesel-2.2.10 | 16 | 2.96 | 8.42 | 0.35 | 4.7 | 11.2 |
| regex-automata-0.4.8 | 3 | 2.69 | 7.91 | 0.34 | 4.4 | 10.2 |
| ripgrep-14.1.1 | 37 | 17.72 | 40.87 | 0.43 | 9.5 | 24.7 |
| image-0.25.6 | 82 | 22.04 | 64.67 | 0.34 | 17.7 | 49.9 |
| cranelift-codegen-0.119.0 | 26 | 5.69 | 15.17 | 0.37 | 14.3 | 37.7 |
| eza-0.21.2 | 139 | 37.30 | 77.47 | 0.48 | 33.3 | 49.1 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
