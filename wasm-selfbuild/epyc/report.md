# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 249.8 s | 1750.0 s | 7.00× |
| Build the WASI compiler, elapsed | 132.5 s | 885.4 s | 6.68× |
| Rebuild with the WASI compiler, CPU | 433.5 s | 456.3 s | 1.057× |
| Rebuild with the WASI compiler, elapsed | 225.3 s | 236.8 s | 1.056× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52654266994).
