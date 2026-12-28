# x86-64 backend performance

Measured `0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52355717171)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.20× |
| Stanford/FloatMM | 1.06× |
| Stanford/Puzzle | 0.94× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
