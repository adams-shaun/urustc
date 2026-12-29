# WASI backend performance

Measured `d0c3ed3a7c69c066fd3838a316a724471b4af2d5` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52429661755)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.83× |
| Stanford/FloatMM | 1.76× |
| Stanford/Puzzle | 0.86× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
