# x86-64 backend performance

Measured `ec5ef690eb3d5d344480293d04a810a3569a9af4` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52746381823)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.15× |
| Stanford/FloatMM | 1.27× |
| Stanford/Puzzle | 0.92× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
