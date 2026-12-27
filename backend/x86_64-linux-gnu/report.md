# x86-64 backend performance

Measured `0c4a0141ff667d5894e148d70b431c5af28f1f48` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52022797653)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 1.06× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 0.97× |

The badge gives the geometric mean of the per-program CPU speedups.
