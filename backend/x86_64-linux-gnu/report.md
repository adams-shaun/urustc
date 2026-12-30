# x86-64 backend performance

Measured `b694319b623e849b9a72ef08e038bd536638455e` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52801906385)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.16× |
| Stanford/Bubblesort | 1.05× |
| Stanford/FloatMM | 0.98× |
| Stanford/Puzzle | 1.08× |
| Stanford/Treesort | 1.07× |

The badge gives the geometric mean of the per-program CPU speedups.
