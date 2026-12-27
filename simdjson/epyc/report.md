# simdjson benchmarks

Compiler: `68bc9028afd923c4b448d6972bd7e06242006911` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.776× | 3.677× | 7.366× | 3.486× |
| scalar | twitter.json | 1.061× | 1.059× | 1.061× | 1.059× |
| scalar | citm_catalog.json | 1.071× | 1.191× | 1.071× | 1.191× |
| sse | Compile | 7.413× | 3.727× | 7.083× | 3.550× |
| sse | twitter.json | 1.010× | 0.999× | 1.010× | 0.999× |
| sse | citm_catalog.json | 1.065× | 1.051× | 1.065× | 1.051× |

Calibration variation above 2%: scalar Compile clang cpu A/A before: 0.970×; scalar Compile clang wall A/A before: 0.968×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178)
