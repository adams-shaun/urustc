# Rust code generation against rustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.23× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.41× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.220× | 1.231× | +0.9% |
| Generated code at `-O0` | 0.689× | 0.690× | +0.2% |
| Compiling at `-O3` | 1.415× | 1.411× | -0.3% |
| Generated code at `-O3` | 0.941× | 0.943× | +0.2% |
| Standard library, CPU s | 30.7 | 32.7 | +6.5% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 264.8 | 238.0 | 1.11 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 452.6 | 96.7 | 4.68 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 823.5 | 246.5 | 3.34 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 143.6 | 48.0 | 2.99 | 1,393.5 | 859.6 | 1.62 |
| tree | 278.6 | 97.5 | 2.86 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 360.0 | 234.1 | 1.54 | 5,453.0 | 3,332.4 | 1.64 |
| active | 253.2 | 234.9 | 1.08 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 67.9 | 50.5 | 1.34 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 45.6 | 112.2 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.4 | 16.4 | 1.78 | 1,122.0 | 256.2 | 4.38 |
| journal | 23.4 | 17.1 | 1.37 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 23.9 | 17.8 | 1.34 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.6 | 1.07 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 80.7 | 118.4 | 0.68 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.4 | 60.6 | 0.39 | 320.7 | 667.2 | 0.48 |
| lowering-contains | 40.4 | 32.5 | 1.24 | 301.2 | 474.8 | 0.63 |
| lowering-words | 29.4 | 11.8 | 2.49 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.4 | 8.0 | 1.29 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 25.7 | 23.1 | 1.11 | 254.7 | 241.5 | 1.05 |
| lowering-library | 13.4 | 6.1 | 2.21 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.3 | 22.3 | 1.05 | - | - | - |
| minimal | 40.6 | 46.4 | 0.87 | 162.9 | 321.9 | 0.51 |
| bench | 86.4 | 119.9 | 0.72 | 291.1 | 406.9 | 0.72 |
| journal | 56.3 | 65.9 | 0.85 | 196.4 | 338.8 | 0.58 |
| journal-call | 56.8 | 66.7 | 0.85 | 196.5 | 338.8 | 0.58 |
| table | 59.8 | 81.3 | 0.74 | 176.1 | 333.3 | 0.53 |
| lowering | 110.9 | 167.7 | 0.66 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.89 | 0.3 | 0.3 | 0.96 |
| control | 104.7 | 104.7 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 29.3 | 13.9 | 2.10 | 548.7 | 196.3 | 2.80 |
| empty | 13.3 | 12.1 | 1.10 | 334.9 | 324.5 | 1.03 |
| rows | 20.6 | 21.7 | 0.95 | 444.0 | 444.0 | 1.00 |
| tree | 41.0 | 42.7 | 0.96 | 745.2 | 744.2 | 1.00 |
| lookup | 27.9 | 23.6 | 1.18 | 438.6 | 429.2 | 1.02 |
| active | 19.0 | 23.4 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 45.1 | 44.9 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 19.5 | 14.4 | 1.35 | 428.4 | 316.6 | 1.35 |
| undo | 12.6 | 11.1 | 1.13 | 158.0 | 160.6 | 0.98 |
| journal | 11.8 | 9.9 | 1.19 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.8 | 10.4 | 1.14 | 159.2 | 161.2 | 0.99 |
| table | 0.5 | 0.5 | 1.03 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 31.7 | 30.0 | 1.06 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 10.4 | 9.8 | 1.07 | 99.9 | 87.9 | 1.14 |
| lowering-contains | 4.5 | 5.6 | 0.80 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.4 | 2.6 | 0.95 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.7 | 4.6 | 0.81 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.3 | 4.9 | 1.09 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.8 | 2.9 | 0.97 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 23.8 | 21.4 | 1.11 | - | - | - |
| minimal | 42.8 | 47.5 | 0.90 | 162.2 | 321.5 | 0.50 |
| bench | 196.8 | 421.9 | 0.47 | 200.7 | 351.2 | 0.57 |
| journal | 74.1 | 106.1 | 0.70 | 172.5 | 328.2 | 0.53 |
| journal-call | 75.7 | 107.0 | 0.71 | 172.6 | 328.3 | 0.53 |
| table | 65.8 | 86.1 | 0.76 | 173.0 | 332.4 | 0.52 |
| lowering | 349.8 | 684.6 | 0.51 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
