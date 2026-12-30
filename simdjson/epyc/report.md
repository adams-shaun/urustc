# simdjson benchmarks

Compiler: `766be12ee87d207f9e4ec55feb3e06a1678d2e06` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.370× | 3.343× | 6.986× | 3.288× |
| scalar | twitter.json | 1.074× | 1.040× | 1.074× | 1.040× |
| scalar | citm_catalog.json | 1.084× | 1.070× | 1.084× | 1.070× |
| sse | Compile | 7.132× | 3.296× | 6.828× | 3.147× |
| sse | twitter.json | 1.009× | 1.019× | 1.009× | 1.019× |
| sse | citm_catalog.json | 1.023× | 1.083× | 1.023× | 1.083× |

Calibration variation above 2%: scalar Compile clang cpu A/A after: 1.021×; scalar twitter.json gcc cpu A/A after: 1.030×; scalar twitter.json gcc wall A/A after: 1.030×; sse Compile gcc cpu A/A before: 0.931×; sse Compile gcc wall A/A before: 0.924×; sse Compile clang cpu A/A before: 1.031×; sse Compile clang wall A/A before: 1.024×; sse twitter.json gcc cpu A/A before: 1.063×; sse twitter.json gcc wall A/A before: 1.063×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501)
