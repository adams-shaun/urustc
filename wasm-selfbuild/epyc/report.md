# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 188.3 s | 1151.0 s | 6.11× |
| Build the WASI compiler, elapsed | 102.0 s | 584.7 s | 5.73× |
| Rebuild with the WASI compiler, CPU | 288.2 s | 302.1 s | 1.049× |
| Rebuild with the WASI compiler, elapsed | 152.2 s | 159.3 s | 1.045× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52022797653).
