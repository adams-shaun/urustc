# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 132.1 s | 873.3 s | 6.61× |
| Build the WASI compiler, elapsed | 73.4 s | 445.5 s | 6.07× |
| Rebuild with the WASI compiler, CPU | 200.7 s | 213.5 s | 1.062× |
| Rebuild with the WASI compiler, elapsed | 108.2 s | 114.6 s | 1.059× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52360571449).
