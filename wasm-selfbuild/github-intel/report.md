# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 224.7 s | 1249.7 s | 5.56× |
| Build the WASI compiler, elapsed | 120.4 s | 635.0 s | 5.27× |
| Rebuild with the WASI compiler, CPU | 327.4 s | 344.1 s | 1.049× |
| Rebuild with the WASI compiler, elapsed | 172.3 s | 180.8 s | 1.047× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52540867917).
