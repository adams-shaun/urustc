# Compiling well-known crates

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.53× |
| Compiling at `-O3` | 2.65× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.84 | 98 | 169 |
| libc-0.2.172 | 0.10 | 0.25 | 0.39 | 65 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.19 | 0.50 | 66 | 240 |
| typenum-1.18.0 | 0.10 | 0.30 | 0.34 | 62 | 217 |
| bitmaps-3.2.1 | 0.09 | 0.23 | 0.38 | 56 | 241 |
| serde-1.0.219 | 0.46 | 1.18 | 0.39 | 104 | 335 |
| serde_derive-1.0.219 | 0.55 | 1.35 | 0.41 | 123 | 326 |
| syn-2.0.101 | 0.35 | 1.10 | 0.32 | 89 | 314 |
| clap_derive-4.5.32 | 0.34 | 0.75 | 0.45 | 124 | 271 |
| html5ever-0.31.0 | 0.19 | 0.38 | 0.51 | 69 | 249 |
| hyper-1.6.0 | 0.28 | 0.75 | 0.37 | 85 | 296 |
| tokio-1.53.1 | 0.93 | 3.02 | 0.31 | 157 | 498 |
| stm32f4-0.15.1 | 0.61 | 2.08 | 0.29 | 124 | 476 |
| nalgebra-0.33.0 | 1.30 | 2.95 | 0.44 | 128 | 488 |
| diesel-2.2.10 | 1.43 | 4.75 | 0.30 | 181 | 681 |
| regex-automata-0.4.8 | 0.66 | 2.09 | 0.32 | 122 | 397 |
| ripgrep-14.1.1 | 0.56 | 1.34 | 0.42 | 180 | 351 |
| image-0.25.6 | 0.98 | 2.82 | 0.35 | 201 | 519 |
| cranelift-codegen-0.119.0 | 2.31 | 6.26 | 0.37 | 365 | 839 |
| eza-0.21.2 | 0.74 | 1.58 | 0.47 | 189 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.40 | 0.48 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.58 | 1.71 | 0.34 | 1.4 | 2.9 |
| syn-2.0.101 | 4 | 0.25 | 0.47 | 0.52 | 0.9 | 1.8 |
| clap_derive-4.5.32 | 6 | 0.80 | 2.54 | 0.31 | 1.4 | 2.8 |
| html5ever-0.31.0 | 39 | 3.41 | 7.80 | 0.44 | 2.7 | 3.9 |
| hyper-1.6.0 | 31 | 3.05 | 7.29 | 0.42 | 2.2 | 4.2 |
| tokio-1.53.1 | 24 | 2.21 | 5.34 | 0.41 | 2.7 | 5.7 |
| stm32f4-0.15.1 | 23 | 1.74 | 4.20 | 0.41 | 2.4 | 5.1 |
| nalgebra-0.33.0 | 26 | 3.56 | 9.20 | 0.39 | 3.4 | 6.7 |
| diesel-2.2.10 | 16 | 3.00 | 7.83 | 0.38 | 4.5 | 10.2 |
| regex-automata-0.4.8 | 3 | 0.84 | 2.23 | 0.37 | 1.2 | 3.2 |
| ripgrep-14.1.1 | 37 | 5.79 | 13.60 | 0.43 | 3.5 | 6.2 |
| image-0.25.6 | 82 | 11.67 | 26.86 | 0.43 | 6.9 | 11.6 |
| cranelift-codegen-0.119.0 | 26 | 3.91 | 9.87 | 0.40 | 6.2 | 10.7 |
| eza-0.21.2 | 139 | 18.68 | 42.91 | 0.44 | 16.6 | 23.1 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.90 | 98 | 170 |
| libc-0.2.172 | 0.09 | 0.23 | 0.40 | 68 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.49 | 67 | 239 |
| typenum-1.18.0 | 0.10 | 0.29 | 0.36 | 64 | 219 |
| bitmaps-3.2.1 | 0.11 | 0.29 | 0.38 | 60 | 241 |
| serde-1.0.219 | 0.54 | 1.28 | 0.42 | 109 | 345 |
| serde_derive-1.0.219 | 1.78 | 4.99 | 0.36 | 126 | 344 |
| syn-2.0.101 | 1.28 | 3.96 | 0.32 | 95 | 324 |
| clap_derive-4.5.32 | 1.12 | 3.26 | 0.34 | 123 | 285 |
| html5ever-0.31.0 | 0.29 | 0.60 | 0.48 | 76 | 260 |
| hyper-1.6.0 | 0.78 | 1.99 | 0.39 | 93 | 323 |
| tokio-1.53.1 | 2.04 | 5.76 | 0.35 | 168 | 513 |
| stm32f4-0.15.1 | 0.57 | 2.03 | 0.28 | 136 | 483 |
| nalgebra-0.33.0 | 1.31 | 3.71 | 0.35 | 140 | 536 |
| diesel-2.2.10 | 1.43 | 4.82 | 0.30 | 190 | 701 |
| regex-automata-0.4.8 | 3.01 | 7.25 | 0.42 | 141 | 437 |
| ripgrep-14.1.1 | 2.90 | 9.89 | 0.29 | 147 | 391 |
| image-0.25.6 | 9.29 | 31.43 | 0.30 | 292 | 685 |
| cranelift-codegen-0.119.0 | 9.29 | 30.81 | 0.30 | 372 | 901 |
| eza-0.21.2 | 2.85 | 7.25 | 0.39 | 168 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.21 | 0.47 | 0.45 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.54 | 1.61 | 0.34 | 2.6 | 6.4 |
| syn-2.0.101 | 4 | 0.71 | 1.49 | 0.47 | 1.9 | 4.7 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.38 | 0.32 | 2.1 | 5.1 |
| html5ever-0.31.0 | 39 | 3.74 | 8.45 | 0.44 | 2.8 | 4.1 |
| hyper-1.6.0 | 31 | 4.83 | 11.34 | 0.43 | 3.0 | 6.1 |
| tokio-1.53.1 | 24 | 2.57 | 6.50 | 0.39 | 3.9 | 8.5 |
| stm32f4-0.15.1 | 23 | 1.63 | 3.88 | 0.42 | 2.2 | 4.7 |
| nalgebra-0.33.0 | 26 | 4.20 | 11.73 | 0.36 | 3.5 | 8.5 |
| diesel-2.2.10 | 16 | 2.79 | 7.30 | 0.38 | 4.4 | 9.9 |
| regex-automata-0.4.8 | 3 | 2.49 | 6.92 | 0.36 | 3.8 | 8.9 |
| ripgrep-14.1.1 | 37 | 16.22 | 38.28 | 0.42 | 8.7 | 21.3 |
| image-0.25.6 | 82 | 21.49 | 59.39 | 0.36 | 16.5 | 45.2 |
| cranelift-codegen-0.119.0 | 26 | 5.65 | 13.92 | 0.41 | 13.4 | 35.9 |
| eza-0.21.2 | 139 | 35.14 | 71.37 | 0.49 | 31.9 | 46.5 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
