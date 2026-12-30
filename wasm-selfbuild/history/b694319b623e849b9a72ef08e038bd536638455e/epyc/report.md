# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 250.2 s | 1741.0 s | 6.96× |
| Build the WASI compiler, elapsed | 132.9 s | 880.9 s | 6.63× |
| Rebuild with the WASI compiler, CPU | 426.0 s | 450.2 s | 1.055× |
| Rebuild with the WASI compiler, elapsed | 221.6 s | 233.5 s | 1.053× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52801906385).
