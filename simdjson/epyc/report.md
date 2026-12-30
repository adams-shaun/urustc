# simdjson benchmarks

Compiler: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.614× | 3.594× | 7.096× | 3.382× |
| scalar | twitter.json | 1.037× | 1.034× | 1.038× | 1.034× |
| scalar | citm_catalog.json | 1.074× | 1.186× | 1.074× | 1.186× |
| sse | Compile | 7.225× | 3.618× | 7.106× | 3.489× |
| sse | twitter.json | 1.041× | 1.028× | 1.041× | 1.028× |
| sse | citm_catalog.json | 1.058× | 1.058× | 1.058× | 1.058× |

Calibration variation above 2%: scalar Compile clang cpu A/A after: 1.021×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823)
