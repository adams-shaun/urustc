# Rust code generation against rustc

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.25× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.44× |
| Generated code at `-O3` | 1.11× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `d0c3ed3a7` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.253× | 1.249× | -0.4% |
| Generated code at `-O0` | 0.707× | 0.693× | -1.9% |
| Compiling at `-O3` | 1.422× | 1.437× | +1.1% |
| Generated code at `-O3` | 1.002× | 1.109× | +10.6% |
| Standard library, CPU s | 37.7 | 36.7 | -2.6% |
| `-O0` text minimal, bytes | 170,288.0 | 165,864.0 | -2.6% |
| `-O0` text table, bytes | 183,432.0 | 179,008.0 | -2.4% |
| `-O0` run empty, M instr | 6,702.5 | 7,010.2 | +4.6% |
| `-O3` text minimal, bytes | 169,640.0 | 165,216.0 | -2.6% |
| `-O3` text bench, bytes | 212,498.0 | 205,866.0 | -3.1% |
| `-O3` text journal, bytes | 181,388.0 | 175,928.0 | -3.0% |
| `-O3` text journal-call, bytes | 181,432.0 | 176,028.0 | -3.0% |
| `-O3` text table, bytes | 180,432.0 | 176,008.0 | -2.5% |
| `-O3` text lowering, bytes | 243,955.0 | 236,435.0 | -3.1% |
| `-O3` run scan, M instr | 193.5 | 31.1 | -83.9% |
| `-O3` run empty, M instr | 365.8 | 334.9 | -8.5% |
| `-O3` run rows, M instr | 454.2 | 444.0 | -2.3% |
| `-O3` run tree, M instr | 765.9 | 746.3 | -2.6% |
| `-O3` run hash, M instr | 537.0 | 430.2 | -19.9% |
| `-O3` run lowering-tree, M instr | 33.5 | 31.8 | -5.0% |
| `-O3` run lowering-vectors, M instr | 50.4 | 52.7 | +4.7% |

38 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 601.4 | 410.8 | 1.46 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 542.0 | 146.2 | 3.71 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 1,025.7 | 341.9 | 3.00 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 185.3 | 59.3 | 3.13 | 1,393.5 | 859.6 | 1.62 |
| tree | 352.9 | 116.1 | 3.04 | 2,410.0 | 1,328.8 | 1.81 |
| lookup | 518.9 | 317.4 | 1.64 | 5,453.0 | 3,332.4 | 1.64 |
| active | 415.9 | 277.5 | 1.50 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 70.0 | 49.8 | 1.41 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 59.2 | 134.7 | 0.44 | 834.3 | 1,559.7 | 0.53 |
| undo | 37.4 | 26.2 | 1.43 | 1,122.2 | 256.2 | 4.38 |
| journal | 31.6 | 27.7 | 1.14 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 31.2 | 28.2 | 1.11 | 1,327.2 | 286.8 | 4.63 |
| table | 0.8 | 0.7 | 1.08 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 109.0 | 163.8 | 0.67 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 34.4 | 98.6 | 0.35 | 320.7 | 666.8 | 0.48 |
| lowering-contains | 49.0 | 47.2 | 1.04 | 295.0 | 474.8 | 0.62 |
| lowering-words | 35.3 | 13.6 | 2.59 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 17.0 | 9.7 | 1.76 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 35.0 | 33.8 | 1.03 | 269.4 | 241.5 | 1.12 |
| lowering-library | 16.3 | 7.4 | 2.19 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 27.6 | 26.8 | 1.03 | - | - | - |
| minimal | 50.2 | 55.0 | 0.91 | 165.9 | 321.9 | 0.52 |
| bench | 98.0 | 137.1 | 0.72 | 294.8 | 406.9 | 0.72 |
| journal | 65.1 | 78.0 | 0.83 | 199.8 | 338.8 | 0.59 |
| journal-call | 65.3 | 77.7 | 0.84 | 199.8 | 338.8 | 0.59 |
| table | 69.2 | 99.9 | 0.69 | 179.0 | 333.3 | 0.54 |
| lowering | 125.4 | 193.3 | 0.65 | 372.7 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 110.2 | 110.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 2.6 | 14.0 | 0.18 | 31.1 | 196.3 | 0.16 |
| empty | 21.3 | 20.4 | 1.04 | 334.9 | 324.5 | 1.03 |
| rows | 24.6 | 25.6 | 0.96 | 444.0 | 444.0 | 1.00 |
| tree | 46.7 | 49.0 | 0.95 | 746.3 | 744.2 | 1.00 |
| lookup | 25.2 | 28.4 | 0.89 | 438.4 | 429.2 | 1.02 |
| active | 22.3 | 26.5 | 0.84 | 426.2 | 465.4 | 0.92 |
| snapshot | 41.7 | 41.6 | 1.00 | 2,246.4 | 2,244.5 | 1.00 |
| hash | 25.1 | 18.0 | 1.40 | 430.2 | 316.6 | 1.36 |
| undo | 18.3 | 16.9 | 1.09 | 161.2 | 160.6 | 1.00 |
| journal | 17.2 | 14.4 | 1.19 | 158.6 | 160.4 | 0.99 |
| journal-call | 17.1 | 14.8 | 1.15 | 159.2 | 161.2 | 0.99 |
| table | 0.7 | 0.7 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 34.1 | 32.5 | 1.05 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 13.8 | 12.9 | 1.07 | 100.3 | 87.9 | 1.14 |
| lowering-contains | 5.2 | 6.8 | 0.76 | 90.8 | 102.0 | 0.89 |
| lowering-words | 2.6 | 3.2 | 0.81 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.6 | 5.3 | 0.67 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 6.4 | 5.8 | 1.09 | 52.7 | 45.7 | 1.15 |
| lowering-library | 3.2 | 3.2 | 1.01 | 22.8 | 21.9 | 1.04 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 27.5 | 26.1 | 1.05 | - | - | - |
| minimal | 52.4 | 58.0 | 0.90 | 165.2 | 321.5 | 0.51 |
| bench | 205.8 | 443.7 | 0.46 | 205.9 | 351.2 | 0.59 |
| journal | 85.8 | 117.9 | 0.73 | 175.9 | 328.2 | 0.54 |
| journal-call | 83.5 | 117.3 | 0.71 | 176.0 | 328.3 | 0.54 |
| table | 70.8 | 103.3 | 0.69 | 176.0 | 332.4 | 0.53 |
| lowering | 360.0 | 715.0 | 0.50 | 236.4 | 372.4 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
