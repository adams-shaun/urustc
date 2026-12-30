# Compiling well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.51× |
| Compiling at `-O3` | 2.47× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.90 | 98 | 169 |
| libc-0.2.172 | 0.10 | 0.26 | 0.39 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.10 | 0.20 | 0.49 | 69 | 240 |
| typenum-1.18.0 | 0.12 | 0.34 | 0.35 | 65 | 217 |
| bitmaps-3.2.1 | 0.09 | 0.24 | 0.39 | 60 | 241 |
| serde-1.0.219 | 0.48 | 1.30 | 0.37 | 109 | 333 |
| serde_derive-1.0.219 | 0.65 | 1.43 | 0.46 | 123 | 326 |
| syn-2.0.101 | 0.37 | 1.12 | 0.33 | 93 | 314 |
| clap_derive-4.5.32 | 0.38 | 0.82 | 0.46 | 123 | 270 |
| html5ever-0.31.0 | 0.21 | 0.42 | 0.50 | 73 | 250 |
| hyper-1.6.0 | 0.30 | 0.80 | 0.38 | 88 | 297 |
| tokio-1.53.1 | 1.03 | 3.22 | 0.32 | 160 | 498 |
| stm32f4-0.15.1 | 0.64 | 2.30 | 0.28 | 129 | 476 |
| nalgebra-0.33.0 | 1.41 | 3.16 | 0.45 | 131 | 487 |
| diesel-2.2.10 | 1.47 | 5.11 | 0.29 | 186 | 681 |
| regex-automata-0.4.8 | 0.70 | 2.19 | 0.32 | 127 | 398 |
| ripgrep-14.1.1 | 0.62 | 1.43 | 0.44 | 177 | 352 |
| image-0.25.6 | 1.15 | 3.35 | 0.34 | 205 | 518 |
| cranelift-codegen-0.119.0 | 2.76 | 7.43 | 0.37 | 370 | 835 |
| eza-0.21.2 | 0.84 | 1.80 | 0.46 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.20 | 0.41 | 0.49 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.62 | 1.92 | 0.32 | 1.5 | 3.2 |
| syn-2.0.101 | 4 | 0.25 | 0.47 | 0.53 | 0.9 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.87 | 2.82 | 0.31 | 1.5 | 3.1 |
| html5ever-0.31.0 | 39 | 3.90 | 8.43 | 0.46 | 2.8 | 4.3 |
| hyper-1.6.0 | 31 | 3.57 | 8.01 | 0.45 | 2.5 | 4.6 |
| tokio-1.53.1 | 24 | 2.40 | 6.07 | 0.40 | 3.0 | 6.4 |
| stm32f4-0.15.1 | 23 | 1.86 | 4.53 | 0.41 | 2.6 | 5.5 |
| nalgebra-0.33.0 | 26 | 3.85 | 10.03 | 0.38 | 3.6 | 7.3 |
| diesel-2.2.10 | 16 | 3.21 | 8.23 | 0.39 | 4.8 | 10.8 |
| regex-automata-0.4.8 | 3 | 0.84 | 2.44 | 0.34 | 1.3 | 3.4 |
| ripgrep-14.1.1 | 37 | 6.32 | 14.38 | 0.44 | 3.6 | 6.5 |
| image-0.25.6 | 82 | 13.30 | 31.62 | 0.42 | 7.6 | 13.5 |
| cranelift-codegen-0.119.0 | 26 | 4.90 | 11.73 | 0.42 | 6.9 | 12.4 |
| eza-0.21.2 | 139 | 22.17 | 47.79 | 0.46 | 18.3 | 25.2 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.89 | 98 | 170 |
| libc-0.2.172 | 0.11 | 0.29 | 0.39 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.13 | 0.26 | 0.51 | 74 | 239 |
| typenum-1.18.0 | 0.13 | 0.38 | 0.35 | 66 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.32 | 0.38 | 64 | 241 |
| serde-1.0.219 | 0.62 | 1.43 | 0.43 | 113 | 343 |
| serde_derive-1.0.219 | 2.11 | 5.52 | 0.38 | 130 | 345 |
| syn-2.0.101 | 1.55 | 4.30 | 0.36 | 100 | 324 |
| clap_derive-4.5.32 | 1.37 | 3.49 | 0.39 | 123 | 285 |
| html5ever-0.31.0 | 0.32 | 0.66 | 0.48 | 80 | 260 |
| hyper-1.6.0 | 0.87 | 2.20 | 0.39 | 97 | 323 |
| tokio-1.53.1 | 2.38 | 6.32 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.76 | 2.49 | 0.31 | 140 | 483 |
| nalgebra-0.33.0 | 1.52 | 4.19 | 0.36 | 143 | 536 |
| diesel-2.2.10 | 1.72 | 5.82 | 0.30 | 194 | 701 |
| regex-automata-0.4.8 | 3.44 | 8.15 | 0.42 | 146 | 437 |
| ripgrep-14.1.1 | 3.29 | 10.51 | 0.31 | 147 | 392 |
| image-0.25.6 | 11.15 | 33.98 | 0.33 | 297 | 684 |
| cranelift-codegen-0.119.0 | 16.13 | 32.55 | 0.50 | 377 | 918 |
| eza-0.21.2 | 3.70 | 7.41 | 0.50 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.51 | 0.45 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.62 | 1.79 | 0.34 | 3.0 | 7.0 |
| syn-2.0.101 | 4 | 0.78 | 1.56 | 0.50 | 2.1 | 5.0 |
| clap_derive-4.5.32 | 6 | 0.89 | 2.59 | 0.34 | 2.5 | 5.5 |
| html5ever-0.31.0 | 39 | 4.36 | 9.86 | 0.44 | 3.1 | 4.7 |
| hyper-1.6.0 | 31 | 5.76 | 12.90 | 0.45 | 3.6 | 6.9 |
| tokio-1.53.1 | 24 | 3.10 | 7.29 | 0.43 | 4.5 | 9.6 |
| stm32f4-0.15.1 | 23 | 2.02 | 4.54 | 0.44 | 2.8 | 5.8 |
| nalgebra-0.33.0 | 26 | 4.92 | 13.10 | 0.38 | 4.1 | 9.5 |
| diesel-2.2.10 | 16 | 3.29 | 8.28 | 0.40 | 5.0 | 11.6 |
| regex-automata-0.4.8 | 3 | 2.80 | 8.90 | 0.31 | 4.4 | 9.6 |
| ripgrep-14.1.1 | 37 | 18.08 | 40.88 | 0.44 | 9.6 | 23.0 |
| image-0.25.6 | 82 | 25.07 | 65.02 | 0.39 | 19.8 | 48.5 |
| cranelift-codegen-0.119.0 | 26 | 5.89 | 14.79 | 0.40 | 20.5 | 37.5 |
| eza-0.21.2 | 139 | 38.04 | 77.62 | 0.49 | 34.5 | 49.4 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
