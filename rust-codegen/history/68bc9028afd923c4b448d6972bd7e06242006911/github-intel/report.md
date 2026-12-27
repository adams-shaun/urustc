# Rust code generation against rustc

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.42× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.63× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.389× | 1.416× | +1.9% |
| Generated code at `-O0` | 0.714× | 0.712× | -0.3% |
| Compiling at `-O3` | 1.629× | 1.634× | +0.3% |
| Generated code at `-O3` | 0.946× | 0.951× | +0.5% |
| Standard library, CPU s | 29.6 | 29.4 | -0.6% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.01 | 0.3 | 0.3 | 0.96 |
| control | 261.2 | 224.0 | 1.17 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 403.1 | 93.6 | 4.31 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 837.6 | 248.3 | 3.37 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 145.2 | 48.5 | 3.00 | 1,422.3 | 866.8 | 1.64 |
| tree | 319.3 | 127.6 | 2.50 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 422.3 | 224.6 | 1.88 | 6,274.6 | 3,332.4 | 1.88 |
| active | 324.7 | 234.0 | 1.39 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 67.4 | 50.2 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 48.6 | 117.5 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 22.2 | 16.3 | 1.36 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.4 | 16.9 | 1.44 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 24.3 | 17.2 | 1.41 | 1,343.2 | 286.6 | 4.69 |
| table | 0.6 | 0.5 | 1.07 | 0.6 | 0.5 | 1.35 |
| lowering-lookup | 82.7 | 195.8 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 23.7 | 72.7 | 0.33 | 317.8 | 712.5 | 0.45 |
| lowering-contains | 39.7 | 35.0 | 1.13 | 289.1 | 501.4 | 0.58 |
| lowering-words | 29.5 | 13.4 | 2.21 | 268.4 | 172.1 | 1.56 |
| lowering-tree | 11.4 | 7.8 | 1.47 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 26.7 | 22.9 | 1.16 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.2 | 6.2 | 2.13 | 101.3 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 19.1 | 22.6 | 0.85 | - | - | - |
| minimal | 32.5 | 40.1 | 0.81 | 174.6 | 334.4 | 0.52 |
| bench | 74.0 | 120.1 | 0.62 | 304.4 | 425.1 | 0.72 |
| journal | 45.9 | 62.4 | 0.74 | 208.5 | 352.4 | 0.59 |
| journal-call | 45.2 | 61.2 | 0.74 | 208.5 | 352.5 | 0.59 |
| table | 50.2 | 77.1 | 0.65 | 187.7 | 345.8 | 0.54 |
| lowering | 98.5 | 168.1 | 0.59 | 378.7 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 104.4 | 104.4 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 11.0 | 13.8 | 0.80 | 193.5 | 195.9 | 0.99 |
| empty | 13.5 | 12.0 | 1.13 | 365.8 | 324.5 | 1.13 |
| rows | 21.7 | 21.2 | 1.02 | 454.2 | 444.0 | 1.02 |
| tree | 47.9 | 43.7 | 1.10 | 797.0 | 783.3 | 1.02 |
| lookup | 26.4 | 23.3 | 1.13 | 438.8 | 429.2 | 1.02 |
| active | 18.3 | 22.9 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.8 | 44.5 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 22.8 | 14.1 | 1.61 | 533.3 | 327.8 | 1.63 |
| undo | 13.1 | 11.1 | 1.19 | 163.6 | 160.1 | 1.02 |
| journal | 11.8 | 9.9 | 1.19 | 160.2 | 161.2 | 0.99 |
| journal-call | 11.8 | 10.0 | 1.18 | 161.0 | 160.6 | 1.00 |
| table | 0.5 | 0.5 | 1.02 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 30.6 | 30.2 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.4 | 9.7 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.2 | 5.4 | 0.77 | 89.7 | 100.9 | 0.89 |
| lowering-words | 2.2 | 2.0 | 1.12 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.0 | 4.6 | 0.88 | 33.5 | 37.8 | 0.88 |
| lowering-vectors | 5.9 | 4.8 | 1.23 | 50.4 | 46.2 | 1.09 |
| lowering-library | 2.9 | 2.8 | 1.03 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.5 | 23.9 | 0.86 | - | - | - |
| minimal | 36.3 | 42.9 | 0.85 | 173.9 | 334.0 | 0.52 |
| bench | 177.1 | 447.9 | 0.40 | 216.2 | 364.2 | 0.59 |
| journal | 66.4 | 105.2 | 0.63 | 185.7 | 340.7 | 0.54 |
| journal-call | 66.2 | 105.2 | 0.63 | 185.7 | 340.8 | 0.54 |
| table | 50.4 | 81.6 | 0.62 | 184.7 | 344.8 | 0.54 |
| lowering | 319.0 | 699.5 | 0.46 | 244.9 | 384.8 | 0.64 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
