# x86-64 backend performance

Measured `a39549a7aade6387ab8cecca346ec5859ebbf656` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/52452491253)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.25× |
| Stanford/FloatMM | 1.02× |
| Stanford/Puzzle | 0.83× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
