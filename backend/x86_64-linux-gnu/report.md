# x86-64 backend performance

Measured `766be12ee87d207f9e4ec55feb3e06a1678d2e06` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52760970501)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.25× |
| Stanford/FloatMM | 1.02× |
| Stanford/Puzzle | 0.83× |
| Stanford/Treesort | 0.94× |

The badge gives the geometric mean of the per-program CPU speedups.
