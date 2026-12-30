# simdjson benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.528× | 3.540× | 7.106× | 3.373× |
| scalar | twitter.json | 1.028× | 1.037× | 1.028× | 1.037× |
| scalar | citm_catalog.json | 1.059× | 1.196× | 1.059× | 1.196× |
| sse | Compile | 7.202× | 3.645× | 6.899× | 3.491× |
| sse | twitter.json | 1.036× | 1.023× | 1.036× | 1.023× |
| sse | citm_catalog.json | 1.059× | 1.056× | 1.059× | 1.056× |

Calibration variation above 2%: sse citm_catalog.json clang cpu A/A before: 0.980×; sse citm_catalog.json clang wall A/A before: 0.980×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523)
