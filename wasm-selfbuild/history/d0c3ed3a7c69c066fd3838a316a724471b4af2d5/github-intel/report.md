# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 144.9 s | 873.7 s | 6.03× |
| Build the WASI compiler, elapsed | 80.2 s | 445.1 s | 5.55× |
| Rebuild with the WASI compiler, CPU | 214.9 s | 224.3 s | 1.043× |
| Rebuild with the WASI compiler, elapsed | 115.7 s | 120.2 s | 1.038× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6973P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52429661755).
