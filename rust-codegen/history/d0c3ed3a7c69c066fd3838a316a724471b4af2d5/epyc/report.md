# Rust code generation against rustc

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.25× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.42× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0eaa909ab` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.229× | 1.253× | +2.0% |
| Generated code at `-O0` | 0.710× | 0.707× | -0.5% |
| Compiling at `-O3` | 1.425× | 1.422× | -0.2% |
| Generated code at `-O3` | 1.002× | 1.002× | +0.1% |
| Standard library, CPU s | 36.2 | 37.7 | +4.2% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.7 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 513.5 | 411.9 | 1.25 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 542.2 | 146.0 | 3.71 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 1,004.3 | 341.5 | 2.94 | 6,702.5 | 3,629.2 | 1.85 |
| rows | 167.4 | 59.3 | 2.82 | 1,370.9 | 859.6 | 1.59 |
| tree | 345.0 | 114.4 | 3.01 | 2,386.7 | 1,328.8 | 1.80 |
| lookup | 508.9 | 317.6 | 1.60 | 5,453.0 | 3,332.4 | 1.64 |
| active | 395.5 | 277.5 | 1.43 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 68.8 | 49.7 | 1.38 | 2,419.9 | 2,324.5 | 1.04 |
| hash | 53.9 | 136.6 | 0.39 | 826.9 | 1,559.7 | 0.53 |
| undo | 37.9 | 25.4 | 1.49 | 1,123.6 | 256.2 | 4.39 |
| journal | 31.8 | 27.4 | 1.16 | 1,327.8 | 286.0 | 4.64 |
| journal-call | 31.3 | 27.8 | 1.13 | 1,328.6 | 286.8 | 4.63 |
| table | 0.8 | 0.7 | 1.08 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 109.4 | 162.4 | 0.67 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 33.9 | 98.7 | 0.34 | 317.8 | 667.1 | 0.48 |
| lowering-contains | 48.9 | 47.1 | 1.04 | 293.9 | 474.8 | 0.62 |
| lowering-words | 35.3 | 13.4 | 2.63 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 17.0 | 9.5 | 1.78 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 34.9 | 33.8 | 1.03 | 269.0 | 241.5 | 1.11 |
| lowering-library | 16.4 | 7.3 | 2.23 | 102.7 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 28.3 | 27.4 | 1.03 | - | - | - |
| minimal | 50.9 | 56.1 | 0.91 | 170.3 | 321.9 | 0.53 |
| bench | 98.0 | 139.6 | 0.70 | 298.6 | 406.9 | 0.73 |
| journal | 65.5 | 79.2 | 0.83 | 203.7 | 338.8 | 0.60 |
| journal-call | 67.2 | 78.3 | 0.86 | 203.7 | 338.8 | 0.60 |
| table | 68.3 | 98.0 | 0.70 | 183.4 | 333.3 | 0.55 |
| lowering | 123.8 | 195.7 | 0.63 | 377.4 | 469.3 | 0.80 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 1.00 | 0.3 | 0.3 | 0.95 |
| control | 110.2 | 110.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 13.5 | 13.9 | 0.97 | 193.5 | 196.3 | 0.99 |
| empty | 18.3 | 20.2 | 0.91 | 365.8 | 324.5 | 1.13 |
| rows | 27.3 | 25.6 | 1.06 | 454.2 | 444.0 | 1.02 |
| tree | 51.1 | 49.5 | 1.03 | 765.9 | 744.2 | 1.03 |
| lookup | 25.9 | 28.3 | 0.91 | 438.8 | 429.2 | 1.02 |
| active | 22.3 | 26.7 | 0.84 | 426.2 | 465.4 | 0.92 |
| snapshot | 41.9 | 41.6 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 28.3 | 17.9 | 1.58 | 537.0 | 316.6 | 1.70 |
| undo | 18.2 | 16.7 | 1.09 | 163.6 | 160.6 | 1.02 |
| journal | 16.8 | 14.3 | 1.17 | 160.8 | 160.4 | 1.00 |
| journal-call | 17.1 | 14.5 | 1.18 | 161.2 | 161.2 | 1.00 |
| table | 0.7 | 0.7 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 33.7 | 32.4 | 1.04 | 132.0 | 120.1 | 1.10 |
| lowering-insert | 13.7 | 12.7 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.7 | 6.7 | 0.70 | 89.7 | 102.0 | 0.88 |
| lowering-words | 2.5 | 3.1 | 0.81 | 37.2 | 46.8 | 0.80 |
| lowering-tree | 3.9 | 5.2 | 0.75 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.2 | 5.7 | 1.09 | 50.4 | 45.7 | 1.10 |
| lowering-library | 3.2 | 3.1 | 1.04 | 23.1 | 21.9 | 1.05 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.6 | 25.1 | 1.06 | - | - | - |
| minimal | 49.6 | 55.4 | 0.90 | 169.6 | 321.5 | 0.53 |
| bench | 193.7 | 419.3 | 0.46 | 212.5 | 351.2 | 0.61 |
| journal | 80.7 | 112.4 | 0.72 | 181.4 | 328.2 | 0.55 |
| journal-call | 82.9 | 112.4 | 0.74 | 181.4 | 328.3 | 0.55 |
| table | 69.3 | 98.6 | 0.70 | 180.4 | 332.4 | 0.54 |
| lowering | 355.3 | 682.4 | 0.52 | 244.0 | 372.4 | 0.66 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
