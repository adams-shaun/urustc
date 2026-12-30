# x86-64 backend performance

Measured `67b440b2930d9ee9b43ea74ee46c555391854029` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52654266994)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.20× |
| Stanford/FloatMM | 1.04× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
