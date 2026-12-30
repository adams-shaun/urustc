# WASI backend performance

Measured `b694319b623e849b9a72ef08e038bd536638455e` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52806522475)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.97× |
| Stanford/FloatMM | 1.80× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 0.92× |

The badge gives the geometric mean of the per-program CPU speedups.
