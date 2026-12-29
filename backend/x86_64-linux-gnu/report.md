# x86-64 backend performance

Measured `1329681d97b5db6abc7da14bed50c66a36cc2519` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52540867917)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.17× |
| Stanford/Bubblesort | 1.05× |
| Stanford/FloatMM | 0.99× |
| Stanford/Puzzle | 1.08× |
| Stanford/Treesort | 1.04× |

The badge gives the geometric mean of the per-program CPU speedups.
