# Rust code generation against rustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.22× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.42× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `7acb7850c` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.255× | 1.220× | -2.8% |
| Generated code at `-O0` | 0.690× | 0.689× | -0.1% |
| Compiling at `-O3` | 1.452× | 1.415× | -2.5% |
| Generated code at `-O3` | 0.959× | 0.941× | -1.8% |
| Standard library, CPU s | 31.1 | 30.7 | -1.3% |
| `-O0` text minimal, bytes | 170,288.0 | 162,928.0 | -4.3% |
| `-O0` text bench, bytes | 298,626.0 | 291,086.0 | -2.5% |
| `-O0` text journal, bytes | 203,706.0 | 196,382.0 | -3.6% |
| `-O0` text journal-call, bytes | 203,738.0 | 196,478.0 | -3.6% |
| `-O0` text table, bytes | 183,432.0 | 176,072.0 | -4.0% |
| `-O0` text lowering, bytes | 377,424.0 | 368,556.0 | -2.3% |
| `-O0` run empty, M instr | 6,702.5 | 7,010.2 | +4.6% |
| `-O0` run lowering-contains, M instr | 293.9 | 301.2 | +2.5% |
| `-O0` run lowering-vectors, M instr | 269.0 | 254.7 | -5.3% |
| `-O3` text minimal, bytes | 169,640.0 | 162,216.0 | -4.4% |
| `-O3` text bench, bytes | 212,498.0 | 200,730.0 | -5.5% |
| `-O3` text journal, bytes | 181,388.0 | 172,544.0 | -4.9% |
| `-O3` text journal-call, bytes | 181,432.0 | 172,580.0 | -4.9% |
| `-O3` text table, bytes | 180,432.0 | 173,008.0 | -4.1% |
| `-O3` text lowering, bytes | 243,955.0 | 231,371.0 | -5.2% |
| `-O3` run scan, M instr | 193.5 | 548.7 | +183.6% |
| `-O3` run empty, M instr | 365.8 | 334.9 | -8.5% |
| `-O3` run rows, M instr | 454.2 | 444.0 | -2.3% |
| `-O3` run tree, M instr | 765.9 | 745.2 | -2.7% |
| `-O3` run hash, M instr | 537.0 | 428.4 | -20.2% |
| `-O3` run undo, M instr | 163.6 | 158.0 | -3.4% |
| `-O3` run lowering-contains, M instr | 89.7 | 96.5 | +7.6% |
| `-O3` run lowering-tree, M instr | 33.5 | 31.8 | -5.0% |
| `-O3` run lowering-vectors, M instr | 50.4 | 48.9 | -2.9% |
| `-O3` run lowering-library, M instr | 23.1 | 22.3 | -3.6% |

29 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.91 | 0.3 | 0.3 | 0.96 |
| control | 264.9 | 239.5 | 1.11 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 450.6 | 96.0 | 4.70 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 817.2 | 243.8 | 3.35 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 143.0 | 47.7 | 3.00 | 1,393.5 | 859.6 | 1.62 |
| tree | 274.9 | 97.3 | 2.82 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 356.7 | 233.2 | 1.53 | 5,453.0 | 3,332.4 | 1.64 |
| active | 251.2 | 233.1 | 1.08 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 67.4 | 50.2 | 1.34 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 45.5 | 111.7 | 0.41 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.0 | 16.2 | 1.79 | 1,122.0 | 256.2 | 4.38 |
| journal | 23.4 | 17.1 | 1.37 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 23.6 | 17.1 | 1.38 | 1,327.2 | 286.8 | 4.63 |
| table | 0.6 | 0.5 | 1.11 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 80.1 | 117.2 | 0.68 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.3 | 60.4 | 0.39 | 320.7 | 666.9 | 0.48 |
| lowering-contains | 40.2 | 32.8 | 1.23 | 301.2 | 474.8 | 0.63 |
| lowering-words | 29.3 | 11.7 | 2.50 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.3 | 7.9 | 1.31 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 25.5 | 22.9 | 1.11 | 254.7 | 241.5 | 1.05 |
| lowering-library | 13.4 | 6.0 | 2.22 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.3 | 19.3 | 1.10 | - | - | - |
| minimal | 38.0 | 42.3 | 0.90 | 162.9 | 321.9 | 0.51 |
| bench | 85.0 | 115.6 | 0.74 | 291.1 | 406.9 | 0.72 |
| journal | 53.0 | 61.2 | 0.87 | 196.4 | 338.8 | 0.58 |
| journal-call | 51.8 | 61.4 | 0.84 | 196.5 | 338.8 | 0.58 |
| table | 53.3 | 74.6 | 0.71 | 176.1 | 333.3 | 0.53 |
| lowering | 104.1 | 158.9 | 0.65 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 104.2 | 104.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 29.1 | 13.7 | 2.12 | 548.7 | 196.3 | 2.80 |
| empty | 13.2 | 12.0 | 1.10 | 334.9 | 324.5 | 1.03 |
| rows | 20.4 | 21.6 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 40.5 | 42.6 | 0.95 | 745.2 | 744.2 | 1.00 |
| lookup | 27.4 | 23.4 | 1.17 | 438.6 | 429.2 | 1.02 |
| active | 18.9 | 23.3 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.7 | 44.6 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 19.4 | 14.3 | 1.35 | 428.4 | 316.6 | 1.35 |
| undo | 12.7 | 11.2 | 1.13 | 158.0 | 160.6 | 0.98 |
| journal | 11.8 | 9.8 | 1.20 | 158.6 | 160.4 | 0.99 |
| journal-call | 11.7 | 10.2 | 1.15 | 159.2 | 161.2 | 0.99 |
| table | 0.5 | 0.5 | 1.04 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 31.5 | 29.8 | 1.06 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 10.4 | 9.7 | 1.07 | 99.9 | 87.9 | 1.14 |
| lowering-contains | 4.4 | 5.5 | 0.80 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.5 | 2.5 | 0.97 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.7 | 4.6 | 0.81 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 5.3 | 4.8 | 1.09 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.8 | 2.9 | 0.97 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.8 | 19.4 | 1.13 | - | - | - |
| minimal | 41.3 | 44.7 | 0.92 | 162.2 | 321.5 | 0.50 |
| bench | 192.7 | 414.5 | 0.46 | 200.7 | 351.2 | 0.57 |
| journal | 69.8 | 98.4 | 0.71 | 172.5 | 328.2 | 0.53 |
| journal-call | 69.2 | 99.4 | 0.70 | 172.6 | 328.3 | 0.53 |
| table | 58.2 | 80.5 | 0.72 | 173.0 | 332.4 | 0.52 |
| lowering | 340.3 | 667.6 | 0.51 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
