# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`a39549a7a`](https://github.com/urustc/urustc/commit/a39549a7aade6387ab8cecca346ec5859ebbf656) · [CI run](https://github.com/urustc/urustc/actions/runs/52452491253) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: a39549a7aade6387ab8cecca346ec5859ebbf656.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.93× | 3.77× |
| Self-built compiler speed | 1.02× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 571.700 |
| Clang | 547.780 |
| GCC-built cppgm | 145.380 |
| Self-built cppgm | 147.490 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 143.970 | 142.629 | 1.01× |
| 2 | 146.525 | 143.063 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 145.972 | 144.108 | 1.01× |
| 2 | 145.414 | 142.716 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.984. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
