# Godot headless benchmarks

Compiler: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 837.97 | 216.80 |
| gcc | 3342.94 | 845.96 |
| clang | 2675.27 | 685.73 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.150× | 0.981× | 1.155× | 0.981× |
| arrays | 0.995× | 0.962× | 0.995× | 0.962× |
| strings | 0.983× | 0.985× | 0.981× | 0.985× |
| geometry | 1.030× | 0.981× | 1.030× | 0.982× |
| scene | 1.030× | 0.930× | 1.029× | 0.928× |

A/A variation above 2%: dispatch gcc cpu before: 1.029×; dispatch gcc measured_wall before: 1.032×; dispatch clang cpu before: 1.052×; dispatch clang measured_wall before: 1.053×; arrays clang cpu after: 1.024×; arrays clang measured_wall after: 1.025×; scene gcc cpu after: 1.025×; scene gcc measured_wall after: 1.026×; scene clang cpu after: 1.042×; scene clang measured_wall after: 1.043×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.34 | 8.40 | 7.27 |
| arrays | 2.23 | 2.22 | 2.10 |
| strings | 33.50 | 32.97 | 33.06 |
| geometry | 5.21 | 5.40 | 5.14 |
| scene | 13.29 | 13.67 | 12.49 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.40 | - | - | - | no earlier run |
| arrays | GCC | 2.22 | - | - | - | no earlier run |
| strings | GCC | 32.97 | - | - | - | no earlier run |
| geometry | GCC | 5.40 | - | - | - | no earlier run |
| scene | GCC | 13.67 | - | - | - | no earlier run |
| dispatch | Clang | 7.27 | - | - | - | no earlier run |
| arrays | Clang | 2.10 | - | - | - | no earlier run |
| strings | Clang | 33.06 | - | - | - | no earlier run |
| geometry | Clang | 5.14 | - | - | - | no earlier run |
| scene | Clang | 12.49 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52744780904)
