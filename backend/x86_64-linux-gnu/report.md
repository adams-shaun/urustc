# x86-64 backend performance

Measured `bba7755388487c5b67c5098b65f56a3eace2b669` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52006526969)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.25× |
| Stanford/FloatMM | 1.01× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 0.95× |

The badge gives the geometric mean of the per-program CPU speedups.
