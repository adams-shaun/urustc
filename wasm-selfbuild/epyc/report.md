# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 246.4 s | 1721.6 s | 6.99× |
| Build the WASI compiler, elapsed | 130.7 s | 870.8 s | 6.66× |
| Rebuild with the WASI compiler, CPU | 423.5 s | 445.8 s | 1.053× |
| Rebuild with the WASI compiler, elapsed | 220.2 s | 231.6 s | 1.052× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52804612523).
