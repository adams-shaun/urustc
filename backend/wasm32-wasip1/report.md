# WASI backend performance

Measured `766be12ee87d207f9e4ec55feb3e06a1678d2e06` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52760970501)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.98× |
| Stanford/Bubblesort | 0.81× |
| Stanford/FloatMM | 2.01× |
| Stanford/Puzzle | 0.79× |
| Stanford/Treesort | 1.06× |

The badge gives the geometric mean of the per-program CPU speedups.
