# Rust code generation against rustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.21× |
| Generated code at `-O0` | 0.67× |
| Compiling at `-O3` | 1.37× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.252× | 1.206× | -3.7% |
| Generated code at `-O0` | 0.673× | 0.670× | -0.3% |
| Compiling at `-O3` | 1.400× | 1.374× | -1.9% |
| Generated code at `-O3` | 0.998× | 0.998× | -0.0% |
| Standard library, CPU s | 30.5 | 27.8 | -9.0% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 361.5 | 314.7 | 1.15 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 348.5 | 96.9 | 3.60 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 679.8 | 221.2 | 3.07 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 117.6 | 38.9 | 3.03 | 1,393.5 | 859.6 | 1.62 |
| tree | 231.9 | 77.7 | 2.99 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 363.4 | 220.5 | 1.65 | 5,453.0 | 3,332.4 | 1.64 |
| active | 297.1 | 205.9 | 1.44 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 39.5 | 24.8 | 1.60 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 37.8 | 93.2 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 24.7 | 14.5 | 1.70 | 1,122.0 | 256.2 | 4.38 |
| journal | 20.1 | 14.9 | 1.35 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 20.5 | 15.2 | 1.35 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.6 | 1.05 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 85.6 | 117.2 | 0.73 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.2 | 61.7 | 0.38 | 320.7 | 667.2 | 0.48 |
| lowering-contains | 34.1 | 28.1 | 1.21 | 301.2 | 474.8 | 0.63 |
| lowering-words | 24.3 | 9.3 | 2.60 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.9 | 7.0 | 1.55 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 26.2 | 21.2 | 1.23 | 254.7 | 241.5 | 1.05 |
| lowering-library | 11.1 | 5.1 | 2.18 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.1 | 21.3 | 1.04 | - | - | - |
| minimal | 39.6 | 44.5 | 0.89 | 162.9 | 321.9 | 0.51 |
| bench | 78.4 | 102.0 | 0.77 | 291.1 | 406.9 | 0.72 |
| journal | 51.9 | 60.2 | 0.86 | 196.4 | 338.8 | 0.58 |
| journal-call | 52.2 | 60.7 | 0.86 | 196.5 | 338.8 | 0.58 |
| table | 54.2 | 72.3 | 0.75 | 176.1 | 333.3 | 0.53 |
| lowering | 93.7 | 137.4 | 0.68 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 89.4 | 89.4 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 20.6 | 9.4 | 2.20 | 548.7 | 196.3 | 2.80 |
| empty | 11.4 | 10.8 | 1.06 | 334.9 | 324.5 | 1.03 |
| rows | 14.8 | 15.8 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 29.1 | 31.4 | 0.93 | 745.2 | 744.2 | 1.00 |
| lookup | 17.5 | 20.7 | 0.85 | 438.6 | 429.2 | 1.02 |
| active | 16.2 | 20.2 | 0.80 | 426.2 | 465.4 | 0.92 |
| snapshot | 19.9 | 19.7 | 1.01 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.0 | 12.4 | 1.21 | 428.4 | 316.6 | 1.35 |
| undo | 10.5 | 9.6 | 1.10 | 158.0 | 160.6 | 0.98 |
| journal | 10.5 | 9.2 | 1.14 | 158.6 | 160.4 | 0.99 |
| journal-call | 10.6 | 9.8 | 1.08 | 159.2 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 1.01 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 27.3 | 26.2 | 1.04 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 10.9 | 10.3 | 1.06 | 99.9 | 87.9 | 1.14 |
| lowering-contains | 3.8 | 5.2 | 0.74 | 96.5 | 102.0 | 0.95 |
| lowering-words | 1.8 | 2.3 | 0.79 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.1 | 4.3 | 0.71 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 4.7 | 4.4 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.4 | 2.5 | 0.96 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.0 | 20.7 | 1.16 | - | - | - |
| minimal | 42.8 | 46.5 | 0.92 | 162.2 | 321.5 | 0.50 |
| bench | 169.3 | 342.3 | 0.49 | 200.7 | 351.2 | 0.57 |
| journal | 69.1 | 94.3 | 0.73 | 172.5 | 328.2 | 0.53 |
| journal-call | 69.7 | 94.7 | 0.74 | 172.6 | 328.3 | 0.53 |
| table | 55.8 | 77.9 | 0.72 | 173.0 | 332.4 | 0.52 |
| lowering | 288.0 | 544.6 | 0.53 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
