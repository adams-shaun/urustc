# Godot headless benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1056.13 | 272.87 |
| gcc | 4142.92 | 1049.62 |
| clang | 3710.37 | 947.00 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.045× | 0.985× | 1.050× | 0.983× |
| arrays | 0.871× | 0.947× | 0.845× | 0.937× |
| strings | 1.010× | 0.986× | 1.009× | 0.984× |
| geometry | 0.908× | 0.896× | 0.887× | 0.879× |
| scene | 1.041× | 1.016× | 1.046× | 1.019× |

A/A variation above 2%: none. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.50 | 12.13 | 11.32 |
| arrays | 4.40 | 3.74 | 4.11 |
| strings | 37.93 | 38.23 | 37.35 |
| geometry | 9.68 | 8.57 | 8.50 |
| scene | 17.96 | 18.83 | 18.23 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.13 | 12.25 | -1.0% | `766be12ee` | steady |
| arrays | GCC | 3.74 | 3.73 | +0.2% | `766be12ee` | steady |
| strings | GCC | 38.23 | 37.86 | +1.0% | `766be12ee` | steady |
| geometry | GCC | 8.57 | 8.69 | -1.5% | `766be12ee` | steady |
| scene | GCC | 18.83 | 20.22 | -6.9% | `766be12ee` | **reference moved** |
| dispatch | Clang | 11.32 | 11.40 | -0.7% | `766be12ee` | steady |
| arrays | Clang | 4.11 | 4.11 | +0.1% | `766be12ee` | steady |
| strings | Clang | 37.35 | 37.68 | -0.9% | `766be12ee` | steady |
| geometry | Clang | 8.50 | 8.51 | -0.1% | `766be12ee` | steady |
| scene | Clang | 18.23 | 18.09 | +0.8% | `766be12ee` | steady |

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52804612523)
