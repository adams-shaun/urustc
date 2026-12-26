# simdjson benchmarks

Compiler: `bba7755388487c5b67c5098b65f56a3eace2b669` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.233× | 3.775× | 6.909× | 3.654× |
| scalar | twitter.json | 1.135× | 1.043× | 1.135× | 1.043× |
| scalar | citm_catalog.json | 1.054× | 1.098× | 1.053× | 1.098× |
| sse | Compile | 7.152× | 4.042× | 7.064× | 3.896× |
| sse | twitter.json | 1.038× | 1.029× | 1.038× | 1.029× |
| sse | citm_catalog.json | 1.052× | 1.033× | 1.052× | 1.034× |

Calibration variation above 2%: scalar Compile gcc cpu A/A before: 0.977×; scalar Compile gcc cpu A/A after: 1.033×; scalar Compile gcc wall A/A before: 0.977×; scalar Compile gcc wall A/A after: 1.031×; scalar Compile clang cpu A/A after: 1.021×; scalar Compile clang wall A/A after: 1.023×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969)
