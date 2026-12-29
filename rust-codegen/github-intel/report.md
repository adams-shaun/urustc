# Rust code generation against rustc

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.26× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.45× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 259.9 | 239.4 | 1.09 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 447.9 | 95.4 | 4.70 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 798.2 | 243.6 | 3.28 | 6,702.5 | 3,629.2 | 1.85 |
| rows | 141.7 | 47.6 | 2.98 | 1,370.9 | 859.6 | 1.59 |
| tree | 271.9 | 96.1 | 2.83 | 2,386.7 | 1,328.8 | 1.80 |
| lookup | 352.4 | 232.1 | 1.52 | 5,453.0 | 3,332.4 | 1.64 |
| active | 264.6 | 232.6 | 1.14 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 66.7 | 50.0 | 1.34 | 2,419.9 | 2,324.5 | 1.04 |
| hash | 43.0 | 111.1 | 0.39 | 826.9 | 1,559.7 | 0.53 |
| undo | 29.0 | 16.3 | 1.77 | 1,123.6 | 256.2 | 4.39 |
| journal | 23.7 | 17.3 | 1.37 | 1,327.8 | 286.0 | 4.64 |
| journal-call | 23.9 | 17.1 | 1.40 | 1,328.6 | 286.8 | 4.63 |
| table | 0.6 | 0.5 | 1.15 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 79.1 | 116.9 | 0.68 | 820.6 | 969.2 | 0.85 |
| lowering-insert | 23.1 | 60.2 | 0.38 | 317.8 | 667.2 | 0.48 |
| lowering-contains | 39.8 | 32.9 | 1.21 | 293.9 | 474.8 | 0.62 |
| lowering-words | 29.1 | 11.7 | 2.48 | 268.4 | 169.2 | 1.59 |
| lowering-tree | 10.4 | 7.9 | 1.32 | 123.5 | 86.9 | 1.42 |
| lowering-vectors | 26.8 | 22.8 | 1.17 | 269.0 | 241.5 | 1.11 |
| lowering-library | 13.3 | 6.0 | 2.22 | 102.7 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 18.8 | 19.2 | 0.98 | - | - | - |
| minimal | 35.3 | 40.7 | 0.87 | 170.3 | 321.9 | 0.53 |
| bench | 76.6 | 110.7 | 0.69 | 298.6 | 406.9 | 0.73 |
| journal | 53.4 | 58.5 | 0.91 | 203.7 | 338.8 | 0.60 |
| journal-call | 48.8 | 58.3 | 0.84 | 203.7 | 338.8 | 0.60 |
| table | 50.6 | 72.5 | 0.70 | 183.4 | 333.3 | 0.55 |
| lowering | 100.1 | 154.6 | 0.65 | 377.4 | 469.3 | 0.80 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.4 | 0.4 | 0.98 | 0.3 | 0.3 | 0.95 |
| control | 103.9 | 103.9 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 10.9 | 13.7 | 0.80 | 193.5 | 196.3 | 0.99 |
| empty | 13.5 | 11.9 | 1.13 | 365.8 | 324.5 | 1.13 |
| rows | 21.8 | 21.4 | 1.02 | 454.2 | 444.0 | 1.02 |
| tree | 45.8 | 42.3 | 1.08 | 765.9 | 744.2 | 1.03 |
| lookup | 27.5 | 23.3 | 1.18 | 438.8 | 429.2 | 1.02 |
| active | 19.8 | 23.2 | 0.85 | 426.2 | 465.4 | 0.92 |
| snapshot | 44.7 | 44.5 | 1.01 | 2,247.8 | 2,244.5 | 1.00 |
| hash | 23.9 | 14.4 | 1.67 | 537.0 | 316.6 | 1.70 |
| undo | 13.2 | 11.1 | 1.19 | 163.6 | 160.6 | 1.02 |
| journal | 11.8 | 9.8 | 1.20 | 160.8 | 160.4 | 1.00 |
| journal-call | 11.9 | 10.3 | 1.16 | 161.2 | 161.2 | 1.00 |
| table | 0.5 | 0.5 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 30.6 | 29.8 | 1.03 | 132.0 | 120.1 | 1.10 |
| lowering-insert | 10.4 | 9.7 | 1.07 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 4.1 | 5.5 | 0.74 | 89.7 | 102.0 | 0.88 |
| lowering-words | 2.4 | 2.5 | 0.92 | 37.2 | 46.8 | 0.80 |
| lowering-tree | 3.9 | 4.6 | 0.86 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 5.9 | 4.8 | 1.22 | 50.4 | 45.7 | 1.10 |
| lowering-library | 2.9 | 2.9 | 1.02 | 23.1 | 21.9 | 1.05 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.6 | 19.6 | 1.10 | - | - | - |
| minimal | 38.5 | 42.8 | 0.90 | 169.6 | 321.5 | 0.53 |
| bench | 179.9 | 412.1 | 0.44 | 212.5 | 351.2 | 0.61 |
| journal | 68.8 | 99.7 | 0.69 | 181.4 | 328.2 | 0.55 |
| journal-call | 71.0 | 100.5 | 0.71 | 181.4 | 328.3 | 0.55 |
| table | 54.2 | 80.3 | 0.68 | 180.4 | 332.4 | 0.54 |
| lowering | 344.0 | 667.6 | 0.52 | 244.0 | 372.4 | 0.66 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
