# Godot headless benchmarks

Compiler: `d0c3ed3a7c69c066fd3838a316a724471b4af2d5` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1047.98 | 270.64 |
| gcc | 4207.05 | 1065.12 |
| clang | 3763.29 | 963.33 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.050× | 0.989× | 1.053× | 0.991× |
| arrays | 0.878× | 0.950× | 0.876× | 0.950× |
| strings | 1.003× | 0.988× | 1.004× | 0.989× |
| geometry | 0.993× | 0.983× | 0.993× | 0.984× |
| scene | 1.072× | 1.003× | 1.076× | 1.005× |

A/A variation above 2%: dispatch gcc cpu before: 0.944×; dispatch gcc measured_wall before: 0.945×; arrays clang cpu after: 0.954×; arrays clang measured_wall after: 0.953×; strings clang cpu after: 0.976×; strings clang measured_wall after: 0.975×; geometry gcc cpu before: 0.966×; geometry gcc measured_wall before: 0.965×; geometry clang cpu after: 0.959×; geometry clang measured_wall after: 0.958×; scene gcc cpu after: 0.976×; scene gcc measured_wall after: 0.976×; scene clang cpu before: 1.023×; scene clang measured_wall before: 1.024×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.47 | 12.22 | 11.31 |
| arrays | 4.36 | 3.66 | 4.11 |
| strings | 37.90 | 38.01 | 37.44 |
| geometry | 8.72 | 8.69 | 8.54 |
| scene | 17.95 | 19.33 | 18.14 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.22 | 12.24 | -0.2% | `85cf16510` | steady |
| arrays | GCC | 3.66 | 3.75 | -2.4% | `85cf16510` | steady |
| strings | GCC | 38.01 | 37.72 | +0.8% | `85cf16510` | steady |
| geometry | GCC | 8.69 | 8.66 | +0.4% | `85cf16510` | steady |
| scene | GCC | 19.33 | 18.97 | +1.9% | `85cf16510` | steady |
| dispatch | Clang | 11.31 | 11.46 | -1.3% | `85cf16510` | steady |
| arrays | Clang | 4.11 | 4.11 | -0.0% | `85cf16510` | steady |
| strings | Clang | 37.44 | 37.46 | -0.1% | `85cf16510` | steady |
| geometry | Clang | 8.54 | 8.51 | +0.3% | `85cf16510` | steady |
| scene | Clang | 18.14 | 18.29 | -0.9% | `85cf16510` | steady |

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52429661755)
