# WASI backend performance

Measured `0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52355717171)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.91× |
| Stanford/FloatMM | 1.61× |
| Stanford/Puzzle | 0.99× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
