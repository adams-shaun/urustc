# simdjson benchmarks

Compiler: `85cf165105eee76f4e46893aa9568dad063cc159` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.788× | 3.505× | 7.252× | 3.262× |
| scalar | twitter.json | 1.045× | 1.035× | 1.045× | 1.035× |
| scalar | citm_catalog.json | 1.062× | 1.084× | 1.062× | 1.084× |
| sse | Compile | 7.432× | 3.485× | 7.103× | 3.335× |
| sse | twitter.json | 0.979× | 0.966× | 0.979× | 0.966× |
| sse | citm_catalog.json | 1.020× | 1.063× | 1.020× | 1.062× |

Calibration variation above 2%: scalar Compile gcc cpu A/A after: 0.950×; scalar Compile gcc wall A/A after: 0.949×; scalar twitter.json gcc cpu A/A before: 0.970×; scalar twitter.json gcc wall A/A before: 0.970×; scalar citm_catalog.json gcc cpu A/A after: 1.046×; scalar citm_catalog.json gcc wall A/A after: 1.046×; scalar citm_catalog.json clang cpu A/A before: 1.040×; scalar citm_catalog.json clang wall A/A before: 1.040×; sse Compile gcc cpu A/A before: 1.025×; sse Compile gcc wall A/A before: 1.022×; sse twitter.json clang cpu A/A after: 0.961×; sse twitter.json clang wall A/A after: 0.961×. No observations are dropped.

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449)
