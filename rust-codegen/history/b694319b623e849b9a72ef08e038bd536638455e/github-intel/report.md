# Rust code generation against rustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.24× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.44× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.231× | 1.240× | +0.7% |
| Generated code at `-O0` | 0.690× | 0.693× | +0.3% |
| Compiling at `-O3` | 1.411× | 1.438× | +2.0% |
| Generated code at `-O3` | 0.943× | 0.941× | -0.1% |
| Standard library, CPU s | 32.7 | 30.0 | -8.4% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 264.5 | 243.7 | 1.09 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 447.9 | 95.6 | 4.68 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 813.9 | 243.0 | 3.35 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 142.6 | 47.8 | 2.99 | 1,393.5 | 859.6 | 1.62 |
| tree | 274.4 | 96.3 | 2.85 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 354.3 | 232.2 | 1.53 | 5,453.0 | 3,332.4 | 1.64 |
| active | 250.4 | 232.6 | 1.08 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 67.1 | 50.0 | 1.34 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 45.4 | 111.2 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.0 | 16.2 | 1.79 | 1,122.0 | 256.2 | 4.38 |
| journal | 23.3 | 17.3 | 1.35 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 23.4 | 17.0 | 1.38 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.5 | 1.06 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 79.5 | 116.8 | 0.68 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.1 | 60.2 | 0.38 | 320.7 | 666.8 | 0.48 |
| lowering-contains | 39.9 | 33.3 | 1.20 | 301.2 | 474.8 | 0.63 |
| lowering-words | 29.1 | 11.7 | 2.48 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.2 | 7.9 | 1.30 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 25.3 | 22.8 | 1.11 | 254.7 | 241.5 | 1.05 |
| lowering-library | 13.3 | 6.0 | 2.21 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.4 | 18.4 | 1.11 | - | - | - |
| minimal | 35.9 | 40.7 | 0.88 | 162.9 | 321.9 | 0.51 |
| bench | 77.4 | 109.4 | 0.71 | 291.1 | 406.9 | 0.72 |
| journal | 48.4 | 57.8 | 0.84 | 196.4 | 338.8 | 0.58 |
| journal-call | 48.6 | 58.6 | 0.83 | 196.5 | 338.8 | 0.58 |
| table | 50.8 | 72.4 | 0.70 | 176.1 | 333.3 | 0.53 |
| lowering | 102.0 | 155.2 | 0.66 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.01 | 0.3 | 0.3 | 0.96 |
| control | 104.1 | 104.1 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 29.0 | 13.7 | 2.12 | 548.7 | 196.3 | 2.80 |
| empty | 13.1 | 12.0 | 1.10 | 334.9 | 324.5 | 1.03 |
| rows | 20.4 | 21.5 | 0.95 | 444.0 | 444.0 | 1.00 |
| tree | 40.5 | 42.5 | 0.95 | 745.2 | 744.2 | 1.00 |
| lookup | 27.3 | 23.3 | 1.17 | 438.6 | 429.2 | 1.02 |
| active | 18.7 | 23.2 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.6 | 44.4 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 19.4 | 14.3 | 1.35 | 428.4 | 316.6 | 1.35 |
| undo | 12.7 | 11.0 | 1.15 | 158.0 | 160.6 | 0.98 |
| journal | 11.7 | 9.9 | 1.19 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.7 | 10.3 | 1.14 | 159.2 | 161.2 | 0.99 |
| table | 0.5 | 0.5 | 0.93 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 31.4 | 29.7 | 1.06 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 10.4 | 9.7 | 1.07 | 100.0 | 87.9 | 1.14 |
| lowering-contains | 4.4 | 5.6 | 0.80 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.4 | 2.5 | 0.96 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.7 | 4.6 | 0.81 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.3 | 4.8 | 1.09 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.8 | 2.8 | 0.98 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.3 | 19.1 | 1.12 | - | - | - |
| minimal | 39.0 | 43.5 | 0.90 | 162.2 | 321.5 | 0.50 |
| bench | 192.4 | 413.0 | 0.47 | 200.7 | 351.2 | 0.57 |
| journal | 68.5 | 98.4 | 0.70 | 172.5 | 328.2 | 0.53 |
| journal-call | 67.7 | 97.5 | 0.69 | 172.6 | 328.3 | 0.53 |
| table | 54.0 | 78.5 | 0.69 | 173.0 | 332.4 | 0.52 |
| lowering | 337.2 | 668.4 | 0.50 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
