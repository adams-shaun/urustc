# Godot headless benchmarks

Compiler: `68bc9028afd923c4b448d6972bd7e06242006911` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1438.82 | 370.35 |
| gcc | 5603.19 | 1420.51 |
| clang | 5539.15 | 1412.28 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.191× | 1.277× | 1.200× | 1.292× |
| arrays | 0.828× | 0.921× | 0.822× | 0.919× |
| strings | 0.968× | 0.973× | 0.967× | 0.974× |
| geometry | 1.084× | 0.890× | 1.089× | 0.887× |
| scene | 1.129× | 1.032× | 1.134× | 1.035× |

A/A variation above 2%: dispatch clang measured_wall before: 1.020×; geometry clang cpu before: 0.968×; geometry clang cpu after: 1.045×; geometry clang measured_wall before: 0.966×; geometry clang measured_wall after: 1.047×; scene gcc cpu before: 0.979×; scene gcc measured_wall before: 0.979×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.32 | 17.31 | 18.68 |
| arrays | 5.20 | 4.15 | 4.84 |
| strings | 55.25 | 54.07 | 53.77 |
| geometry | 12.73 | 13.85 | 11.31 |
| scene | 22.87 | 26.19 | 23.65 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.31 | 16.69 | +3.7% | `bba775538` | steady |
| arrays | GCC | 4.15 | 4.15 | +0.1% | `bba775538` | steady |
| strings | GCC | 54.07 | 54.11 | -0.1% | `bba775538` | steady |
| geometry | GCC | 13.85 | 14.15 | -2.1% | `bba775538` | steady |
| scene | GCC | 26.19 | 25.78 | +1.6% | `bba775538` | steady |
| dispatch | Clang | 18.68 | 19.78 | -5.5% | `bba775538` | **reference moved** |
| arrays | Clang | 4.84 | 4.83 | +0.2% | `bba775538` | steady |
| strings | Clang | 53.77 | 54.02 | -0.5% | `bba775538` | steady |
| geometry | Clang | 11.31 | 12.95 | -12.7% | `bba775538` | **reference moved** |
| scene | Clang | 23.65 | 24.00 | -1.4% | `bba775538` | steady |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52160933178)
