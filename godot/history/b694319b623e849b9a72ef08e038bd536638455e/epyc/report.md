# Godot headless benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 769.94 | 199.24 |
| gcc | 3062.33 | 775.95 |
| clang | 2439.78 | 625.12 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.131× | 0.988× | 1.148× | 0.990× |
| arrays | 1.015× | 0.961× | 1.012× | 0.958× |
| strings | 0.982× | 0.992× | 0.973× | 0.994× |
| geometry | 1.029× | 1.007× | 1.028× | 1.013× |
| scene | 1.020× | 0.952× | 1.017× | 0.949× |

A/A variation above 2%: arrays clang cpu after: 0.952×; scene gcc cpu before: 0.962×; scene gcc measured_wall before: 0.973×; scene clang cpu before: 1.035×; scene clang measured_wall before: 1.037×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 6.80 | 7.83 | 6.75 |
| arrays | 2.02 | 2.05 | 1.93 |
| strings | 31.34 | 30.55 | 31.03 |
| geometry | 4.88 | 5.02 | 4.94 |
| scene | 12.36 | 12.61 | 11.86 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 7.83 | - | - | - | no earlier run |
| arrays | GCC | 2.05 | - | - | - | no earlier run |
| strings | GCC | 30.55 | - | - | - | no earlier run |
| geometry | GCC | 5.02 | - | - | - | no earlier run |
| scene | GCC | 12.61 | - | - | - | no earlier run |
| dispatch | Clang | 6.75 | - | - | - | no earlier run |
| arrays | Clang | 1.93 | - | - | - | no earlier run |
| strings | Clang | 31.03 | - | - | - | no earlier run |
| geometry | Clang | 4.94 | - | - | - | no earlier run |
| scene | Clang | 11.86 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52806522475)
