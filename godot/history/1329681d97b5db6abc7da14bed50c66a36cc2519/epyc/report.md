# Godot headless benchmarks

Compiler: `1329681d97b5db6abc7da14bed50c66a36cc2519` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1331.44 | 343.82 |
| gcc | 5192.96 | 1316.99 |
| clang | 4702.73 | 1201.28 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.056× | 0.961× | 1.058× | 0.960× |
| arrays | 0.831× | 0.938× | 0.825× | 0.937× |
| strings | 1.009× | 1.000× | 1.008× | 0.999× |
| geometry | 0.991× | 0.978× | 0.989× | 0.977× |
| scene | 1.043× | 0.995× | 1.044× | 0.996× |

A/A variation above 2%: dispatch gcc cpu before: 0.944×; dispatch gcc cpu after: 0.943×; dispatch gcc measured_wall before: 0.942×; dispatch gcc measured_wall after: 0.941×; dispatch clang cpu before: 0.942×; dispatch clang measured_wall before: 0.940×; arrays gcc cpu after: 0.968×; arrays gcc measured_wall after: 0.967×; strings gcc cpu after: 1.061×; strings gcc measured_wall after: 1.063×; geometry gcc cpu before: 0.976×; geometry gcc measured_wall before: 0.975×; scene clang cpu after: 1.050×; scene clang measured_wall after: 1.052×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.86 | 15.79 | 14.53 |
| arrays | 5.67 | 4.73 | 5.31 |
| strings | 48.20 | 48.80 | 48.11 |
| geometry | 11.26 | 11.15 | 10.98 |
| scene | 23.41 | 24.68 | 23.15 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 15.79 | 12.22 | +29.3% | `d0c3ed3a7` | **reference moved** |
| arrays | GCC | 4.73 | 3.66 | +29.3% | `d0c3ed3a7` | **reference moved** |
| strings | GCC | 48.80 | 38.01 | +28.4% | `d0c3ed3a7` | **reference moved** |
| geometry | GCC | 11.15 | 8.69 | +28.3% | `d0c3ed3a7` | **reference moved** |
| scene | GCC | 24.68 | 19.33 | +27.7% | `d0c3ed3a7` | **reference moved** |
| dispatch | Clang | 14.53 | 11.31 | +28.5% | `d0c3ed3a7` | **reference moved** |
| arrays | Clang | 5.31 | 4.11 | +29.0% | `d0c3ed3a7` | **reference moved** |
| strings | Clang | 48.11 | 37.44 | +28.5% | `d0c3ed3a7` | **reference moved** |
| geometry | Clang | 10.98 | 8.54 | +28.6% | `d0c3ed3a7` | **reference moved** |
| scene | Clang | 23.15 | 18.14 | +27.6% | `d0c3ed3a7` | **reference moved** |

## Toolchains

- cppgm: urc 0.18.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52540867917)
