# simdjson benchmarks

Compiler: `67b440b2930d9ee9b43ea74ee46c555391854029` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.164× | 3.328× | 6.950× | 3.259× |
| scalar | twitter.json | 1.080× | 0.971× | 1.079× | 0.971× |
| scalar | citm_catalog.json | 1.132× | 1.110× | 1.132× | 1.110× |
| sse | Compile | 6.935× | 3.323× | 6.592× | 3.212× |
| sse | twitter.json | 1.034× | 1.008× | 1.034× | 1.008× |
| sse | citm_catalog.json | 1.015× | 1.051× | 1.015× | 1.052× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994)
