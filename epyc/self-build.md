# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`1329681d9`](https://github.com/urustc/urustc/commit/1329681d97b5db6abc7da14bed50c66a36cc2519) · [CI run](https://github.com/urustc/urustc/actions/runs/52540867917) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 7763 64-Core Processor.

Measured compiler: 1329681d97b5db6abc7da14bed50c66a36cc2519.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.90× | 4.31× |
| Self-built compiler speed | 1.02× | 1.04× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 1,010.570 |
| Clang | 1,115.830 |
| GCC-built cppgm | 259.060 |
| Self-built cppgm | 255.400 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 255.811 | 251.502 | 1.02× |
| 2 | 259.648 | 256.307 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.998. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 270.044 | 259.595 | 1.04× |
| 2 | 270.317 | 260.811 | 1.04× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
