# Godot headless benchmarks

Compiler: `bba7755388487c5b67c5098b65f56a3eace2b669` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1417.59 | 364.16 |
| gcc | 5449.22 | 1378.90 |
| clang | 5400.26 | 1372.13 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.126× | 1.350× | 1.132× | 1.368× |
| arrays | 0.812× | 0.946× | 0.807× | 0.946× |
| strings | 0.992× | 0.996× | 0.991× | 0.998× |
| geometry | 1.089× | 0.992× | 1.093× | 0.994× |
| scene | 1.076× | 0.989× | 1.080× | 0.991× |

A/A variation above 2%: dispatch gcc cpu before: 0.975×; dispatch gcc measured_wall before: 0.974×; geometry clang measured_wall after: 0.980×; scene clang cpu before: 0.934×; scene clang cpu after: 1.027×; scene clang measured_wall before: 0.932×; scene clang measured_wall after: 1.029×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.44 | 16.69 | 19.78 |
| arrays | 5.20 | 4.15 | 4.83 |
| strings | 54.90 | 54.11 | 54.02 |
| geometry | 12.99 | 14.15 | 12.95 |
| scene | 23.91 | 25.78 | 24.00 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 16.69 | 17.41 | -4.1% | `0afb8a876` | steady |
| arrays | GCC | 4.15 | 4.14 | +0.1% | `0afb8a876` | steady |
| strings | GCC | 54.11 | 54.34 | -0.4% | `0afb8a876` | steady |
| geometry | GCC | 14.15 | 13.86 | +2.1% | `0afb8a876` | steady |
| scene | GCC | 25.78 | 27.74 | -7.1% | `0afb8a876` | **reference moved** |
| dispatch | Clang | 19.78 | 14.44 | +36.9% | `0afb8a876` | **reference moved** |
| arrays | Clang | 4.83 | 4.83 | -0.0% | `0afb8a876` | steady |
| strings | Clang | 54.02 | 53.94 | +0.1% | `0afb8a876` | steady |
| geometry | Clang | 12.95 | 16.99 | -23.8% | `0afb8a876` | **reference moved** |
| scene | Clang | 24.00 | 25.86 | -7.2% | `0afb8a876` | **reference moved** |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52006526969)
