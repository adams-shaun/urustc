# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 248.8 s | 1713.0 s | 6.88× |
| Build the WASI compiler, elapsed | 132.1 s | 866.8 s | 6.56× |
| Rebuild with the WASI compiler, CPU | 424.8 s | 445.1 s | 1.048× |
| Rebuild with the WASI compiler, elapsed | 221.0 s | 231.1 s | 1.046× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52757045225).
