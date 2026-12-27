# Rust code generation against rustc

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.39× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.58× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.407× | 1.385× | -1.6% |
| Generated code at `-O0` | 0.694× | 0.693× | -0.2% |
| Compiling at `-O3` | 1.610× | 1.581× | -1.8% |
| Generated code at `-O3` | 0.980× | 0.977× | -0.3% |
| Standard library, CPU s | 30.1 | 23.1 | -23.1% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.97 |
| control | 417.1 | 303.2 | 1.38 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 355.2 | 97.8 | 3.63 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 701.3 | 224.2 | 3.13 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 122.3 | 40.1 | 3.05 | 1,422.3 | 866.8 | 1.64 |
| tree | 278.1 | 106.0 | 2.62 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 421.2 | 222.3 | 1.90 | 6,274.6 | 3,332.4 | 1.88 |
| active | 331.8 | 205.1 | 1.62 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 39.5 | 25.4 | 1.56 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 39.9 | 97.4 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 20.2 | 14.6 | 1.38 | 1,112.4 | 255.6 | 4.35 |
| journal | 21.4 | 15.3 | 1.40 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 21.6 | 15.2 | 1.43 | 1,343.2 | 286.6 | 4.69 |
| table | 0.7 | 0.7 | 1.05 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 86.1 | 206.7 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 24.0 | 77.1 | 0.31 | 317.8 | 712.2 | 0.45 |
| lowering-contains | 33.8 | 31.0 | 1.09 | 288.7 | 501.4 | 0.58 |
| lowering-words | 24.6 | 9.7 | 2.54 | 267.2 | 172.1 | 1.55 |
| lowering-tree | 12.0 | 7.2 | 1.67 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 27.0 | 21.3 | 1.27 | 271.6 | 242.2 | 1.12 |
| lowering-library | 11.1 | 5.3 | 2.09 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.5 | 27.2 | 0.83 | - | - | - |
| minimal | 40.6 | 47.7 | 0.85 | 173.1 | 334.4 | 0.52 |
| bench | 77.6 | 120.2 | 0.65 | 302.6 | 425.1 | 0.71 |
| journal | 52.5 | 69.6 | 0.76 | 206.6 | 352.4 | 0.59 |
| journal-call | 55.2 | 71.1 | 0.78 | 206.6 | 352.5 | 0.59 |
| table | 56.5 | 86.3 | 0.65 | 186.2 | 345.8 | 0.54 |
| lowering | 95.9 | 163.4 | 0.59 | 376.1 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.6 | 0.94 | 0.3 | 0.3 | 0.96 |
| control | 91.0 | 89.9 | 1.01 | 375.3 | 350.3 | 1.07 |
| scan | 8.3 | 9.1 | 0.91 | 193.5 | 195.9 | 0.99 |
| empty | 15.7 | 10.9 | 1.44 | 376.4 | 324.5 | 1.16 |
| rows | 17.5 | 16.2 | 1.08 | 455.3 | 444.0 | 1.03 |
| tree | 34.7 | 32.9 | 1.05 | 797.7 | 783.3 | 1.02 |
| lookup | 17.8 | 20.8 | 0.86 | 439.6 | 429.2 | 1.02 |
| active | 15.7 | 19.0 | 0.82 | 427.4 | 465.4 | 0.92 |
| snapshot | 20.4 | 20.2 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 18.2 | 13.6 | 1.34 | 533.3 | 327.8 | 1.63 |
| undo | 12.3 | 10.6 | 1.16 | 166.4 | 160.1 | 1.04 |
| journal | 11.4 | 10.1 | 1.13 | 160.2 | 161.2 | 0.99 |
| journal-call | 11.2 | 10.2 | 1.10 | 161.0 | 160.6 | 1.00 |
| table | 0.6 | 0.7 | 0.93 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 28.5 | 28.0 | 1.02 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 11.6 | 11.1 | 1.05 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 3.7 | 5.2 | 0.71 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.1 | 1.8 | 1.12 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 3.4 | 4.4 | 0.77 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 5.1 | 4.6 | 1.10 | 50.6 | 46.2 | 1.10 |
| lowering-library | 2.7 | 2.6 | 1.03 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.0 | 27.2 | 0.84 | - | - | - |
| minimal | 42.9 | 50.5 | 0.85 | 172.4 | 334.0 | 0.52 |
| bench | 161.6 | 391.6 | 0.41 | 215.4 | 364.2 | 0.59 |
| journal | 69.6 | 105.4 | 0.66 | 183.7 | 340.7 | 0.54 |
| journal-call | 70.7 | 106.7 | 0.66 | 183.8 | 340.8 | 0.54 |
| table | 56.2 | 85.2 | 0.66 | 183.2 | 344.8 | 0.53 |
| lowering | 281.9 | 595.7 | 0.47 | 243.8 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
