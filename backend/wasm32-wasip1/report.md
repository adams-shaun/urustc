# WASI backend performance

Measured `68bc9028afd923c4b448d6972bd7e06242006911` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52160933178)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.97× |
| Stanford/Bubblesort | 0.92× |
| Stanford/FloatMM | 1.92× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
