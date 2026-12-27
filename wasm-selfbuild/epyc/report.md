# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 134.6 s | 852.3 s | 6.33× |
| Build the WASI compiler, elapsed | 75.2 s | 434.8 s | 5.78× |
| Rebuild with the WASI compiler, CPU | 198.8 s | 213.6 s | 1.070× |
| Rebuild with the WASI compiler, elapsed | 107.3 s | 114.8 s | 1.066× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52069929121).
