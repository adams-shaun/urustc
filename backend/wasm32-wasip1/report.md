# WASI backend performance

Measured `ec5ef690eb3d5d344480293d04a810a3569a9af4` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52744780904)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.85× |
| Stanford/FloatMM | 2.32× |
| Stanford/Puzzle | 0.85× |
| Stanford/Treesort | 0.95× |

The badge gives the geometric mean of the per-program CPU speedups.
