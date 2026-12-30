# x86-64 backend performance

Measured `ec5ef690eb3d5d344480293d04a810a3569a9af4` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52742335248)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.21× |
| Stanford/FloatMM | 1.04× |
| Stanford/Puzzle | 0.97× |
| Stanford/Treesort | 0.94× |

The badge gives the geometric mean of the per-program CPU speedups.
