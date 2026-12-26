# WASI backend performance

Measured `0c4a0141ff667d5894e148d70b431c5af28f1f48` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52022797653)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.75× |
| Stanford/FloatMM | 2.21× |
| Stanford/Puzzle | 1.07× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
