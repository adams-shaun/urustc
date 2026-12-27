# WASI backend performance

Measured `dd2aa5ce8f70f5ab30d7f8468790314a39af1058` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52069929121)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 0.85× |
| Stanford/FloatMM | 1.70× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
