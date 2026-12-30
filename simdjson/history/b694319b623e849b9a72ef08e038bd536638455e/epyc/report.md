# simdjson benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.441× | 3.496× | 7.177× | 3.411× |
| scalar | twitter.json | 1.034× | 1.029× | 1.034× | 1.029× |
| scalar | citm_catalog.json | 1.072× | 1.176× | 1.072× | 1.176× |
| sse | Compile | 7.184× | 3.585× | 7.022× | 3.519× |
| sse | twitter.json | 1.034× | 1.022× | 1.034× | 1.022× |
| sse | citm_catalog.json | 1.056× | 1.056× | 1.056× | 1.056× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385)
