# simdjson benchmarks

Compiler: `a39549a7aade6387ab8cecca346ec5859ebbf656` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.361× | 3.367× | 7.194× | 3.362× |
| scalar | twitter.json | 1.085× | 0.970× | 1.085× | 0.970× |
| scalar | citm_catalog.json | 1.129× | 1.117× | 1.129× | 1.117× |
| sse | Compile | 7.060× | 3.428× | 6.922× | 3.273× |
| sse | twitter.json | 1.038× | 1.008× | 1.038× | 1.008× |
| sse | citm_catalog.json | 1.018× | 1.053× | 1.018× | 1.053× |

Calibration variation above 2%: sse citm_catalog.json gcc cpu A/A before: 1.023×; sse citm_catalog.json gcc wall A/A before: 1.023×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253)
