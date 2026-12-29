# WASI backend performance

Measured `7acb7850c23494116f6b41d0134ea4567229e447` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52422796166)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.87× |
| Stanford/Bubblesort | 0.96× |
| Stanford/FloatMM | 2.11× |
| Stanford/Puzzle | 0.99× |
| Stanford/Treesort | 1.07× |

The badge gives the geometric mean of the per-program CPU speedups.
