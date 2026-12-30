# x86-64 backend performance

Measured `766be12ee87d207f9e4ec55feb3e06a1678d2e06` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52757045225)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.05× |
| Stanford/FloatMM | 1.06× |
| Stanford/Puzzle | 0.90× |
| Stanford/Treesort | 0.95× |

The badge gives the geometric mean of the per-program CPU speedups.
