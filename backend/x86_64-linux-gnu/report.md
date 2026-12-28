# x86-64 backend performance

Measured `85cf165105eee76f4e46893aa9568dad063cc159` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52360571449)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.04× |
| Stanford/Bubblesort | 1.13× |
| Stanford/FloatMM | 1.10× |
| Stanford/Puzzle | 1.08× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
