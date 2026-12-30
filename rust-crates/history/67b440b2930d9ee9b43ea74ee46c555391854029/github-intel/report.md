# Compiling well-known crates

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.45× |
| Compiling at `-O3` | 2.43× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.527× | 2.451× | -3.0% |
| Compiling at `-O3` | 2.653× | 2.425× | -8.6% |
| Standard library, CPU s | 33.3 | 31.2 | -6.2% |
| `-O3` serde_derive-1.0.219, CPU s | 1.8 | 2.0 | +12.5% |
| `-O3` syn-2.0.101, CPU s | 1.3 | 1.4 | +13.0% |
| `-O3` clap_derive-4.5.32, CPU s | 1.1 | 1.3 | +12.8% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 9.3 | 15.2 | +63.5% |
| `-O3` eza-0.21.2, CPU s | 2.8 | 3.4 | +21.0% |

35 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.90 | 99 | 169 |
| libc-0.2.172 | 0.10 | 0.23 | 0.41 | 69 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.17 | 0.54 | 69 | 240 |
| typenum-1.18.0 | 0.10 | 0.28 | 0.37 | 64 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.21 | 0.40 | 59 | 241 |
| serde-1.0.219 | 0.42 | 1.09 | 0.39 | 108 | 333 |
| serde_derive-1.0.219 | 0.53 | 1.26 | 0.42 | 123 | 326 |
| syn-2.0.101 | 0.33 | 1.00 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.33 | 0.71 | 0.46 | 124 | 271 |
| html5ever-0.31.0 | 0.19 | 0.35 | 0.53 | 72 | 249 |
| hyper-1.6.0 | 0.27 | 0.70 | 0.38 | 88 | 296 |
| tokio-1.53.1 | 0.85 | 2.75 | 0.31 | 161 | 497 |
| stm32f4-0.15.1 | 0.57 | 1.91 | 0.30 | 128 | 476 |
| nalgebra-0.33.0 | 1.25 | 2.72 | 0.46 | 132 | 488 |
| diesel-2.2.10 | 1.36 | 4.40 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.61 | 1.93 | 0.32 | 126 | 398 |
| ripgrep-14.1.1 | 0.55 | 1.30 | 0.43 | 178 | 351 |
| image-0.25.6 | 0.97 | 2.76 | 0.35 | 205 | 519 |
| cranelift-codegen-0.119.0 | 2.33 | 6.26 | 0.37 | 370 | 832 |
| eza-0.21.2 | 0.74 | 1.56 | 0.47 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.38 | 0.50 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.54 | 1.60 | 0.34 | 1.3 | 2.7 |
| syn-2.0.101 | 4 | 0.23 | 0.44 | 0.51 | 0.8 | 1.6 |
| clap_derive-4.5.32 | 6 | 0.75 | 2.38 | 0.31 | 1.3 | 2.6 |
| html5ever-0.31.0 | 39 | 3.28 | 7.31 | 0.45 | 2.5 | 3.6 |
| hyper-1.6.0 | 31 | 2.93 | 6.89 | 0.43 | 2.1 | 3.9 |
| tokio-1.53.1 | 24 | 2.01 | 4.98 | 0.40 | 2.5 | 5.3 |
| stm32f4-0.15.1 | 23 | 1.62 | 3.88 | 0.42 | 2.3 | 4.6 |
| nalgebra-0.33.0 | 26 | 3.35 | 8.56 | 0.39 | 3.2 | 6.2 |
| diesel-2.2.10 | 16 | 2.86 | 7.35 | 0.39 | 4.3 | 9.4 |
| regex-automata-0.4.8 | 3 | 0.78 | 2.13 | 0.37 | 1.2 | 3.0 |
| ripgrep-14.1.1 | 37 | 5.46 | 12.80 | 0.43 | 3.3 | 5.9 |
| image-0.25.6 | 82 | 11.45 | 26.20 | 0.44 | 6.6 | 11.2 |
| cranelift-codegen-0.119.0 | 26 | 4.00 | 10.15 | 0.39 | 6.1 | 10.5 |
| eza-0.21.2 | 139 | 18.57 | 42.81 | 0.43 | 16.4 | 22.9 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.94 | 98 | 170 |
| libc-0.2.172 | 0.10 | 0.23 | 0.42 | 73 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.49 | 74 | 239 |
| typenum-1.18.0 | 0.11 | 0.29 | 0.37 | 66 | 219 |
| bitmaps-3.2.1 | 0.11 | 0.29 | 0.39 | 64 | 241 |
| serde-1.0.219 | 0.55 | 1.28 | 0.43 | 112 | 346 |
| serde_derive-1.0.219 | 2.01 | 5.01 | 0.40 | 129 | 345 |
| syn-2.0.101 | 1.45 | 3.96 | 0.37 | 100 | 324 |
| clap_derive-4.5.32 | 1.26 | 3.22 | 0.39 | 122 | 287 |
| html5ever-0.31.0 | 0.30 | 0.60 | 0.50 | 80 | 260 |
| hyper-1.6.0 | 0.82 | 1.99 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.18 | 5.76 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.59 | 2.08 | 0.28 | 140 | 483 |
| nalgebra-0.33.0 | 1.39 | 3.69 | 0.38 | 143 | 536 |
| diesel-2.2.10 | 1.50 | 4.88 | 0.31 | 194 | 701 |
| regex-automata-0.4.8 | 3.20 | 7.21 | 0.44 | 145 | 437 |
| ripgrep-14.1.1 | 3.15 | 9.63 | 0.33 | 147 | 389 |
| image-0.25.6 | 10.12 | 30.95 | 0.33 | 297 | 684 |
| cranelift-codegen-0.119.0 | 15.19 | 30.27 | 0.50 | 376 | 916 |
| eza-0.21.2 | 3.44 | 7.05 | 0.49 | 172 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.46 | 0.47 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.60 | 0.35 | 2.8 | 6.4 |
| syn-2.0.101 | 4 | 0.76 | 1.40 | 0.54 | 2.0 | 4.7 |
| clap_derive-4.5.32 | 6 | 0.76 | 2.34 | 0.32 | 2.3 | 5.1 |
| html5ever-0.31.0 | 39 | 3.76 | 8.49 | 0.44 | 2.8 | 4.2 |
| hyper-1.6.0 | 31 | 5.01 | 11.39 | 0.44 | 3.0 | 5.9 |
| tokio-1.53.1 | 24 | 2.68 | 6.69 | 0.40 | 4.1 | 8.6 |
| stm32f4-0.15.1 | 23 | 1.69 | 3.96 | 0.43 | 2.3 | 4.8 |
| nalgebra-0.33.0 | 26 | 4.42 | 11.68 | 0.38 | 3.6 | 8.4 |
| diesel-2.2.10 | 16 | 2.83 | 7.30 | 0.39 | 4.5 | 10.0 |
| regex-automata-0.4.8 | 3 | 2.96 | 7.09 | 0.42 | 3.8 | 9.2 |
| ripgrep-14.1.1 | 37 | 17.05 | 37.16 | 0.46 | 9.0 | 20.8 |
| image-0.25.6 | 82 | 22.05 | 58.73 | 0.38 | 17.3 | 44.3 |
| cranelift-codegen-0.119.0 | 26 | 5.65 | 13.43 | 0.42 | 19.0 | 34.7 |
| eza-0.21.2 | 139 | 35.97 | 70.47 | 0.51 | 33.1 | 46.1 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
