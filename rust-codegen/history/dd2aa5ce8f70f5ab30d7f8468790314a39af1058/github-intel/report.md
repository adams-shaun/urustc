# Rust code generation against rustc

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.40× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.63× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `86c82ad8d` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.410× | 1.403× | -0.5% |
| Generated code at `-O0` | 0.713× | 0.714× | +0.1% |
| Compiling at `-O3` | 1.583× | 1.629× | +2.9% |
| Generated code at `-O3` | 0.933× | 0.948× | +1.7% |
| Standard library, CPU s | 25.3 | 31.9 | +26.1% |
| `-O3` run empty, M instr | 376.4 | 365.8 | -2.8% |

53 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.03 | 0.3 | 0.3 | 0.96 |
| control | 267.7 | 229.8 | 1.17 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 402.3 | 95.9 | 4.19 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 843.6 | 249.9 | 3.38 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 147.3 | 48.8 | 3.02 | 1,422.3 | 866.8 | 1.64 |
| tree | 322.1 | 129.3 | 2.49 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 427.7 | 227.3 | 1.88 | 6,274.6 | 3,332.4 | 1.88 |
| active | 327.3 | 236.2 | 1.39 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 68.1 | 50.9 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 49.2 | 119.0 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 22.6 | 16.6 | 1.36 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.7 | 17.6 | 1.40 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 24.8 | 17.5 | 1.42 | 1,343.2 | 286.6 | 4.69 |
| table | 0.6 | 0.6 | 1.06 | 0.6 | 0.5 | 1.35 |
| lowering-lookup | 83.9 | 197.6 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 24.0 | 73.6 | 0.33 | 317.8 | 712.2 | 0.45 |
| lowering-contains | 40.3 | 35.4 | 1.14 | 289.1 | 501.4 | 0.58 |
| lowering-words | 30.1 | 13.6 | 2.21 | 268.4 | 172.1 | 1.56 |
| lowering-tree | 11.7 | 8.1 | 1.45 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 27.1 | 23.3 | 1.16 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.6 | 6.4 | 2.11 | 101.3 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.4 | 27.3 | 0.89 | - | - | - |
| minimal | 38.9 | 47.0 | 0.83 | 174.6 | 334.4 | 0.52 |
| bench | 83.3 | 133.7 | 0.62 | 304.4 | 425.1 | 0.72 |
| journal | 53.8 | 73.3 | 0.73 | 208.5 | 352.4 | 0.59 |
| journal-call | 52.5 | 71.7 | 0.73 | 208.5 | 352.5 | 0.59 |
| table | 56.4 | 87.7 | 0.64 | 187.7 | 345.8 | 0.54 |
| lowering | 106.8 | 182.4 | 0.59 | 378.7 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.07 | 0.3 | 0.3 | 0.96 |
| control | 105.3 | 105.1 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 11.1 | 13.8 | 0.81 | 193.5 | 195.9 | 0.99 |
| empty | 13.6 | 12.1 | 1.13 | 365.8 | 324.5 | 1.13 |
| rows | 22.1 | 21.6 | 1.02 | 454.2 | 444.0 | 1.02 |
| tree | 48.5 | 44.1 | 1.10 | 797.0 | 783.3 | 1.02 |
| lookup | 26.7 | 23.6 | 1.13 | 438.8 | 429.2 | 1.02 |
| active | 18.5 | 23.2 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 45.3 | 45.0 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 23.1 | 14.4 | 1.60 | 533.3 | 327.8 | 1.63 |
| undo | 13.4 | 11.3 | 1.18 | 163.6 | 160.1 | 1.02 |
| journal | 12.0 | 10.2 | 1.17 | 160.2 | 161.2 | 0.99 |
| journal-call | 11.9 | 10.5 | 1.13 | 161.0 | 160.6 | 1.00 |
| table | 0.6 | 0.6 | 1.01 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 31.2 | 30.8 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.7 | 9.9 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.4 | 5.5 | 0.80 | 89.7 | 100.9 | 0.89 |
| lowering-words | 2.4 | 2.0 | 1.18 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.2 | 4.7 | 0.91 | 33.5 | 37.8 | 0.88 |
| lowering-vectors | 6.0 | 4.9 | 1.23 | 50.4 | 46.2 | 1.09 |
| lowering-library | 3.0 | 2.9 | 1.03 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.7 | 27.4 | 0.86 | - | - | - |
| minimal | 42.0 | 48.3 | 0.87 | 173.9 | 334.0 | 0.52 |
| bench | 182.8 | 467.8 | 0.39 | 216.2 | 364.2 | 0.59 |
| journal | 72.9 | 116.0 | 0.63 | 185.7 | 340.7 | 0.54 |
| journal-call | 73.5 | 116.3 | 0.63 | 185.7 | 340.8 | 0.54 |
| table | 57.7 | 92.6 | 0.62 | 184.7 | 344.8 | 0.54 |
| lowering | 329.2 | 727.2 | 0.45 | 245.0 | 384.8 | 0.64 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
