# x86-64 backend performance

Measured `7acb7850c23494116f6b41d0134ea4567229e447` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52422796166)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.21× |
| Stanford/FloatMM | 1.05× |
| Stanford/Puzzle | 0.94× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
