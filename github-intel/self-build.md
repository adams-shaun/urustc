# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) · [CI run](https://github.com/urustc/urustc/actions/runs/52022797653) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: Intel(R) Xeon(R) 6975P-C.

Measured compiler: 0c4a0141ff667d5894e148d70b431c5af28f1f48.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.13× | 3.75× |
| Self-built compiler speed | 1.00× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 682.030 |
| Clang | 618.520 |
| GCC-built cppgm | 165.090 |
| Self-built cppgm | 160.400 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 160.116 | 159.192 | 1.01× |
| 2 | 157.420 | 157.254 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.007. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 161.577 | 155.915 | 1.04× |
| 2 | 164.024 | 160.049 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.992. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
