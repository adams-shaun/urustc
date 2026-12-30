# Rust code generation against rustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.22× |
| Generated code at `-O0` | 0.68× |
| Compiling at `-O3` | 1.41× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.226× | 1.218× | -0.7% |
| Generated code at `-O0` | 0.670× | 0.675× | +0.8% |
| Compiling at `-O3` | 1.388× | 1.406× | +1.2% |
| Generated code at `-O3` | 0.998× | 1.000× | +0.1% |
| Standard library, CPU s | 29.9 | 28.3 | -5.6% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 370.3 | 327.4 | 1.13 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 354.9 | 102.0 | 3.48 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 697.8 | 228.0 | 3.06 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 121.9 | 39.9 | 3.06 | 1,393.5 | 859.6 | 1.62 |
| tree | 236.8 | 81.0 | 2.92 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 375.3 | 226.4 | 1.66 | 5,453.0 | 3,332.4 | 1.64 |
| active | 307.5 | 211.6 | 1.45 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 41.0 | 25.9 | 1.58 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 40.1 | 96.3 | 0.42 | 832.5 | 1,559.7 | 0.53 |
| undo | 25.9 | 15.4 | 1.68 | 1,122.0 | 256.2 | 4.38 |
| journal | 21.5 | 16.3 | 1.32 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 21.3 | 16.0 | 1.33 | 1,327.2 | 286.8 | 4.63 |
| table | 0.7 | 0.6 | 1.06 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 87.8 | 120.2 | 0.73 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 25.1 | 66.3 | 0.38 | 320.7 | 667.1 | 0.48 |
| lowering-contains | 35.9 | 30.1 | 1.19 | 301.2 | 474.8 | 0.63 |
| lowering-words | 25.2 | 9.9 | 2.56 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.3 | 7.4 | 1.53 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 27.4 | 22.3 | 1.23 | 254.7 | 241.5 | 1.05 |
| lowering-library | 11.6 | 5.4 | 2.17 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.8 | 21.9 | 1.00 | - | - | - |
| minimal | 41.1 | 45.2 | 0.91 | 162.9 | 321.9 | 0.51 |
| bench | 78.5 | 105.2 | 0.75 | 291.1 | 406.9 | 0.72 |
| journal | 54.8 | 62.1 | 0.88 | 196.4 | 338.8 | 0.58 |
| journal-call | 53.1 | 63.0 | 0.84 | 196.5 | 338.8 | 0.58 |
| table | 55.1 | 73.7 | 0.75 | 176.1 | 333.3 | 0.53 |
| lowering | 96.6 | 144.3 | 0.67 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 95.0 | 94.5 | 1.01 | 375.3 | 350.3 | 1.07 |
| scan | 21.5 | 9.8 | 2.19 | 548.7 | 196.3 | 2.80 |
| empty | 11.8 | 11.2 | 1.06 | 334.9 | 324.5 | 1.03 |
| rows | 15.8 | 17.0 | 0.93 | 444.0 | 444.0 | 1.00 |
| tree | 31.2 | 33.8 | 0.92 | 745.2 | 744.2 | 1.00 |
| lookup | 18.2 | 21.9 | 0.83 | 438.6 | 429.2 | 1.02 |
| active | 17.4 | 21.8 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 20.5 | 20.6 | 0.99 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.5 | 13.1 | 1.18 | 428.4 | 316.6 | 1.35 |
| undo | 11.1 | 10.3 | 1.08 | 158.0 | 160.6 | 0.98 |
| journal | 11.0 | 9.4 | 1.17 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.5 | 10.4 | 1.10 | 159.2 | 161.2 | 0.99 |
| table | 0.7 | 0.7 | 0.98 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 28.4 | 27.6 | 1.03 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 11.2 | 10.6 | 1.06 | 100.0 | 87.9 | 1.14 |
| lowering-contains | 3.9 | 5.2 | 0.74 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.9 | 2.3 | 0.80 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.1 | 4.4 | 0.70 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 4.7 | 4.5 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.5 | 2.6 | 0.98 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.8 | 23.6 | 1.14 | - | - | - |
| minimal | 45.6 | 51.6 | 0.88 | 162.2 | 321.5 | 0.50 |
| bench | 184.3 | 379.2 | 0.49 | 200.7 | 351.2 | 0.57 |
| journal | 75.8 | 106.1 | 0.71 | 172.5 | 328.2 | 0.53 |
| journal-call | 75.9 | 106.3 | 0.71 | 172.6 | 328.3 | 0.53 |
| table | 64.3 | 88.7 | 0.73 | 173.0 | 332.4 | 0.52 |
| lowering | 313.7 | 615.9 | 0.51 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
