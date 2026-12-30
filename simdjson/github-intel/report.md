# simdjson benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.774× | 3.320× | 6.590× | 3.262× |
| scalar | twitter.json | 1.081× | 0.987× | 1.081× | 0.987× |
| scalar | citm_catalog.json | 1.141× | 1.140× | 1.141× | 1.140× |
| sse | Compile | 6.848× | 3.250× | 6.587× | 3.199× |
| sse | twitter.json | 0.993× | 0.992× | 0.993× | 0.992× |
| sse | citm_catalog.json | 1.028× | 1.059× | 1.028× | 1.059× |

Calibration variation above 2%: scalar Compile gcc cpu A/A before: 1.021×; scalar Compile gcc wall A/A before: 1.022×; scalar Compile clang cpu A/A before: 0.979×; scalar Compile clang wall A/A before: 0.978×; scalar twitter.json gcc cpu A/A after: 1.032×; scalar twitter.json gcc wall A/A after: 1.030×; scalar twitter.json clang cpu A/A before: 0.970×; scalar twitter.json clang wall A/A before: 0.970×; scalar citm_catalog.json gcc cpu A/A before: 0.961×; scalar citm_catalog.json gcc wall A/A before: 0.961×; scalar citm_catalog.json clang cpu A/A before: 1.023×; scalar citm_catalog.json clang wall A/A before: 1.023×; sse Compile gcc cpu A/A after: 0.972×; sse Compile gcc wall A/A after: 0.974×; sse twitter.json clang cpu A/A after: 1.022×; sse twitter.json clang wall A/A after: 1.022×; sse citm_catalog.json clang cpu A/A after: 1.025×; sse citm_catalog.json clang wall A/A after: 1.025×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475)
