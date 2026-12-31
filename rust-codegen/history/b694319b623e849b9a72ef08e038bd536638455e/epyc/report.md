# Rust code generation against rustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.12× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.28× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.8 | 0.8 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 654.6 | 562.0 | 1.16 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 689.9 | 200.5 | 3.44 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 1,136.6 | 417.2 | 2.72 | 7,010.2 | 3,629.2 | 1.93 |
| rows | 196.0 | 75.7 | 2.59 | 1,393.5 | 859.6 | 1.62 |
| tree | 398.1 | 139.5 | 2.85 | 2,406.9 | 1,328.8 | 1.81 |
| lookup | 637.5 | 358.3 | 1.78 | 5,453.0 | 3,332.4 | 1.64 |
| active | 510.2 | 354.0 | 1.44 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 85.8 | 64.2 | 1.34 | 2,429.7 | 2,324.5 | 1.05 |
| hash | 69.2 | 172.4 | 0.40 | 832.5 | 1,559.7 | 0.53 |
| undo | 48.9 | 26.2 | 1.87 | 1,122.0 | 256.2 | 4.38 |
| journal | 43.8 | 28.0 | 1.57 | 1,326.4 | 286.0 | 4.64 |
| journal-call | 44.3 | 28.4 | 1.56 | 1,327.2 | 286.8 | 4.63 |
| table | 0.9 | 0.9 | 1.07 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 126.8 | 184.9 | 0.69 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 43.3 | 104.6 | 0.41 | 320.7 | 666.8 | 0.48 |
| lowering-contains | 52.5 | 53.7 | 0.98 | 301.2 | 474.8 | 0.63 |
| lowering-words | 40.3 | 17.2 | 2.35 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 20.3 | 11.7 | 1.73 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 39.4 | 40.4 | 0.98 | 254.7 | 241.5 | 1.05 |
| lowering-library | 18.8 | 8.9 | 2.11 | 102.2 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 35.2 | 28.2 | 1.25 | - | - | - |
| minimal | 60.9 | 61.1 | 1.00 | 162.9 | 321.9 | 0.51 |
| bench | 121.8 | 155.0 | 0.79 | 291.1 | 406.9 | 0.72 |
| journal | 78.6 | 85.7 | 0.92 | 196.4 | 338.8 | 0.58 |
| journal-call | 79.2 | 85.4 | 0.93 | 196.5 | 338.8 | 0.58 |
| table | 79.9 | 106.4 | 0.75 | 176.1 | 333.3 | 0.53 |
| lowering | 151.2 | 214.0 | 0.71 | 368.6 | 469.3 | 0.79 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 125.3 | 125.3 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 36.2 | 15.8 | 2.29 | 548.7 | 196.3 | 2.80 |
| empty | 24.0 | 23.9 | 1.00 | 334.9 | 324.5 | 1.03 |
| rows | 31.4 | 32.0 | 0.98 | 444.0 | 444.0 | 1.00 |
| tree | 59.0 | 61.1 | 0.97 | 745.2 | 744.2 | 1.00 |
| lookup | 31.7 | 33.7 | 0.94 | 438.6 | 429.2 | 1.02 |
| active | 26.7 | 30.7 | 0.87 | 426.2 | 465.4 | 0.92 |
| snapshot | 52.4 | 52.3 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 30.4 | 22.6 | 1.35 | 428.4 | 316.6 | 1.35 |
| undo | 18.4 | 17.5 | 1.05 | 158.0 | 160.6 | 0.98 |
| journal | 17.1 | 14.3 | 1.20 | 158.6 | 160.4 | 0.99 |
| journal-call | 17.2 | 14.6 | 1.18 | 159.2 | 161.2 | 0.99 |
| table | 0.8 | 0.9 | 0.98 | 0.3 | 0.3 | 0.96 |
| lowering-lookup | 38.5 | 38.0 | 1.01 | 133.7 | 120.1 | 1.11 |
| lowering-insert | 17.1 | 15.6 | 1.09 | 100.0 | 87.9 | 1.14 |
| lowering-contains | 7.0 | 8.4 | 0.83 | 96.5 | 102.0 | 0.95 |
| lowering-words | 3.1 | 3.8 | 0.83 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 4.1 | 6.2 | 0.66 | 31.8 | 37.8 | 0.84 |
| lowering-vectors | 7.3 | 6.7 | 1.10 | 48.9 | 45.7 | 1.07 |
| lowering-library | 3.7 | 3.8 | 0.98 | 22.3 | 21.9 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 37.9 | 28.4 | 1.33 | - | - | - |
| minimal | 64.8 | 64.1 | 1.01 | 162.2 | 321.5 | 0.50 |
| bench | 265.3 | 521.8 | 0.51 | 200.7 | 351.2 | 0.57 |
| journal | 105.5 | 134.1 | 0.79 | 172.5 | 328.2 | 0.53 |
| journal-call | 105.2 | 135.0 | 0.78 | 172.6 | 328.3 | 0.53 |
| table | 84.7 | 113.7 | 0.74 | 173.0 | 332.4 | 0.52 |
| lowering | 459.9 | 828.8 | 0.55 | 231.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
