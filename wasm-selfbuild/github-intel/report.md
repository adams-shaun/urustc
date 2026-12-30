# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 181.7 s | 1029.5 s | 5.66× |
| Build the WASI compiler, elapsed | 98.4 s | 523.6 s | 5.32× |
| Rebuild with the WASI compiler, CPU | 269.8 s | 281.1 s | 1.040× |
| Rebuild with the WASI compiler, elapsed | 143.3 s | 148.7 s | 1.034× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/52746381823).
