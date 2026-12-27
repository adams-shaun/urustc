# Rust code generation against rustc

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.39× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.63× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.403× | 1.389× | -1.0% |
| Generated code at `-O0` | 0.714× | 0.714× | -0.1% |
| Compiling at `-O3` | 1.629× | 1.629× | +0.0% |
| Generated code at `-O3` | 0.948× | 0.946× | -0.2% |
| Standard library, CPU s | 31.9 | 29.6 | -7.2% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.01 | 0.3 | 0.3 | 0.96 |
| control | 261.8 | 225.5 | 1.16 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 404.7 | 93.8 | 4.31 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 839.0 | 249.8 | 3.36 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 146.2 | 49.2 | 2.97 | 1,422.3 | 866.8 | 1.64 |
| tree | 319.9 | 128.5 | 2.49 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 423.7 | 226.6 | 1.87 | 6,274.6 | 3,332.4 | 1.88 |
| active | 324.1 | 234.6 | 1.38 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 67.6 | 50.5 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 48.5 | 118.0 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 22.3 | 16.4 | 1.36 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.6 | 17.3 | 1.42 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 24.4 | 17.2 | 1.42 | 1,343.2 | 286.6 | 4.69 |
| table | 0.6 | 0.5 | 1.09 | 0.6 | 0.5 | 1.35 |
| lowering-lookup | 83.1 | 195.9 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 23.6 | 72.6 | 0.32 | 317.9 | 712.7 | 0.45 |
| lowering-contains | 39.7 | 35.1 | 1.13 | 289.1 | 501.4 | 0.58 |
| lowering-words | 29.5 | 13.4 | 2.20 | 268.4 | 172.1 | 1.56 |
| lowering-tree | 11.5 | 7.8 | 1.47 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 26.7 | 22.9 | 1.16 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.3 | 6.2 | 2.13 | 101.3 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 19.2 | 22.7 | 0.85 | - | - | - |
| minimal | 34.2 | 41.4 | 0.83 | 174.6 | 334.4 | 0.52 |
| bench | 76.2 | 121.4 | 0.63 | 304.4 | 425.1 | 0.72 |
| journal | 50.1 | 66.2 | 0.76 | 208.5 | 352.4 | 0.59 |
| journal-call | 49.5 | 66.1 | 0.75 | 208.5 | 352.5 | 0.59 |
| table | 54.7 | 79.7 | 0.69 | 187.7 | 345.8 | 0.54 |
| lowering | 99.0 | 169.5 | 0.58 | 378.7 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 104.4 | 104.5 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 11.1 | 13.8 | 0.80 | 193.5 | 195.9 | 0.99 |
| empty | 13.5 | 12.0 | 1.12 | 365.8 | 324.5 | 1.13 |
| rows | 22.0 | 21.2 | 1.04 | 454.2 | 444.0 | 1.02 |
| tree | 48.3 | 43.4 | 1.11 | 797.0 | 783.3 | 1.02 |
| lookup | 26.5 | 23.4 | 1.13 | 438.8 | 429.2 | 1.02 |
| active | 18.5 | 23.1 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.9 | 44.6 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 22.8 | 14.2 | 1.61 | 533.3 | 327.8 | 1.63 |
| undo | 13.3 | 11.1 | 1.19 | 163.6 | 160.1 | 1.02 |
| journal | 11.7 | 9.9 | 1.18 | 160.2 | 161.2 | 0.99 |
| journal-call | 11.9 | 10.0 | 1.18 | 161.0 | 160.6 | 1.00 |
| table | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 30.6 | 30.3 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.5 | 9.8 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.3 | 5.5 | 0.78 | 89.7 | 100.9 | 0.89 |
| lowering-words | 2.3 | 2.0 | 1.16 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.1 | 4.5 | 0.91 | 33.5 | 37.8 | 0.88 |
| lowering-vectors | 5.9 | 4.8 | 1.22 | 50.4 | 46.2 | 1.09 |
| lowering-library | 2.9 | 2.9 | 1.03 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.2 | 23.2 | 0.87 | - | - | - |
| minimal | 36.4 | 42.7 | 0.85 | 173.9 | 334.0 | 0.52 |
| bench | 179.0 | 452.6 | 0.40 | 216.2 | 364.2 | 0.59 |
| journal | 68.8 | 110.2 | 0.62 | 185.7 | 340.7 | 0.54 |
| journal-call | 69.2 | 108.2 | 0.64 | 185.7 | 340.8 | 0.54 |
| table | 51.5 | 83.0 | 0.62 | 184.7 | 344.8 | 0.54 |
| lowering | 319.4 | 706.7 | 0.45 | 245.0 | 384.8 | 0.64 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
