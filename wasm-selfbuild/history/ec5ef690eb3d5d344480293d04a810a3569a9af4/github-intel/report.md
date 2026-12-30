# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 107.0 s | 568.9 s | 5.32× |
| Build the WASI compiler, elapsed | 61.1 s | 293.1 s | 4.80× |
| Rebuild with the WASI compiler, CPU | 163.3 s | 169.3 s | 1.037× |
| Rebuild with the WASI compiler, elapsed | 89.6 s | 92.9 s | 1.033× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52742335248).
