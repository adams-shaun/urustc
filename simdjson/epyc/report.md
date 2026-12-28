# simdjson benchmarks

Compiler: `0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.824× | 4.078× | 7.390× | 3.857× |
| scalar | twitter.json | 1.135× | 1.037× | 1.135× | 1.037× |
| scalar | citm_catalog.json | 1.067× | 1.135× | 1.067× | 1.134× |
| sse | Compile | 7.587× | 4.314× | 7.485× | 4.242× |
| sse | twitter.json | 1.016× | 1.008× | 1.016× | 1.008× |
| sse | citm_catalog.json | 1.048× | 1.032× | 1.048× | 1.032× |

Calibration variation above 2%: scalar citm_catalog.json gcc cpu A/A after: 0.971×; scalar citm_catalog.json gcc wall A/A after: 0.971×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52355717171)
