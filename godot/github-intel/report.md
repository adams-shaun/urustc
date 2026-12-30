# Godot headless benchmarks

Compiler: `766be12ee87d207f9e4ec55feb3e06a1678d2e06` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 922.19 | 236.86 |
| gcc | 3777.06 | 953.29 |
| clang | 3034.36 | 774.20 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.087× | 1.008× | 1.088× | 1.009× |
| arrays | 0.961× | 1.004× | 0.959× | 1.005× |
| strings | 0.971× | 1.004× | 0.969× | 1.005× |
| geometry | 1.063× | 0.962× | 1.064× | 0.961× |
| scene | 1.024× | 1.003× | 1.024× | 1.003× |

A/A variation above 2%: dispatch gcc cpu after: 1.103×; dispatch gcc measured_wall after: 1.106×; dispatch clang cpu before: 0.975×; dispatch clang cpu after: 1.023×; dispatch clang measured_wall before: 0.975×; dispatch clang measured_wall after: 1.024×; scene gcc cpu after: 0.959×; scene gcc measured_wall after: 0.958×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.52 | 9.21 | 8.62 |
| arrays | 2.59 | 2.48 | 2.60 |
| strings | 40.77 | 39.64 | 40.91 |
| geometry | 6.02 | 6.36 | 5.79 |
| scene | 14.36 | 15.08 | 14.41 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.21 | 9.23 | -0.2% | `0eaa909ab` | steady |
| arrays | GCC | 2.48 | 2.48 | -0.1% | `0eaa909ab` | steady |
| strings | GCC | 39.64 | 39.66 | -0.0% | `0eaa909ab` | steady |
| geometry | GCC | 6.36 | 6.36 | -0.0% | `0eaa909ab` | steady |
| scene | GCC | 15.08 | 14.73 | +2.4% | `0eaa909ab` | steady |
| dispatch | Clang | 8.62 | 8.64 | -0.2% | `0eaa909ab` | steady |
| arrays | Clang | 2.60 | 2.57 | +1.3% | `0eaa909ab` | steady |
| strings | Clang | 40.91 | 41.15 | -0.6% | `0eaa909ab` | steady |
| geometry | Clang | 5.79 | 5.78 | +0.1% | `0eaa909ab` | steady |
| scene | Clang | 14.41 | 14.57 | -1.1% | `0eaa909ab` | steady |

## Toolchains

- cppgm: urc 0.18.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52760970501)
