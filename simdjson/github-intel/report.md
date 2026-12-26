# simdjson benchmarks

Compiler: `0c4a0141ff667d5894e148d70b431c5af28f1f48` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.451× | 3.560× | 7.154× | 3.490× |
| scalar | twitter.json | 1.116× | 1.077× | 1.116× | 1.077× |
| scalar | citm_catalog.json | 1.114× | 1.151× | 1.114× | 1.151× |
| sse | Compile | 7.166× | 3.644× | 6.995× | 3.537× |
| sse | twitter.json | 1.059× | 1.017× | 1.059× | 1.017× |
| sse | citm_catalog.json | 1.035× | 1.024× | 1.035× | 1.024× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653)
