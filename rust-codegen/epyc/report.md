# Rust code generation against rustc

Measured compiler: urustc at `0eaa909ab`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.23× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.43× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.7 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 493.8 | 411.9 | 1.20 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 542.1 | 146.7 | 3.70 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 1,005.4 | 352.1 | 2.86 | 6,702.5 | 3,629.2 | 1.85 |
| rows | 167.2 | 59.4 | 2.81 | 1,370.9 | 859.6 | 1.59 |
| tree | 346.0 | 114.4 | 3.02 | 2,386.7 | 1,328.8 | 1.80 |
| lookup | 508.7 | 317.7 | 1.60 | 5,453.0 | 3,332.4 | 1.64 |
| active | 395.0 | 278.0 | 1.42 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 71.6 | 51.6 | 1.39 | 2,419.9 | 2,324.5 | 1.04 |
| hash | 54.1 | 134.6 | 0.40 | 826.9 | 1,559.7 | 0.53 |
| undo | 38.1 | 25.5 | 1.50 | 1,123.6 | 256.2 | 4.39 |
| journal | 31.2 | 27.8 | 1.12 | 1,327.8 | 286.0 | 4.64 |
| journal-call | 31.6 | 28.1 | 1.12 | 1,328.6 | 286.8 | 4.63 |
| table | 0.7 | 0.7 | 1.07 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 109.7 | 163.0 | 0.67 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 34.0 | 98.6 | 0.34 | 317.8 | 667.1 | 0.48 |
| lowering-contains | 49.1 | 47.2 | 1.04 | 293.9 | 474.8 | 0.62 |
| lowering-words | 35.9 | 13.5 | 2.65 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 17.1 | 9.7 | 1.77 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 34.9 | 33.7 | 1.04 | 269.0 | 241.5 | 1.11 |
| lowering-library | 16.7 | 7.6 | 2.20 | 102.7 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.6 | 25.6 | 1.00 | - | - | - |
| minimal | 50.2 | 54.8 | 0.92 | 170.3 | 321.9 | 0.53 |
| bench | 98.0 | 132.3 | 0.74 | 298.6 | 406.9 | 0.73 |
| journal | 63.7 | 75.5 | 0.84 | 203.7 | 338.8 | 0.60 |
| journal-call | 64.3 | 76.1 | 0.85 | 203.7 | 338.8 | 0.60 |
| table | 71.2 | 95.2 | 0.75 | 183.4 | 333.3 | 0.55 |
| lowering | 120.1 | 185.5 | 0.65 | 377.4 | 469.3 | 0.80 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 1.00 | 0.3 | 0.3 | 0.95 |
| control | 110.1 | 110.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 13.6 | 14.0 | 0.97 | 193.5 | 196.3 | 0.99 |
| empty | 18.3 | 20.1 | 0.91 | 365.8 | 324.5 | 1.13 |
| rows | 27.1 | 25.6 | 1.06 | 454.2 | 444.0 | 1.02 |
| tree | 50.7 | 49.2 | 1.03 | 765.9 | 744.2 | 1.03 |
| lookup | 25.9 | 28.5 | 0.91 | 438.8 | 429.2 | 1.02 |
| active | 22.2 | 26.4 | 0.84 | 426.2 | 465.4 | 0.92 |
| snapshot | 42.2 | 41.8 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 28.3 | 18.0 | 1.57 | 537.0 | 316.6 | 1.70 |
| undo | 18.2 | 16.9 | 1.08 | 163.6 | 160.6 | 1.02 |
| journal | 17.1 | 14.4 | 1.19 | 160.8 | 160.4 | 1.00 |
| journal-call | 17.1 | 14.6 | 1.17 | 161.2 | 161.2 | 1.00 |
| table | 0.7 | 0.7 | 0.97 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 34.1 | 32.7 | 1.04 | 132.0 | 120.1 | 1.10 |
| lowering-insert | 14.1 | 13.0 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.9 | 6.8 | 0.71 | 89.7 | 102.0 | 0.88 |
| lowering-words | 2.6 | 3.2 | 0.81 | 37.2 | 46.8 | 0.80 |
| lowering-tree | 3.9 | 5.2 | 0.74 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.3 | 5.7 | 1.09 | 50.4 | 45.7 | 1.10 |
| lowering-library | 3.3 | 3.1 | 1.05 | 23.1 | 21.9 | 1.05 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 28.7 | 26.6 | 1.08 | - | - | - |
| minimal | 51.9 | 56.7 | 0.92 | 169.6 | 321.5 | 0.53 |
| bench | 200.5 | 439.9 | 0.46 | 212.5 | 351.2 | 0.61 |
| journal | 83.0 | 115.5 | 0.72 | 181.4 | 328.2 | 0.55 |
| journal-call | 83.5 | 116.6 | 0.72 | 181.4 | 328.3 | 0.55 |
| table | 71.4 | 102.9 | 0.69 | 180.4 | 332.4 | 0.54 |
| lowering | 361.0 | 694.5 | 0.52 | 244.0 | 372.4 | 0.66 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52355717171) · [Results](results.json)
