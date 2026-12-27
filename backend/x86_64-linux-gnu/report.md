# x86-64 backend performance

Measured `dd2aa5ce8f70f5ab30d7f8468790314a39af1058` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52069929121)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.18× |
| Stanford/FloatMM | 1.32× |
| Stanford/Puzzle | 0.93× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
