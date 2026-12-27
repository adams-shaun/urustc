# WASI backend performance

Measured `42e8d622e1e56249f513ef5869c2fdfe64e2f1a9` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52090319098)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.99× |
| Stanford/Bubblesort | 0.86× |
| Stanford/FloatMM | 2.03× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 1.05× |

The badge gives the geometric mean of the per-program CPU speedups.
