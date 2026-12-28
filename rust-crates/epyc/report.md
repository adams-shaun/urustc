# Compiling well-known crates

Measured compiler: urustc at `85cf16510`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.55× |
| Compiling at `-O3` | 2.70× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Coverage lost: `compile-O0: eza-0.21.2`, `compile-O3: eza-0.21.2`.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates that fail

The speeds leave them out. They stay in the suite until they work. A compiler stops at its first errors, so others may follow these.

* **eza-0.21.2** at `-O0` and `-O3`
  * `error: hidden lifetime has no unique permitted choice (zerovec-0.10.4/src/map/borrowed.rs:214:10)`

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.96 | 98 | 169 |
| libc-0.2.172 | 0.08 | 0.24 | 0.35 | 64 | 231 |
| unicode-normalization-0.1.24 | 0.08 | 0.15 | 0.53 | 65 | 240 |
| typenum-1.18.0 | 0.08 | 0.25 | 0.33 | 62 | 217 |
| bitmaps-3.2.1 | 0.07 | 0.18 | 0.38 | 56 | 241 |
| serde-1.0.219 | 0.39 | 0.98 | 0.40 | 104 | 333 |
| serde_derive-1.0.219 | 0.47 | 1.06 | 0.45 | 123 | 326 |
| syn-2.0.101 | 0.26 | 0.86 | 0.30 | 88 | 314 |
| clap_derive-4.5.32 | 0.28 | 0.61 | 0.46 | 123 | 271 |
| html5ever-0.31.0 | 0.16 | 0.30 | 0.54 | 69 | 249 |
| hyper-1.6.0 | 0.23 | 0.60 | 0.39 | 85 | 297 |
| tokio-1.53.1 | 0.73 | 2.43 | 0.30 | 157 | 498 |
| stm32f4-0.15.1 | 0.50 | 1.85 | 0.27 | 125 | 476 |
| nalgebra-0.33.0 | 1.02 | 2.42 | 0.42 | 128 | 487 |
| diesel-2.2.10 | 1.21 | 3.88 | 0.31 | 181 | 681 |
| regex-automata-0.4.8 | 0.53 | 1.74 | 0.30 | 122 | 398 |
| ripgrep-14.1.1 | 0.48 | 1.15 | 0.41 | 178 | 351 |
| image-0.25.6 | 0.92 | 2.58 | 0.36 | 200 | 518 |
| cranelift-codegen-0.119.0 | 2.19 | 6.07 | 0.36 | 364 | 847 |
| eza-0.21.2 | fails | - | - | - | - |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.16 | 0.32 | 0.50 | 0.4 | 0.7 |
| serde_derive-1.0.219 | 5 | 0.48 | 1.37 | 0.35 | 1.2 | 2.3 |
| syn-2.0.101 | 4 | 0.22 | 0.44 | 0.50 | 0.8 | 1.5 |
| clap_derive-4.5.32 | 6 | 0.70 | 2.17 | 0.32 | 1.3 | 2.4 |
| html5ever-0.31.0 | 39 | 3.26 | 6.97 | 0.47 | 2.4 | 3.5 |
| hyper-1.6.0 | 31 | 3.05 | 6.70 | 0.46 | 2.1 | 3.7 |
| tokio-1.53.1 | 24 | 1.92 | 4.66 | 0.41 | 2.4 | 4.9 |
| stm32f4-0.15.1 | 23 | 1.65 | 3.55 | 0.46 | 2.2 | 4.4 |
| nalgebra-0.33.0 | 26 | 3.16 | 8.19 | 0.39 | 2.9 | 5.8 |
| diesel-2.2.10 | 16 | 2.51 | 6.46 | 0.39 | 3.8 | 8.4 |
| regex-automata-0.4.8 | 3 | 0.78 | 2.00 | 0.39 | 1.1 | 2.8 |
| ripgrep-14.1.1 | 37 | 5.46 | 12.21 | 0.45 | 3.1 | 5.5 |
| image-0.25.6 | 82 | 11.12 | 25.35 | 0.44 | 6.4 | 10.9 |
| cranelift-codegen-0.119.0 | 26 | 3.91 | 9.68 | 0.40 | 5.7 | 10.0 |
| eza-0.21.2 | 127 | 15.65 | 36.87 | 0.42 | 14.3 | 23.0 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.05 | 0.92 | 98 | 170 |
| libc-0.2.172 | 0.09 | 0.25 | 0.38 | 68 | 230 |
| unicode-normalization-0.1.24 | 0.11 | 0.22 | 0.50 | 68 | 240 |
| typenum-1.18.0 | 0.10 | 0.31 | 0.31 | 63 | 219 |
| bitmaps-3.2.1 | 0.10 | 0.27 | 0.37 | 59 | 241 |
| serde-1.0.219 | 0.52 | 1.18 | 0.44 | 109 | 343 |
| serde_derive-1.0.219 | 1.50 | 4.38 | 0.34 | 125 | 345 |
| syn-2.0.101 | 1.11 | 3.61 | 0.31 | 94 | 324 |
| clap_derive-4.5.32 | 0.94 | 2.78 | 0.34 | 123 | 285 |
| html5ever-0.31.0 | 0.25 | 0.54 | 0.46 | 75 | 260 |
| hyper-1.6.0 | 0.68 | 1.81 | 0.38 | 93 | 323 |
| tokio-1.53.1 | 1.94 | 5.25 | 0.37 | 169 | 513 |
| stm32f4-0.15.1 | 0.58 | 2.04 | 0.29 | 136 | 483 |
| nalgebra-0.33.0 | 1.20 | 3.41 | 0.35 | 140 | 536 |
| diesel-2.2.10 | 1.34 | 4.40 | 0.30 | 189 | 701 |
| regex-automata-0.4.8 | 2.58 | 6.34 | 0.41 | 141 | 437 |
| ripgrep-14.1.1 | 2.43 | 8.25 | 0.30 | 149 | 389 |
| image-0.25.6 | 7.23 | 25.90 | 0.28 | 292 | 685 |
| cranelift-codegen-0.119.0 | 7.26 | 24.38 | 0.30 | 372 | 903 |
| eza-0.21.2 | fails | - | - | - | - |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.41 | 0.46 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.52 | 1.49 | 0.35 | 2.3 | 5.8 |
| syn-2.0.101 | 4 | 0.66 | 1.35 | 0.49 | 1.7 | 4.3 |
| clap_derive-4.5.32 | 6 | 0.81 | 2.20 | 0.37 | 2.0 | 5.3 |
| html5ever-0.31.0 | 39 | 3.69 | 8.23 | 0.45 | 2.6 | 4.1 |
| hyper-1.6.0 | 31 | 4.64 | 10.98 | 0.42 | 2.9 | 5.9 |
| tokio-1.53.1 | 24 | 2.70 | 6.13 | 0.44 | 3.9 | 8.1 |
| stm32f4-0.15.1 | 23 | 1.63 | 3.79 | 0.43 | 2.3 | 4.7 |
| nalgebra-0.33.0 | 26 | 4.14 | 11.10 | 0.37 | 3.3 | 7.9 |
| diesel-2.2.10 | 16 | 2.61 | 6.73 | 0.39 | 4.1 | 9.2 |
| regex-automata-0.4.8 | 3 | 2.13 | 6.32 | 0.34 | 3.4 | 8.1 |
| ripgrep-14.1.1 | 37 | 14.28 | 33.44 | 0.43 | 7.6 | 18.6 |
| image-0.25.6 | 82 | 18.34 | 50.82 | 0.36 | 13.8 | 37.7 |
| cranelift-codegen-0.119.0 | 26 | 4.70 | 11.71 | 0.40 | 10.8 | 29.2 |
| eza-0.21.2 | 127 | 24.60 | 49.01 | 0.50 | 23.7 | 40.9 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449) · [Results](results.json)
