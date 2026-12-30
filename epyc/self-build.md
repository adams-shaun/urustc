# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`b694319b6`](https://github.com/urustc/urustc/commit/b694319b623e849b9a72ef08e038bd536638455e) · [CI run](https://github.com/urustc/urustc/actions/runs/52804612523) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: b694319b623e849b9a72ef08e038bd536638455e.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.92× | 3.73× |
| Self-built compiler speed | 1.03× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 583.230 |
| Clang | 555.760 |
| GCC-built cppgm | 148.950 |
| Self-built cppgm | 150.340 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 150.778 | 144.872 | 1.04× |
| 2 | 154.171 | 150.528 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.988. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 148.334 | 144.526 | 1.03× |
| 2 | 152.046 | 147.008 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.995. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
