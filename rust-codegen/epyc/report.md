# Rust code generation against rustc

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.41× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.61× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.8 | 0.8 | 0.99 | 0.3 | 0.3 | 0.97 |
| control | 542.5 | 392.6 | 1.38 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 467.5 | 127.7 | 3.66 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 896.2 | 295.7 | 3.03 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 159.9 | 52.4 | 3.05 | 1,422.3 | 866.8 | 1.64 |
| tree | 364.1 | 137.6 | 2.65 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 552.2 | 290.1 | 1.90 | 6,274.6 | 3,332.4 | 1.88 |
| active | 447.3 | 275.6 | 1.62 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 54.0 | 34.7 | 1.56 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 53.8 | 131.4 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 27.4 | 19.6 | 1.39 | 1,112.4 | 255.6 | 4.35 |
| journal | 28.5 | 20.3 | 1.40 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 29.2 | 21.2 | 1.38 | 1,343.2 | 286.6 | 4.69 |
| table | 0.9 | 0.9 | 1.04 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 114.1 | 274.8 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 31.9 | 101.5 | 0.31 | 317.8 | 712.4 | 0.45 |
| lowering-contains | 45.0 | 41.4 | 1.09 | 288.7 | 501.4 | 0.58 |
| lowering-words | 32.7 | 13.1 | 2.50 | 267.2 | 172.1 | 1.55 |
| lowering-tree | 16.2 | 9.8 | 1.66 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 36.5 | 28.9 | 1.26 | 271.6 | 242.2 | 1.12 |
| lowering-library | 15.3 | 7.3 | 2.10 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 30.3 | 36.7 | 0.83 | - | - | - |
| minimal | 53.0 | 63.5 | 0.84 | 173.1 | 334.4 | 0.52 |
| bench | 97.2 | 154.4 | 0.63 | 302.6 | 425.1 | 0.71 |
| journal | 65.6 | 87.8 | 0.75 | 206.6 | 352.4 | 0.59 |
| journal-call | 65.2 | 86.6 | 0.75 | 206.6 | 352.5 | 0.59 |
| table | 68.7 | 104.9 | 0.65 | 186.2 | 345.8 | 0.54 |
| lowering | 118.3 | 206.7 | 0.57 | 376.1 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 118.9 | 118.9 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 11.2 | 12.4 | 0.91 | 193.5 | 195.9 | 0.99 |
| empty | 21.1 | 14.9 | 1.42 | 376.4 | 324.5 | 1.16 |
| rows | 22.9 | 20.9 | 1.09 | 455.3 | 444.0 | 1.03 |
| tree | 46.0 | 44.1 | 1.04 | 797.7 | 783.3 | 1.02 |
| lookup | 24.4 | 28.5 | 0.85 | 439.6 | 429.2 | 1.02 |
| active | 21.7 | 26.2 | 0.83 | 427.4 | 465.4 | 0.92 |
| snapshot | 27.3 | 27.0 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 22.8 | 17.2 | 1.33 | 533.3 | 327.8 | 1.63 |
| undo | 14.9 | 12.8 | 1.16 | 166.4 | 160.1 | 1.04 |
| journal | 14.2 | 12.8 | 1.11 | 160.2 | 161.2 | 0.99 |
| journal-call | 13.9 | 12.6 | 1.11 | 161.0 | 160.6 | 1.00 |
| table | 0.8 | 0.8 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 35.7 | 35.2 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 14.6 | 13.9 | 1.05 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.6 | 6.5 | 0.70 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.5 | 2.3 | 1.12 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.5 | 5.7 | 0.79 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.6 | 6.0 | 1.10 | 50.6 | 46.2 | 1.10 |
| lowering-library | 3.5 | 3.4 | 1.01 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 31.7 | 35.5 | 0.89 | - | - | - |
| minimal | 57.7 | 67.0 | 0.86 | 172.4 | 334.0 | 0.52 |
| bench | 216.1 | 529.8 | 0.41 | 215.4 | 364.2 | 0.59 |
| journal | 90.0 | 140.8 | 0.64 | 183.7 | 340.7 | 0.54 |
| journal-call | 89.7 | 141.1 | 0.64 | 183.8 | 340.8 | 0.54 |
| table | 74.7 | 118.3 | 0.63 | 183.2 | 344.8 | 0.53 |
| lowering | 378.2 | 856.8 | 0.44 | 243.8 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
