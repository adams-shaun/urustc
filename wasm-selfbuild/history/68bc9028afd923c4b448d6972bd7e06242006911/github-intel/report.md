# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 102.7 s | 554.8 s | 5.40× |
| Build the WASI compiler, elapsed | 59.0 s | 286.1 s | 4.85× |
| Rebuild with the WASI compiler, CPU | 161.0 s | 167.6 s | 1.041× |
| Rebuild with the WASI compiler, elapsed | 88.5 s | 91.8 s | 1.037× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52160933178).
