# Godot headless benchmarks

Compiler: `42e8d622e1e56249f513ef5869c2fdfe64e2f1a9` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1050.32 | 271.15 |
| gcc | 4258.44 | 1077.64 |
| clang | 3747.23 | 959.23 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.064× | 0.973× | 1.067× | 0.973× |
| arrays | 0.858× | 0.949× | 0.855× | 0.949× |
| strings | 1.001× | 0.991× | 1.002× | 0.993× |
| geometry | 0.957× | 0.958× | 0.957× | 0.959× |
| scene | 1.032× | 0.992× | 1.034× | 0.993× |

A/A variation above 2%: arrays gcc cpu before: 1.022×; arrays gcc cpu after: 0.973×; arrays gcc measured_wall before: 1.022×; arrays gcc measured_wall after: 0.972×; strings gcc cpu after: 1.042×; strings gcc measured_wall after: 1.043×; strings clang cpu after: 1.070×; strings clang measured_wall before: 0.980×; strings clang measured_wall after: 1.072×; scene gcc cpu before: 0.940×; scene gcc cpu after: 0.928×; scene gcc measured_wall before: 0.939×; scene gcc measured_wall after: 0.926×; scene clang cpu before: 0.963×; scene clang cpu after: 1.036×; scene clang measured_wall before: 0.962×; scene clang measured_wall after: 1.038×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.55 | 12.26 | 11.25 |
| arrays | 4.33 | 3.64 | 4.13 |
| strings | 37.70 | 37.85 | 37.51 |
| geometry | 8.90 | 8.67 | 8.51 |
| scene | 18.40 | 19.00 | 18.05 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.26 | - | - | - | no earlier run |
| arrays | GCC | 3.64 | - | - | - | no earlier run |
| strings | GCC | 37.85 | - | - | - | no earlier run |
| geometry | GCC | 8.67 | - | - | - | no earlier run |
| scene | GCC | 19.00 | - | - | - | no earlier run |
| dispatch | Clang | 11.25 | - | - | - | no earlier run |
| arrays | Clang | 4.13 | - | - | - | no earlier run |
| strings | Clang | 37.51 | - | - | - | no earlier run |
| geometry | Clang | 8.51 | - | - | - | no earlier run |
| scene | Clang | 18.05 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52090319098)
