# x86-64 backend performance

Measured `b694319b623e849b9a72ef08e038bd536638455e` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52806522475)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.21× |
| Stanford/FloatMM | 1.06× |
| Stanford/Puzzle | 0.97× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
