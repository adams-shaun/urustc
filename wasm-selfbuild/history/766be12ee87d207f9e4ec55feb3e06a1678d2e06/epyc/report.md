# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 250.3 s | 1741.5 s | 6.96× |
| Build the WASI compiler, elapsed | 133.0 s | 881.1 s | 6.63× |
| Rebuild with the WASI compiler, CPU | 429.8 s | 449.1 s | 1.045× |
| Rebuild with the WASI compiler, elapsed | 223.1 s | 233.1 s | 1.043× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52760970501).
