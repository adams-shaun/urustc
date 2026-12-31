# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 127.6 s | 812.0 s | 6.36× |
| Build the WASI compiler, elapsed | 71.3 s | 414.5 s | 5.81× |
| Rebuild with the WASI compiler, CPU | 194.1 s | 202.2 s | 1.044× |
| Rebuild with the WASI compiler, elapsed | 105.2 s | 109.1 s | 1.039× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52806522475).
