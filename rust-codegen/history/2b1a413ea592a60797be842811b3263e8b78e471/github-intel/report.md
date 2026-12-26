# Rust code generation against rustc

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.38× |
| Generated code at `-O0` | 0.72× |
| Compiling at `-O3` | 1.57× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.6 | 0.97 | 0.3 | 0.3 | 0.97 |
| control | 404.9 | 386.1 | 1.05 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 438.2 | 107.8 | 4.06 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 920.7 | 274.6 | 3.35 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 162.6 | 58.2 | 2.80 | 1,422.3 | 866.8 | 1.64 |
| tree | 348.9 | 143.3 | 2.43 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 465.6 | 263.4 | 1.77 | 6,274.6 | 3,332.4 | 1.88 |
| active | 397.1 | 251.5 | 1.58 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 74.7 | 55.4 | 1.35 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 58.3 | 153.1 | 0.38 | 826.9 | 1,615.4 | 0.51 |
| undo | 24.7 | 18.0 | 1.37 | 1,112.4 | 255.6 | 4.35 |
| journal | 27.5 | 18.9 | 1.46 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 26.7 | 18.5 | 1.44 | 1,343.2 | 286.6 | 4.69 |
| table | 0.7 | 0.7 | 1.00 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 93.5 | 217.4 | 0.43 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 28.2 | 82.1 | 0.34 | 317.8 | 712.9 | 0.45 |
| lowering-contains | 44.1 | 39.5 | 1.11 | 288.7 | 501.4 | 0.58 |
| lowering-words | 32.4 | 15.4 | 2.11 | 267.2 | 172.1 | 1.55 |
| lowering-tree | 12.6 | 8.9 | 1.42 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 32.9 | 26.4 | 1.24 | 271.6 | 242.2 | 1.12 |
| lowering-library | 15.3 | 7.3 | 2.09 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.0 | 29.5 | 0.81 | - | - | - |
| minimal | 46.3 | 50.8 | 0.91 | 173.1 | 334.4 | 0.52 |
| bench | 93.4 | 147.1 | 0.63 | 302.6 | 425.1 | 0.71 |
| journal | 59.5 | 78.2 | 0.76 | 206.6 | 352.4 | 0.59 |
| journal-call | 60.4 | 78.3 | 0.77 | 206.6 | 352.5 | 0.59 |
| table | 60.8 | 91.8 | 0.66 | 186.2 | 345.8 | 0.54 |
| lowering | 116.0 | 200.6 | 0.58 | 376.1 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 115.5 | 116.8 | 0.99 | 375.3 | 350.3 | 1.07 |
| scan | 12.6 | 15.7 | 0.80 | 193.5 | 195.9 | 0.99 |
| empty | 16.6 | 14.7 | 1.12 | 376.4 | 324.5 | 1.16 |
| rows | 26.2 | 25.0 | 1.05 | 455.3 | 444.0 | 1.03 |
| tree | 54.9 | 49.8 | 1.10 | 797.7 | 783.3 | 1.02 |
| lookup | 27.5 | 26.3 | 1.04 | 439.6 | 429.2 | 1.02 |
| active | 24.8 | 26.8 | 0.92 | 427.4 | 465.4 | 0.92 |
| snapshot | 50.2 | 49.8 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 27.1 | 16.0 | 1.69 | 533.3 | 327.8 | 1.63 |
| undo | 15.5 | 12.2 | 1.27 | 166.4 | 160.1 | 1.04 |
| journal | 13.4 | 11.4 | 1.17 | 160.2 | 161.2 | 0.99 |
| journal-call | 13.2 | 11.2 | 1.18 | 161.0 | 160.6 | 1.00 |
| table | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 35.5 | 34.1 | 1.04 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 12.0 | 11.3 | 1.07 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 5.6 | 6.1 | 0.92 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.6 | 2.2 | 1.15 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.6 | 5.5 | 0.85 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 7.0 | 5.5 | 1.27 | 50.6 | 46.2 | 1.10 |
| lowering-library | 3.5 | 3.3 | 1.07 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.5 | 29.8 | 0.86 | - | - | - |
| minimal | 46.5 | 53.5 | 0.87 | 172.4 | 334.0 | 0.52 |
| bench | 226.0 | 531.4 | 0.43 | 215.4 | 364.2 | 0.59 |
| journal | 85.4 | 130.4 | 0.66 | 183.7 | 340.7 | 0.54 |
| journal-call | 86.0 | 131.6 | 0.65 | 183.8 | 340.8 | 0.54 |
| table | 67.4 | 102.2 | 0.66 | 183.2 | 344.8 | 0.53 |
| lowering | 401.0 | 821.0 | 0.49 | 243.8 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
