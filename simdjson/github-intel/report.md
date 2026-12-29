# simdjson benchmarks

Compiler: `7acb7850c23494116f6b41d0134ea4567229e447` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.380× | 3.525× | 7.176× | 3.427× |
| scalar | twitter.json | 1.209× | 1.063× | 1.209× | 1.063× |
| scalar | citm_catalog.json | 1.143× | 1.117× | 1.142× | 1.117× |
| sse | Compile | 7.168× | 3.536× | 6.969× | 3.417× |
| sse | twitter.json | 0.983× | 0.983× | 0.983× | 0.983× |
| sse | citm_catalog.json | 1.019× | 1.051× | 1.019× | 1.051× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166)
