# simdjson benchmarks

Compiler: `42e8d622e1e56249f513ef5869c2fdfe64e2f1a9` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.877× | 4.065× | 7.451× | 3.887× |
| scalar | twitter.json | 1.138× | 1.043× | 1.138× | 1.043× |
| scalar | citm_catalog.json | 1.075× | 1.108× | 1.075× | 1.108× |
| sse | Compile | 7.603× | 4.269× | 7.313× | 4.107× |
| sse | twitter.json | 1.014× | 1.009× | 1.013× | 1.009× |
| sse | citm_catalog.json | 1.047× | 1.032× | 1.047× | 1.032× |

Calibration variation above 2%: scalar twitter.json gcc cpu A/A after: 1.028×; scalar twitter.json gcc wall A/A after: 1.028×; scalar citm_catalog.json gcc cpu A/A after: 1.020×; scalar citm_catalog.json gcc wall A/A after: 1.021×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098)
