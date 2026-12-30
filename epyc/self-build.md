# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`766be12ee`](https://github.com/urustc/urustc/commit/766be12ee87d207f9e4ec55feb3e06a1678d2e06) · [CI run](https://github.com/urustc/urustc/actions/runs/52760970501) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: 766be12ee87d207f9e4ec55feb3e06a1678d2e06.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.94× | 3.67× |
| Self-built compiler speed | 0.98× | 1.04× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 586.720 |
| Clang | 546.000 |
| GCC-built cppgm | 148.730 |
| Self-built cppgm | 145.980 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 150.182 | 152.145 | 0.99× |
| 2 | 140.068 | 145.236 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.020. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 159.751 | 153.248 | 1.04× |
| 2 | 156.821 | 150.868 | 1.04× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.974. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
