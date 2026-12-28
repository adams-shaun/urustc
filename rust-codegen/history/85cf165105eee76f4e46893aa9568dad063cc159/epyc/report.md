# Rust code generation against rustc

Measured compiler: urustc at `85cf16510`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.25× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.46× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.96 |
| control | 424.9 | 330.6 | 1.29 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 353.7 | 98.3 | 3.60 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 701.0 | 233.0 | 3.01 | 6,702.5 | 3,629.2 | 1.85 |
| rows | 125.8 | 41.2 | 3.05 | 1,370.9 | 859.6 | 1.59 |
| tree | 243.9 | 82.7 | 2.95 | 2,386.7 | 1,328.8 | 1.80 |
| lookup | 381.1 | 233.7 | 1.63 | 5,453.0 | 3,332.4 | 1.64 |
| active | 305.0 | 217.1 | 1.41 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 41.7 | 26.5 | 1.57 | 2,419.9 | 2,324.5 | 1.04 |
| hash | 40.1 | 99.4 | 0.40 | 826.9 | 1,559.7 | 0.53 |
| undo | 26.2 | 15.5 | 1.69 | 1,123.6 | 256.2 | 4.39 |
| journal | 22.5 | 16.5 | 1.37 | 1,327.8 | 286.0 | 4.64 |
| journal-call | 21.4 | 16.1 | 1.33 | 1,328.6 | 286.8 | 4.63 |
| table | 0.7 | 0.6 | 1.10 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 92.6 | 126.5 | 0.73 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 25.3 | 65.5 | 0.39 | 317.8 | 667.0 | 0.48 |
| lowering-contains | 36.0 | 30.3 | 1.19 | 293.9 | 474.8 | 0.62 |
| lowering-words | 26.2 | 10.2 | 2.57 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.9 | 7.7 | 1.55 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 29.2 | 23.1 | 1.27 | 269.0 | 241.5 | 1.11 |
| lowering-library | 12.1 | 5.6 | 2.17 | 102.7 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.9 | 25.2 | 1.03 | - | - | - |
| minimal | 44.9 | 50.9 | 0.88 | 170.3 | 321.9 | 0.53 |
| bench | 83.6 | 119.6 | 0.70 | 298.6 | 406.9 | 0.73 |
| journal | 59.5 | 68.1 | 0.87 | 203.7 | 338.8 | 0.60 |
| journal-call | 58.7 | 71.6 | 0.82 | 203.7 | 338.8 | 0.60 |
| table | 60.1 | 82.6 | 0.73 | 183.4 | 333.3 | 0.55 |
| lowering | 103.9 | 164.1 | 0.63 | 377.4 | 469.3 | 0.80 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.99 | 0.3 | 0.3 | 0.95 |
| control | 94.9 | 94.0 | 1.01 | 375.3 | 350.3 | 1.07 |
| scan | 9.1 | 10.3 | 0.88 | 193.5 | 196.3 | 0.99 |
| empty | 11.9 | 11.8 | 1.01 | 365.8 | 324.5 | 1.13 |
| rows | 18.2 | 17.5 | 1.04 | 454.2 | 444.0 | 1.02 |
| tree | 34.9 | 34.0 | 1.03 | 765.9 | 744.2 | 1.03 |
| lookup | 19.2 | 22.4 | 0.85 | 438.8 | 429.2 | 1.02 |
| active | 17.6 | 21.6 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 21.4 | 21.2 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 18.8 | 13.5 | 1.39 | 537.0 | 316.6 | 1.70 |
| undo | 11.6 | 10.6 | 1.10 | 163.6 | 160.6 | 1.02 |
| journal | 10.7 | 10.0 | 1.07 | 160.8 | 160.4 | 1.00 |
| journal-call | 10.9 | 10.0 | 1.10 | 161.2 | 161.2 | 1.00 |
| table | 0.6 | 0.6 | 1.00 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 28.2 | 27.0 | 1.04 | 132.0 | 120.1 | 1.10 |
| lowering-insert | 11.1 | 10.4 | 1.07 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 3.5 | 5.2 | 0.66 | 89.7 | 102.0 | 0.88 |
| lowering-words | 2.0 | 2.4 | 0.84 | 37.2 | 46.8 | 0.80 |
| lowering-tree | 3.4 | 4.4 | 0.76 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 5.2 | 4.7 | 1.10 | 50.4 | 45.7 | 1.10 |
| lowering-library | 2.8 | 2.7 | 1.01 | 23.1 | 21.9 | 1.05 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.5 | 24.3 | 1.09 | - | - | - |
| minimal | 51.1 | 54.3 | 0.94 | 169.6 | 321.5 | 0.53 |
| bench | 180.4 | 416.4 | 0.43 | 212.5 | 351.2 | 0.61 |
| journal | 77.6 | 113.9 | 0.68 | 181.4 | 328.2 | 0.55 |
| journal-call | 81.9 | 114.1 | 0.72 | 181.4 | 328.3 | 0.55 |
| table | 65.3 | 95.3 | 0.68 | 180.4 | 332.4 | 0.54 |
| lowering | 327.4 | 697.4 | 0.47 | 244.0 | 372.4 | 0.66 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449) · [Results](results.json)
