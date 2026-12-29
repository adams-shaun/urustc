# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) · [CI run](https://github.com/urustc/urustc/actions/runs/52422796166) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

Measured compiler: 7acb7850c23494116f6b41d0134ea4567229e447.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.13× | 3.54× |
| Self-built compiler speed | 1.02× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 909.910 |
| Clang | 781.340 |
| GCC-built cppgm | 220.490 |
| Self-built cppgm | 213.920 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 213.941 | 210.373 | 1.02× |
| 2 | 218.968 | 215.984 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.995. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 206.445 | 199.429 | 1.04× |
| 2 | 204.945 | 199.615 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.009. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
