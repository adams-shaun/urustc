# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 179.4 s | 1145.8 s | 6.39× |
| Build the WASI compiler, elapsed | 97.0 s | 582.4 s | 6.01× |
| Rebuild with the WASI compiler, CPU | 280.5 s | 295.3 s | 1.054× |
| Rebuild with the WASI compiler, elapsed | 148.3 s | 156.0 s | 1.051× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52744780904).
