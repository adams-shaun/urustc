# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 100.3 s | 549.7 s | 5.48× |
| Build the WASI compiler, elapsed | 57.5 s | 283.1 s | 4.92× |
| Rebuild with the WASI compiler, CPU | 159.1 s | 165.5 s | 1.040× |
| Rebuild with the WASI compiler, elapsed | 87.6 s | 90.7 s | 1.035× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52452491253).
