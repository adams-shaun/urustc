# x86-64 backend performance

Measured `d0c3ed3a7c69c066fd3838a316a724471b4af2d5` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52429661755)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.03× |
| Stanford/FloatMM | 1.07× |
| Stanford/Puzzle | 0.96× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
