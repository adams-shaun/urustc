# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`ec5ef690e`](https://github.com/urustc/urustc/commit/ec5ef690eb3d5d344480293d04a810a3569a9af4) · [CI run](https://github.com/urustc/urustc/actions/runs/52746381823) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: Intel(R) Xeon(R) 6975P-C.

Measured compiler: ec5ef690eb3d5d344480293d04a810a3569a9af4.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.14× | 3.70× |
| Self-built compiler speed | 1.01× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 685.110 |
| Clang | 612.010 |
| GCC-built cppgm | 165.300 |
| Self-built cppgm | 161.550 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 165.159 | 162.747 | 1.01× |
| 2 | 164.084 | 163.197 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 166.254 | 163.027 | 1.02× |
| 2 | 166.883 | 163.011 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.007. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
