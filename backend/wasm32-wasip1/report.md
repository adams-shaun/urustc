# WASI backend performance

Measured `1329681d97b5db6abc7da14bed50c66a36cc2519` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52540867917)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.86× |
| Stanford/FloatMM | 2.30× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
