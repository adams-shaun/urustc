# WASI backend performance

Measured `766be12ee87d207f9e4ec55feb3e06a1678d2e06` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52757045225)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.99× |
| Stanford/Bubblesort | 0.81× |
| Stanford/FloatMM | 1.94× |
| Stanford/Puzzle | 0.82× |
| Stanford/Treesort | 1.13× |

The badge gives the geometric mean of the per-program CPU speedups.
