# simdjson benchmarks

Compiler: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.654× | 3.639× | 7.507× | 3.551× |
| scalar | twitter.json | 1.132× | 1.093× | 1.133× | 1.093× |
| scalar | citm_catalog.json | 1.127× | 1.167× | 1.127× | 1.167× |
| sse | Compile | 7.505× | 3.750× | 7.226× | 3.714× |
| sse | twitter.json | 1.060× | 1.020× | 1.061× | 1.020× |
| sse | citm_catalog.json | 1.068× | 1.054× | 1.069× | 1.054× |

Calibration variation above 2%: scalar twitter.json clang cpu A/A before: 1.022×; scalar twitter.json clang wall A/A before: 1.022×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248)
