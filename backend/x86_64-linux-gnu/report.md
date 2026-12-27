# x86-64 backend performance

Measured `42e8d622e1e56249f513ef5869c2fdfe64e2f1a9` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52090319098)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.12× |
| Stanford/FloatMM | 1.11× |
| Stanford/Puzzle | 1.08× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
