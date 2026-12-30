# Godot headless benchmarks

Compiler: `67b440b2930d9ee9b43ea74ee46c555391854029` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1413.21 | 363.58 |
| gcc | 5494.52 | 1390.32 |
| clang | 5466.62 | 1388.32 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.213× | 1.006× | 1.222× | 1.008× |
| arrays | 0.788× | 0.905× | 0.782× | 0.903× |
| strings | 0.998× | 0.986× | 0.998× | 0.986× |
| geometry | 0.975× | 0.789× | 0.974× | 0.783× |
| scene | 0.987× | 0.895× | 0.986× | 0.892× |

A/A variation above 2%: dispatch gcc cpu after: 1.184×; dispatch gcc measured_wall after: 1.190×; dispatch clang cpu before: 0.874×; dispatch clang measured_wall before: 0.876×; geometry gcc cpu after: 1.140×; geometry gcc measured_wall after: 1.145×; geometry clang cpu before: 0.961×; geometry clang measured_wall before: 0.959×; scene gcc cpu before: 1.033×; scene gcc measured_wall before: 1.034×; scene clang cpu after: 1.027×; scene clang measured_wall after: 1.028×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.22 | 17.41 | 14.37 |
| arrays | 5.31 | 4.14 | 4.83 |
| strings | 54.49 | 54.37 | 53.98 |
| geometry | 14.20 | 13.88 | 11.09 |
| scene | 26.09 | 26.18 | 23.44 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.41 | 17.69 | -1.5% | `7acb7850c` | steady |
| arrays | GCC | 4.14 | 4.15 | -0.1% | `7acb7850c` | steady |
| strings | GCC | 54.37 | 54.91 | -1.0% | `7acb7850c` | steady |
| geometry | GCC | 13.88 | 14.22 | -2.4% | `7acb7850c` | steady |
| scene | GCC | 26.18 | 26.15 | +0.1% | `7acb7850c` | steady |
| dispatch | Clang | 14.37 | 14.32 | +0.4% | `7acb7850c` | steady |
| arrays | Clang | 4.83 | 4.83 | -0.1% | `7acb7850c` | steady |
| strings | Clang | 53.98 | 54.14 | -0.3% | `7acb7850c` | steady |
| geometry | Clang | 11.09 | 11.03 | +0.5% | `7acb7850c` | steady |
| scene | Clang | 23.44 | 23.57 | -0.6% | `7acb7850c` | steady |

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52654266994)
