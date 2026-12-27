# simdjson benchmarks

Compiler: `dd2aa5ce8f70f5ab30d7f8468790314a39af1058` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.483× | 3.433× | 7.234× | 3.362× |
| scalar | twitter.json | 1.151× | 1.037× | 1.151× | 1.037× |
| scalar | citm_catalog.json | 1.147× | 1.129× | 1.147× | 1.129× |
| sse | Compile | 7.218× | 3.466× | 6.990× | 3.422× |
| sse | twitter.json | 1.012× | 0.983× | 1.012× | 0.983× |
| sse | citm_catalog.json | 1.013× | 1.047× | 1.013× | 1.047× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121)
