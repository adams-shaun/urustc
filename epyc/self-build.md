# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`ec5ef690e`](https://github.com/urustc/urustc/commit/ec5ef690eb3d5d344480293d04a810a3569a9af4) · [CI run](https://github.com/urustc/urustc/actions/runs/52742335248) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 7763 64-Core Processor.

Measured compiler: ec5ef690eb3d5d344480293d04a810a3569a9af4.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.82× | 4.34× |
| Self-built compiler speed | 1.02× | 1.04× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 1,032.830 |
| Clang | 1,173.630 |
| GCC-built cppgm | 270.540 |
| Self-built cppgm | 262.820 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 274.673 | 266.953 | 1.03× |
| 2 | 280.503 | 276.507 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.972. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 276.742 | 265.234 | 1.04× |
| 2 | 276.558 | 268.319 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.992. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
