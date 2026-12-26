# simdjson benchmarks

Compiler: `2b1a413ea592a60797be842811b3263e8b78e471` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.233× | 3.768× | 6.909× | 3.599× |
| scalar | twitter.json | 1.145× | 1.036× | 1.145× | 1.036× |
| scalar | citm_catalog.json | 1.054× | 1.061× | 1.054× | 1.061× |
| sse | Compile | 7.244× | 3.964× | 6.993× | 3.854× |
| sse | twitter.json | 1.035× | 1.025× | 1.035× | 1.025× |
| sse | citm_catalog.json | 1.051× | 1.038× | 1.051× | 1.038× |

Calibration variation above 2%: scalar twitter.json clang cpu A/A after: 0.944×; scalar twitter.json clang wall A/A after: 0.944×; sse citm_catalog.json clang cpu A/A before: 1.021×; sse citm_catalog.json clang wall A/A before: 1.021×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447)
