# Rust code generation against rustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.25× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.40× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.218× | 1.252× | +2.9% |
| Generated code at `-O0` | 0.675× | 0.673× | -0.4% |
| Compiling at `-O3` | 1.406× | 1.400× | -0.4% |
| Generated code at `-O3` | 1.000× | 0.998× | -0.1% |
| Standard library, CPU s | 28.3 | 30.5 | +8.0% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 377.3 | 324.5 | 1.16 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 365.8 | 103.4 | 3.54 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 691.4 | 227.4 | 3.04 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 122.0 | 39.7 | 3.07 | 1,393.5 | 859.6 | 1.62 |
| tree | 233.9 | 78.3 | 2.99 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 371.2 | 224.3 | 1.65 | 5,453.0 | 3,332.4 | 1.64 |
| active | 300.2 | 208.4 | 1.44 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 40.1 | 25.4 | 1.58 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 38.5 | 95.0 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 26.0 | 15.3 | 1.70 | 1,122.0 | 256.2 | 4.38 |
| journal | 21.7 | 16.1 | 1.35 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 20.8 | 15.7 | 1.33 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.6 | 1.06 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 88.9 | 123.8 | 0.72 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 24.5 | 64.4 | 0.38 | 320.7 | 667.0 | 0.48 |
| lowering-contains | 35.8 | 29.5 | 1.21 | 301.2 | 474.8 | 0.63 |
| lowering-words | 25.2 | 9.8 | 2.59 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.8 | 7.7 | 1.53 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 27.9 | 22.6 | 1.23 | 254.7 | 241.5 | 1.05 |
| lowering-library | 11.8 | 5.4 | 2.17 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.7 | 24.5 | 1.01 | - | - | - |
| minimal | 44.4 | 51.1 | 0.87 | 162.9 | 321.9 | 0.51 |
| bench | 90.7 | 125.1 | 0.73 | 291.1 | 406.9 | 0.72 |
| journal | 61.9 | 74.8 | 0.83 | 196.4 | 338.8 | 0.58 |
| journal-call | 61.0 | 73.1 | 0.83 | 196.5 | 338.8 | 0.58 |
| table | 63.2 | 87.8 | 0.72 | 176.1 | 333.3 | 0.53 |
| lowering | 107.5 | 164.2 | 0.65 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.94 | 0.3 | 0.3 | 0.96 |
| control | 90.5 | 91.0 | 0.99 | 375.3 | 350.3 | 1.07 |
| scan | 21.8 | 10.0 | 2.19 | 548.7 | 196.3 | 2.80 |
| empty | 11.6 | 11.1 | 1.04 | 334.9 | 324.5 | 1.03 |
| rows | 15.6 | 16.7 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 29.7 | 32.0 | 0.93 | 745.2 | 744.2 | 1.00 |
| lookup | 18.0 | 21.3 | 0.85 | 438.6 | 429.2 | 1.02 |
| active | 16.7 | 20.6 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 21.5 | 21.3 | 1.01 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.4 | 12.8 | 1.20 | 428.4 | 316.6 | 1.35 |
| undo | 10.6 | 9.8 | 1.08 | 158.0 | 160.6 | 0.98 |
| journal | 10.5 | 9.3 | 1.12 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.1 | 10.0 | 1.11 | 159.2 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 1.01 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 28.4 | 27.5 | 1.03 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 11.1 | 10.5 | 1.06 | 100.0 | 87.9 | 1.14 |
| lowering-contains | 4.0 | 5.3 | 0.76 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.8 | 2.3 | 0.79 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.1 | 4.4 | 0.70 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 4.7 | 4.5 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.5 | 2.5 | 0.98 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.8 | 23.2 | 1.11 | - | - | - |
| minimal | 47.3 | 52.6 | 0.90 | 162.2 | 321.5 | 0.50 |
| bench | 182.5 | 381.1 | 0.48 | 200.7 | 351.2 | 0.57 |
| journal | 74.5 | 103.0 | 0.72 | 172.5 | 328.2 | 0.53 |
| journal-call | 75.5 | 105.7 | 0.71 | 172.6 | 328.3 | 0.53 |
| table | 63.5 | 85.1 | 0.75 | 173.0 | 332.4 | 0.52 |
| lowering | 307.6 | 599.5 | 0.51 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
