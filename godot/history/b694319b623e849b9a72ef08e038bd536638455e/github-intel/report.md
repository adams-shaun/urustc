# Godot headless benchmarks

Compiler: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 906.71 | 232.75 |
| gcc | 3727.57 | 940.46 |
| clang | 3027.79 | 774.38 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.069× | 0.998× | 1.077× | 0.999× |
| arrays | 0.969× | 0.998× | 0.957× | 0.998× |
| strings | 0.983× | 1.000× | 0.974× | 1.003× |
| geometry | 1.051× | 0.967× | 1.056× | 0.962× |
| scene | 1.025× | 1.015× | 1.022× | 1.019× |

A/A variation above 2%: none. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.59 | 9.25 | 8.57 |
| arrays | 2.59 | 2.48 | 2.59 |
| strings | 40.74 | 39.76 | 40.98 |
| geometry | 6.01 | 6.34 | 5.78 |
| scene | 14.35 | 14.66 | 14.50 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.25 | 9.21 | +0.4% | `766be12ee` | steady |
| arrays | GCC | 2.48 | 2.48 | -0.1% | `766be12ee` | steady |
| strings | GCC | 39.76 | 39.64 | +0.3% | `766be12ee` | steady |
| geometry | GCC | 6.34 | 6.36 | -0.2% | `766be12ee` | steady |
| scene | GCC | 14.66 | 15.08 | -2.8% | `766be12ee` | steady |
| dispatch | Clang | 8.57 | 8.62 | -0.6% | `766be12ee` | steady |
| arrays | Clang | 2.59 | 2.60 | -0.5% | `766be12ee` | steady |
| strings | Clang | 40.98 | 40.91 | +0.2% | `766be12ee` | steady |
| geometry | Clang | 5.78 | 5.79 | -0.1% | `766be12ee` | steady |
| scene | Clang | 14.50 | 14.41 | +0.6% | `766be12ee` | steady |

## Toolchains

- cppgm: urc 0.18.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52801906385)
