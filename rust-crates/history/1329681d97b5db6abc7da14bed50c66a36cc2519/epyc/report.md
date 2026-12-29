# Compiling well-known crates

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.44× |
| Compiling at `-O3` | 2.58× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.89 | 99 | 169 |
| libc-0.2.172 | 0.11 | 0.29 | 0.40 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.11 | 0.20 | 0.55 | 69 | 240 |
| typenum-1.18.0 | 0.12 | 0.37 | 0.32 | 64 | 217 |
| bitmaps-3.2.1 | 0.10 | 0.26 | 0.39 | 59 | 241 |
| serde-1.0.219 | 0.53 | 1.30 | 0.40 | 108 | 333 |
| serde_derive-1.0.219 | 0.63 | 1.44 | 0.44 | 124 | 326 |
| syn-2.0.101 | 0.38 | 1.17 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.37 | 0.81 | 0.46 | 124 | 271 |
| html5ever-0.31.0 | 0.22 | 0.41 | 0.54 | 72 | 250 |
| hyper-1.6.0 | 0.31 | 0.77 | 0.40 | 88 | 297 |
| tokio-1.53.1 | 1.05 | 3.08 | 0.34 | 159 | 497 |
| stm32f4-0.15.1 | 0.73 | 2.54 | 0.29 | 128 | 476 |
| nalgebra-0.33.0 | 1.54 | 3.26 | 0.47 | 131 | 487 |
| diesel-2.2.10 | 1.66 | 5.55 | 0.30 | 184 | 680 |
| regex-automata-0.4.8 | 0.74 | 2.21 | 0.33 | 126 | 397 |
| ripgrep-14.1.1 | 0.63 | 1.47 | 0.43 | 179 | 351 |
| image-0.25.6 | 1.16 | 3.17 | 0.36 | 205 | 518 |
| cranelift-codegen-0.119.0 | 2.77 | 7.33 | 0.38 | 369 | 832 |
| eza-0.21.2 | 0.90 | 1.89 | 0.48 | 186 | 449 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.41 | 0.54 | 0.6 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.86 | 0.35 | 1.6 | 3.1 |
| syn-2.0.101 | 4 | 0.29 | 0.51 | 0.57 | 1.0 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.90 | 2.69 | 0.33 | 1.6 | 3.0 |
| html5ever-0.31.0 | 39 | 4.22 | 8.82 | 0.48 | 3.1 | 4.3 |
| hyper-1.6.0 | 31 | 3.75 | 8.12 | 0.46 | 2.6 | 4.6 |
| tokio-1.53.1 | 24 | 2.50 | 5.94 | 0.42 | 3.2 | 6.1 |
| stm32f4-0.15.1 | 23 | 2.11 | 4.64 | 0.45 | 2.9 | 5.8 |
| nalgebra-0.33.0 | 26 | 4.29 | 10.53 | 0.41 | 4.0 | 7.7 |
| diesel-2.2.10 | 16 | 3.39 | 8.57 | 0.40 | 5.1 | 11.6 |
| regex-automata-0.4.8 | 3 | 0.94 | 2.43 | 0.39 | 1.4 | 3.4 |
| ripgrep-14.1.1 | 37 | 7.03 | 15.36 | 0.46 | 4.0 | 6.9 |
| image-0.25.6 | 82 | 14.21 | 31.58 | 0.45 | 8.0 | 13.7 |
| cranelift-codegen-0.119.0 | 26 | 5.03 | 11.87 | 0.42 | 7.4 | 13.0 |
| eza-0.21.2 | 139 | 22.91 | 50.83 | 0.45 | 20.0 | 27.3 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.94 | 98 | 170 |
| libc-0.2.172 | 0.12 | 0.32 | 0.36 | 72 | 230 |
| unicode-normalization-0.1.24 | 0.14 | 0.26 | 0.51 | 74 | 242 |
| typenum-1.18.0 | 0.12 | 0.38 | 0.31 | 66 | 219 |
| bitmaps-3.2.1 | 0.13 | 0.34 | 0.39 | 63 | 241 |
| serde-1.0.219 | 0.67 | 1.47 | 0.45 | 112 | 343 |
| serde_derive-1.0.219 | 1.90 | 5.25 | 0.36 | 129 | 345 |
| syn-2.0.101 | 1.42 | 4.16 | 0.34 | 98 | 324 |
| clap_derive-4.5.32 | 1.18 | 3.35 | 0.35 | 123 | 286 |
| html5ever-0.31.0 | 0.33 | 0.65 | 0.50 | 79 | 260 |
| hyper-1.6.0 | 0.85 | 2.12 | 0.40 | 97 | 323 |
| tokio-1.53.1 | 2.37 | 6.11 | 0.39 | 172 | 513 |
| stm32f4-0.15.1 | 0.79 | 2.68 | 0.30 | 140 | 483 |
| nalgebra-0.33.0 | 1.67 | 4.31 | 0.39 | 143 | 536 |
| diesel-2.2.10 | 1.84 | 5.94 | 0.31 | 193 | 701 |
| regex-automata-0.4.8 | 3.23 | 7.53 | 0.43 | 145 | 437 |
| ripgrep-14.1.1 | 3.10 | 9.96 | 0.31 | 147 | 392 |
| image-0.25.6 | 9.86 | 32.28 | 0.31 | 296 | 685 |
| cranelift-codegen-0.119.0 | 9.89 | 31.60 | 0.31 | 375 | 916 |
| eza-0.21.2 | 3.02 | 7.44 | 0.41 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.26 | 0.50 | 0.51 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.65 | 1.89 | 0.35 | 2.9 | 7.0 |
| syn-2.0.101 | 4 | 0.79 | 1.46 | 0.54 | 2.1 | 5.1 |
| clap_derive-4.5.32 | 6 | 0.90 | 2.72 | 0.33 | 2.4 | 5.5 |
| html5ever-0.31.0 | 39 | 4.73 | 9.95 | 0.48 | 3.5 | 4.8 |
| hyper-1.6.0 | 31 | 5.70 | 12.77 | 0.45 | 3.6 | 6.7 |
| tokio-1.53.1 | 24 | 3.26 | 7.31 | 0.45 | 4.6 | 9.2 |
| stm32f4-0.15.1 | 23 | 2.05 | 4.63 | 0.44 | 2.9 | 6.0 |
| nalgebra-0.33.0 | 26 | 5.42 | 14.05 | 0.39 | 4.4 | 9.8 |
| diesel-2.2.10 | 16 | 3.37 | 8.54 | 0.39 | 5.4 | 11.7 |
| regex-automata-0.4.8 | 3 | 2.74 | 7.31 | 0.38 | 4.3 | 9.5 |
| ripgrep-14.1.1 | 37 | 17.98 | 38.95 | 0.46 | 9.5 | 23.1 |
| image-0.25.6 | 82 | 24.56 | 65.37 | 0.38 | 18.2 | 47.9 |
| cranelift-codegen-0.119.0 | 26 | 6.71 | 16.03 | 0.42 | 14.6 | 37.6 |
| eza-0.21.2 | 139 | 41.24 | 79.34 | 0.52 | 36.7 | 51.3 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
