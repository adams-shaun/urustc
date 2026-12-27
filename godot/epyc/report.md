# Godot headless benchmarks

Compiler: `dd2aa5ce8f70f5ab30d7f8468790314a39af1058` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 787.48 | 203.60 |
| gcc | 3307.04 | 837.32 |
| clang | 2674.49 | 689.82 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.136× | 0.954× | 1.139× | 0.955× |
| arrays | 1.012× | 0.980× | 1.013× | 0.981× |
| strings | 1.002× | 1.008× | 1.002× | 1.010× |
| geometry | 1.046× | 0.986× | 1.047× | 0.988× |
| scene | 1.081× | 0.993× | 1.083× | 0.994× |

A/A variation above 2%: dispatch gcc cpu before: 1.041×; dispatch gcc cpu after: 1.034×; dispatch gcc measured_wall before: 1.041×; dispatch gcc measured_wall after: 1.035×; arrays gcc cpu after: 1.025×; arrays gcc measured_wall after: 1.022×; arrays clang cpu before: 1.029×; arrays clang measured_wall before: 1.029×; scene gcc cpu after: 0.964×; scene gcc measured_wall after: 0.963×; scene clang cpu before: 0.958×; scene clang measured_wall before: 0.958×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.27 | 8.22 | 7.31 |
| arrays | 2.06 | 2.14 | 2.00 |
| strings | 31.03 | 31.02 | 31.13 |
| geometry | 4.94 | 5.04 | 4.86 |
| scene | 12.00 | 13.18 | 12.23 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.22 | 8.53 | -3.6% | `e37f23a84` | steady |
| arrays | GCC | 2.14 | 2.23 | -3.8% | `e37f23a84` | steady |
| strings | GCC | 31.02 | 32.91 | -5.7% | `e37f23a84` | **reference moved** |
| geometry | GCC | 5.04 | 5.54 | -8.9% | `e37f23a84` | **reference moved** |
| scene | GCC | 13.18 | 13.94 | -5.5% | `e37f23a84` | **reference moved** |
| dispatch | Clang | 7.31 | 7.33 | -0.3% | `e37f23a84` | steady |
| arrays | Clang | 2.00 | 2.09 | -4.3% | `e37f23a84` | steady |
| strings | Clang | 31.13 | 33.52 | -7.1% | `e37f23a84` | **reference moved** |
| geometry | Clang | 4.86 | 5.28 | -8.0% | `e37f23a84` | **reference moved** |
| scene | Clang | 12.23 | 13.96 | -12.4% | `e37f23a84` | **reference moved** |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52069929121)
