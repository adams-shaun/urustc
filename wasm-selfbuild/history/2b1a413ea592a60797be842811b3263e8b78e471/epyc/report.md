# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 128.2 s | 799.8 s | 6.24× |
| Build the WASI compiler, elapsed | 71.6 s | 407.9 s | 5.70× |
| Rebuild with the WASI compiler, CPU | 184.4 s | 193.6 s | 1.051× |
| Rebuild with the WASI compiler, elapsed | 99.9 s | 104.7 s | 1.047× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52015012447).
