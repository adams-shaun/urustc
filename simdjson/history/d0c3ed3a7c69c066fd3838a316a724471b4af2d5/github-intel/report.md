# simdjson benchmarks

Compiler: `d0c3ed3a7c69c066fd3838a316a724471b4af2d5` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.471× | 3.417× | 7.270× | 3.403× |
| scalar | twitter.json | 1.152× | 1.034× | 1.152× | 1.034× |
| scalar | citm_catalog.json | 1.145× | 1.126× | 1.145× | 1.126× |
| sse | Compile | 7.189× | 3.470× | 6.990× | 3.421× |
| sse | twitter.json | 1.009× | 0.989× | 1.009× | 0.989× |
| sse | citm_catalog.json | 1.010× | 1.047× | 1.010× | 1.047× |

Calibration variation above 2%: sse twitter.json clang cpu A/A before: 1.031×; sse twitter.json clang wall A/A before: 1.031×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755)
