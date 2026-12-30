# Godot headless benchmarks

Compiler: `766be12ee87d207f9e4ec55feb3e06a1678d2e06` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1083.88 | 280.28 |
| gcc | 4336.50 | 1097.89 |
| clang | 3740.62 | 960.03 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.060× | 1.004× | 1.063× | 1.004× |
| arrays | 0.842× | 0.929× | 0.837× | 0.927× |
| strings | 0.992× | 0.998× | 0.991× | 0.998× |
| geometry | 0.897× | 0.884× | 0.894× | 0.881× |
| scene | 1.085× | 0.998× | 1.088× | 0.998× |

A/A variation above 2%: dispatch gcc cpu before: 1.045×; dispatch gcc measured_wall before: 1.047×; dispatch clang cpu before: 1.029×; dispatch clang measured_wall before: 1.029×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.48 | 12.25 | 11.40 |
| arrays | 4.44 | 3.73 | 4.11 |
| strings | 37.81 | 37.86 | 37.68 |
| geometry | 9.66 | 8.69 | 8.51 |
| scene | 18.20 | 20.22 | 18.09 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.25 | 15.79 | -22.4% | `1329681d9` | **reference moved** |
| arrays | GCC | 3.73 | 4.73 | -21.3% | `1329681d9` | **reference moved** |
| strings | GCC | 37.86 | 48.80 | -22.4% | `1329681d9` | **reference moved** |
| geometry | GCC | 8.69 | 11.15 | -22.0% | `1329681d9` | **reference moved** |
| scene | GCC | 20.22 | 24.68 | -18.1% | `1329681d9` | **reference moved** |
| dispatch | Clang | 11.40 | 14.53 | -21.5% | `1329681d9` | **reference moved** |
| arrays | Clang | 4.11 | 5.31 | -22.6% | `1329681d9` | **reference moved** |
| strings | Clang | 37.68 | 48.11 | -21.7% | `1329681d9` | **reference moved** |
| geometry | Clang | 8.51 | 10.98 | -22.5% | `1329681d9` | **reference moved** |
| scene | Clang | 18.09 | 23.15 | -21.9% | `1329681d9` | **reference moved** |

## Toolchains

- cppgm: urc 0.18.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52757045225)
