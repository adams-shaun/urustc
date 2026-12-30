# Rust code generation against rustc

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.23× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.39× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.257× | 1.226× | -2.5% |
| Generated code at `-O0` | 0.671× | 0.670× | -0.2% |
| Compiling at `-O3` | 1.421× | 1.388× | -2.3% |
| Generated code at `-O3` | 1.141× | 0.998× | -12.5% |
| Standard library, CPU s | 34.2 | 29.9 | -12.4% |
| `-O0` run lowering-vectors, M instr | 269.4 | 254.7 | -5.5% |
| `-O3` text bench, bytes | 206,082.0 | 201,838.0 | -2.1% |
| `-O3` run scan, M instr | 31.1 | 548.7 | +1664.4% |
| `-O3` run lowering-vectors, M instr | 52.7 | 48.9 | -7.2% |
| `-O3` run lowering-library, M instr | 22.8 | 22.3 | -2.1% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.23 | 0.3 | 0.3 | 0.96 |
| control | 375.6 | 331.9 | 1.13 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 363.2 | 101.8 | 3.57 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 682.4 | 222.8 | 3.06 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 120.2 | 39.2 | 3.07 | 1,393.5 | 859.6 | 1.62 |
| tree | 235.4 | 79.5 | 2.96 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 392.2 | 222.7 | 1.76 | 5,453.0 | 3,332.4 | 1.64 |
| active | 322.6 | 213.4 | 1.51 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 40.3 | 25.8 | 1.56 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 39.4 | 97.1 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 25.7 | 15.2 | 1.69 | 1,122.0 | 256.2 | 4.38 |
| journal | 21.4 | 16.1 | 1.33 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 21.4 | 16.0 | 1.34 | 1,327.2 | 286.8 | 4.63 |
| table | 0.8 | 0.7 | 1.14 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 87.7 | 120.4 | 0.73 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.9 | 63.3 | 0.38 | 320.7 | 667.2 | 0.48 |
| lowering-contains | 34.5 | 28.6 | 1.20 | 301.2 | 474.8 | 0.63 |
| lowering-words | 24.6 | 9.7 | 2.54 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 11.1 | 7.2 | 1.55 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 27.0 | 21.7 | 1.24 | 254.7 | 241.5 | 1.05 |
| lowering-library | 11.4 | 5.3 | 2.16 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.0 | 23.5 | 1.02 | - | - | - |
| minimal | 43.2 | 48.4 | 0.89 | 163.7 | 321.9 | 0.51 |
| bench | 78.1 | 108.5 | 0.72 | 292.1 | 406.9 | 0.72 |
| journal | 58.0 | 67.2 | 0.86 | 197.2 | 338.8 | 0.58 |
| journal-call | 59.6 | 69.9 | 0.85 | 197.3 | 338.8 | 0.58 |
| table | 62.6 | 83.9 | 0.75 | 176.8 | 333.3 | 0.53 |
| lowering | 107.1 | 160.5 | 0.67 | 369.4 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.7 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 93.1 | 92.1 | 1.01 | 375.3 | 350.3 | 1.07 |
| scan | 21.0 | 9.6 | 2.18 | 548.7 | 196.3 | 2.80 |
| empty | 12.4 | 11.8 | 1.05 | 334.9 | 324.5 | 1.03 |
| rows | 15.5 | 16.7 | 0.93 | 444.0 | 444.0 | 1.00 |
| tree | 29.5 | 32.1 | 0.92 | 745.2 | 744.2 | 1.00 |
| lookup | 18.4 | 21.6 | 0.85 | 438.6 | 429.2 | 1.02 |
| active | 16.4 | 20.4 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 20.3 | 20.3 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.1 | 12.6 | 1.20 | 428.4 | 316.6 | 1.35 |
| undo | 10.6 | 9.7 | 1.09 | 158.0 | 160.6 | 0.98 |
| journal | 10.6 | 9.5 | 1.12 | 158.6 | 160.4 | 0.99 |
| journal-call | 10.8 | 9.8 | 1.10 | 159.2 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 1.01 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 27.7 | 26.5 | 1.05 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 11.0 | 10.3 | 1.07 | 99.9 | 87.9 | 1.14 |
| lowering-contains | 3.8 | 5.2 | 0.74 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.7 | 2.3 | 0.75 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.2 | 4.4 | 0.73 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 4.9 | 4.7 | 1.04 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.5 | 2.5 | 0.99 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.4 | 23.3 | 1.13 | - | - | - |
| minimal | 47.9 | 54.3 | 0.88 | 163.0 | 321.5 | 0.51 |
| bench | 191.2 | 381.1 | 0.50 | 201.8 | 351.2 | 0.57 |
| journal | 79.3 | 105.9 | 0.75 | 173.3 | 328.2 | 0.53 |
| journal-call | 79.1 | 108.2 | 0.73 | 173.3 | 328.3 | 0.53 |
| table | 66.6 | 93.9 | 0.71 | 173.8 | 332.4 | 0.52 |
| lowering | 332.9 | 645.0 | 0.52 | 232.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
