# Rust code generation against rustc

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.26× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.42× |
| Generated code at `-O3` | 1.14× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `85cf16510` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.250× | 1.257× | +0.5% |
| Generated code at `-O0` | 0.669× | 0.671× | +0.3% |
| Compiling at `-O3` | 1.463× | 1.421× | -2.9% |
| Generated code at `-O3` | 1.024× | 1.141× | +11.4% |
| Standard library, CPU s | 30.9 | 34.2 | +10.6% |
| `-O0` text minimal, bytes | 170,288.0 | 165,816.0 | -2.6% |
| `-O0` text table, bytes | 183,432.0 | 178,976.0 | -2.4% |
| `-O0` run empty, M instr | 6,702.5 | 7,010.2 | +4.6% |
| `-O0` run lowering-contains, M instr | 293.9 | 301.2 | +2.5% |
| `-O3` text minimal, bytes | 169,640.0 | 165,168.0 | -2.6% |
| `-O3` text bench, bytes | 212,498.0 | 206,082.0 | -3.0% |
| `-O3` text journal, bytes | 181,388.0 | 175,896.0 | -3.0% |
| `-O3` text journal-call, bytes | 181,432.0 | 175,996.0 | -3.0% |
| `-O3` text table, bytes | 180,432.0 | 175,976.0 | -2.5% |
| `-O3` text lowering, bytes | 243,955.0 | 236,555.0 | -3.0% |
| `-O3` run scan, M instr | 193.5 | 31.1 | -83.9% |
| `-O3` run empty, M instr | 365.8 | 334.9 | -8.5% |
| `-O3` run rows, M instr | 454.2 | 444.0 | -2.3% |
| `-O3` run tree, M instr | 765.9 | 746.1 | -2.6% |
| `-O3` run hash, M instr | 537.0 | 430.2 | -19.9% |
| `-O3` run lowering-contains, M instr | 89.7 | 96.5 | +7.6% |
| `-O3` run lowering-tree, M instr | 33.5 | 31.8 | -5.0% |
| `-O3` run lowering-vectors, M instr | 50.4 | 52.7 | +4.7% |

36 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.7 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 401.9 | 348.8 | 1.15 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 384.9 | 107.9 | 3.57 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 747.9 | 245.7 | 3.04 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 130.5 | 43.2 | 3.02 | 1,393.5 | 859.6 | 1.62 |
| tree | 256.3 | 85.0 | 3.01 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 422.0 | 245.3 | 1.72 | 5,453.0 | 3,332.4 | 1.64 |
| active | 352.6 | 230.8 | 1.53 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 45.1 | 28.7 | 1.57 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 42.5 | 104.7 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 27.4 | 16.4 | 1.67 | 1,122.0 | 256.2 | 4.38 |
| journal | 22.6 | 17.3 | 1.30 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 22.6 | 17.0 | 1.33 | 1,327.2 | 286.8 | 4.63 |
| table | 0.8 | 0.7 | 1.06 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 96.8 | 132.5 | 0.73 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 26.5 | 69.0 | 0.38 | 320.7 | 667.0 | 0.48 |
| lowering-contains | 38.9 | 32.3 | 1.20 | 301.2 | 474.8 | 0.63 |
| lowering-words | 27.2 | 10.6 | 2.57 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 12.3 | 8.0 | 1.53 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 30.2 | 23.8 | 1.27 | 269.4 | 241.5 | 1.12 |
| lowering-library | 12.9 | 6.1 | 2.09 | 102.1 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 27.0 | 27.1 | 1.00 | - | - | - |
| minimal | 52.2 | 56.0 | 0.93 | 165.8 | 321.9 | 0.52 |
| bench | 93.3 | 129.9 | 0.72 | 294.7 | 406.9 | 0.72 |
| journal | 62.0 | 74.4 | 0.83 | 199.8 | 338.8 | 0.59 |
| journal-call | 62.8 | 76.0 | 0.83 | 199.8 | 338.8 | 0.59 |
| table | 63.4 | 91.0 | 0.70 | 179.0 | 333.3 | 0.54 |
| lowering | 114.0 | 180.8 | 0.63 | 372.7 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.7 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 100.2 | 99.9 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.8 | 10.7 | 0.16 | 31.1 | 196.3 | 0.16 |
| empty | 12.8 | 12.3 | 1.04 | 334.9 | 324.5 | 1.03 |
| rows | 16.9 | 18.0 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 33.4 | 35.7 | 0.94 | 746.1 | 744.2 | 1.00 |
| lookup | 21.0 | 23.7 | 0.89 | 438.4 | 429.2 | 1.02 |
| active | 17.3 | 22.8 | 0.76 | 426.2 | 465.4 | 0.92 |
| snapshot | 21.9 | 22.0 | 1.00 | 2,246.4 | 2,244.5 | 1.00 |
| hash | 17.0 | 14.1 | 1.21 | 430.2 | 316.6 | 1.36 |
| undo | 12.4 | 11.2 | 1.11 | 161.2 | 160.6 | 1.00 |
| journal | 11.7 | 10.7 | 1.10 | 158.6 | 160.4 | 0.99 |
| journal-call | 12.1 | 11.0 | 1.10 | 159.2 | 161.2 | 0.99 |
| table | 0.7 | 0.7 | 1.01 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 30.4 | 29.5 | 1.03 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 12.4 | 11.7 | 1.06 | 100.3 | 87.9 | 1.14 |
| lowering-contains | 4.5 | 6.0 | 0.76 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.0 | 2.5 | 0.80 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.5 | 4.9 | 0.72 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.4 | 5.0 | 1.07 | 52.7 | 45.7 | 1.15 |
| lowering-library | 2.8 | 2.8 | 1.00 | 22.8 | 21.9 | 1.04 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 31.3 | 27.2 | 1.15 | - | - | - |
| minimal | 51.1 | 56.1 | 0.91 | 165.2 | 321.5 | 0.51 |
| bench | 193.2 | 418.2 | 0.46 | 206.1 | 351.2 | 0.59 |
| journal | 82.7 | 114.9 | 0.72 | 175.9 | 328.2 | 0.54 |
| journal-call | 81.6 | 113.9 | 0.72 | 176.0 | 328.3 | 0.54 |
| table | 64.5 | 93.9 | 0.69 | 176.0 | 332.4 | 0.53 |
| lowering | 338.4 | 680.7 | 0.50 | 236.6 | 372.4 | 0.64 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
