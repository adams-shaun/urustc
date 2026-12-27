# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`42e8d622e`](https://github.com/urustc/urustc/commit/42e8d622e1e56249f513ef5869c2fdfe64e2f1a9) · [CI run](https://github.com/urustc/urustc/actions/runs/52090319098) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: 42e8d622e1e56249f513ef5869c2fdfe64e2f1a9.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.99× | 3.72× |
| Self-built compiler speed | 1.00× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 573.910 |
| Clang | 535.290 |
| GCC-built cppgm | 143.740 |
| Self-built cppgm | 145.020 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 146.757 | 147.319 | 1.00× |
| 2 | 146.004 | 144.779 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 146.409 | 143.155 | 1.02× |
| 2 | 147.953 | 144.122 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
