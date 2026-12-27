# Compiling well-known crates

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.82× |
| Compiling at `-O3` | 2.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Coverage lost: `compile-O0: nalgebra-0.33.0`, `compile-O3: nalgebra-0.33.0`.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates that fail

The speeds leave them out. They stay in the suite until they work. A compiler stops at its first errors, so others may follow these.

* **nalgebra-0.33.0** at `-O0` and `-O3`
  * `error: associated type requires an unambiguous implementation (src/base/conversion.rs:558:60)`

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.88 | 99 | 199 |
| libc-0.2.172 | 0.11 | 0.33 | 0.32 | 63 | 252 |
| unicode-normalization-0.1.24 | 0.10 | 0.22 | 0.43 | 64 | 269 |
| typenum-1.18.0 | 0.13 | 0.42 | 0.30 | 61 | 232 |
| bitmaps-3.2.1 | 0.09 | 0.27 | 0.35 | 55 | 269 |
| serde-1.0.219 | 0.48 | 1.37 | 0.35 | 104 | 373 |
| serde_derive-1.0.219 | 0.58 | 1.49 | 0.39 | 125 | 359 |
| syn-2.0.101 | 0.36 | 1.23 | 0.29 | 88 | 342 |
| clap_derive-4.5.32 | 0.34 | 0.85 | 0.40 | 128 | 304 |
| html5ever-0.31.0 | 0.20 | 0.44 | 0.45 | 68 | 276 |
| hyper-1.6.0 | 0.30 | 0.90 | 0.34 | 83 | 327 |
| tokio-1.53.1 | 1.00 | 3.42 | 0.29 | 158 | 540 |
| stm32f4-0.15.1 | 0.67 | 2.29 | 0.29 | 125 | 513 |
| nalgebra-0.33.0 | fails | - | - | - | - |
| diesel-2.2.10 | 1.42 | 5.29 | 0.27 | 181 | 781 |
| regex-automata-0.4.8 | 0.67 | 2.33 | 0.29 | 121 | 431 |
| ripgrep-14.1.1 | 0.54 | 1.58 | 0.34 | 180 | 386 |
| image-0.25.6 | 1.11 | 3.27 | 0.34 | 200 | 549 |
| cranelift-codegen-0.119.0 | 2.36 | 8.95 | 0.26 | 365 | 876 |
| eza-0.21.2 | 0.74 | 1.79 | 0.41 | 187 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.43 | 0.45 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.96 | 0.33 | 1.6 | 3.2 |
| syn-2.0.101 | 4 | 0.27 | 0.55 | 0.49 | 1.0 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.82 | 2.76 | 0.30 | 1.5 | 3.0 |
| html5ever-0.31.0 | 39 | 3.91 | 9.30 | 0.42 | 3.0 | 4.5 |
| hyper-1.6.0 | 31 | 3.47 | 9.03 | 0.38 | 2.6 | 5.0 |
| tokio-1.53.1 | 24 | 2.42 | 6.61 | 0.37 | 3.1 | 6.8 |
| stm32f4-0.15.1 | 23 | 1.84 | 4.72 | 0.39 | 2.7 | 5.7 |
| nalgebra-0.33.0 | 26 | 3.74 | 10.75 | 0.35 | 2.4 | 7.8 |
| diesel-2.2.10 | 16 | 3.25 | 9.54 | 0.34 | 5.0 | 12.3 |
| regex-automata-0.4.8 | 3 | 0.84 | 2.69 | 0.31 | 1.3 | 3.6 |
| ripgrep-14.1.1 | 37 | 6.30 | 16.27 | 0.39 | 3.7 | 7.4 |
| image-0.25.6 | 82 | 12.90 | 32.92 | 0.39 | 7.6 | 14.1 |
| cranelift-codegen-0.119.0 | 26 | 4.65 | 12.99 | 0.36 | 7.0 | 14.9 |
| eza-0.21.2 | 139 | 20.11 | 49.26 | 0.41 | 18.0 | 25.9 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.05 | 0.06 | 0.88 | 99 | 199 |
| libc-0.2.172 | 0.10 | 0.28 | 0.34 | 66 | 250 |
| unicode-normalization-0.1.24 | 0.12 | 0.26 | 0.44 | 67 | 269 |
| typenum-1.18.0 | 0.11 | 0.37 | 0.29 | 62 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.35 | 0.33 | 58 | 270 |
| serde-1.0.219 | 0.54 | 1.40 | 0.39 | 108 | 383 |
| serde_derive-1.0.219 | 1.72 | 5.46 | 0.32 | 124 | 378 |
| syn-2.0.101 | 1.28 | 4.35 | 0.29 | 95 | 353 |
| clap_derive-4.5.32 | 1.02 | 3.27 | 0.31 | 126 | 318 |
| html5ever-0.31.0 | 0.26 | 0.62 | 0.43 | 74 | 288 |
| hyper-1.6.0 | 0.75 | 2.09 | 0.36 | 92 | 355 |
| tokio-1.53.1 | 2.13 | 6.45 | 0.33 | 169 | 548 |
| stm32f4-0.15.1 | 0.72 | 2.38 | 0.30 | 135 | 523 |
| nalgebra-0.33.0 | fails | - | - | - | - |
| diesel-2.2.10 | 1.57 | 5.71 | 0.27 | 188 | 807 |
| regex-automata-0.4.8 | 3.12 | 8.44 | 0.37 | 142 | 474 |
| ripgrep-14.1.1 | 2.84 | 10.87 | 0.26 | 152 | 428 |
| image-0.25.6 | 8.70 | 34.58 | 0.25 | 302 | 749 |
| cranelift-codegen-0.119.0 | 9.25 | 34.82 | 0.27 | 379 | 961 |
| eza-0.21.2 | 2.76 | 8.24 | 0.33 | 166 | 542 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.21 | 0.48 | 0.45 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.84 | 0.30 | 2.5 | 6.7 |
| syn-2.0.101 | 4 | 0.68 | 1.61 | 0.42 | 1.9 | 5.2 |
| clap_derive-4.5.32 | 6 | 0.74 | 2.45 | 0.30 | 2.0 | 5.3 |
| html5ever-0.31.0 | 39 | 4.06 | 9.69 | 0.42 | 2.9 | 4.7 |
| hyper-1.6.0 | 31 | 5.12 | 12.74 | 0.40 | 3.3 | 6.6 |
| tokio-1.53.1 | 24 | 2.67 | 7.35 | 0.36 | 3.9 | 9.2 |
| stm32f4-0.15.1 | 23 | 1.83 | 4.77 | 0.38 | 2.6 | 5.7 |
| nalgebra-0.33.0 | 26 | 4.61 | 14.24 | 0.32 | 2.6 | 9.5 |
| diesel-2.2.10 | 16 | 3.03 | 8.46 | 0.36 | 4.8 | 11.4 |
| regex-automata-0.4.8 | 3 | 2.49 | 8.05 | 0.31 | 3.9 | 10.6 |
| ripgrep-14.1.1 | 37 | 16.28 | 42.34 | 0.38 | 8.8 | 25.0 |
| image-0.25.6 | 82 | 22.44 | 68.76 | 0.33 | 16.8 | 51.6 |
| cranelift-codegen-0.119.0 | 26 | 5.56 | 16.14 | 0.34 | 13.2 | 39.0 |
| eza-0.21.2 | 139 | 34.26 | 82.84 | 0.41 | 32.3 | 52.3 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
