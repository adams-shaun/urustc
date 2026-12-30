# WASI backend performance

Measured `67b440b2930d9ee9b43ea74ee46c555391854029` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52654266994)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.17× |
| Stanford/FloatMM | 2.11× |
| Stanford/Puzzle | 0.80× |
| Stanford/Treesort | 1.09× |

The badge gives the geometric mean of the per-program CPU speedups.
