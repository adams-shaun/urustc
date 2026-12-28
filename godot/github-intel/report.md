# Godot headless benchmarks

Compiler: `0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 887.19 | 227.79 |
| gcc | 3782.21 | 953.95 |
| clang | 2996.84 | 763.19 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.072× | 1.006× | 1.074× | 1.007× |
| arrays | 0.957× | 0.996× | 0.956× | 0.996× |
| strings | 0.969× | 1.007× | 0.968× | 1.008× |
| geometry | 1.057× | 0.967× | 1.059× | 0.967× |
| scene | 1.050× | 1.037× | 1.051× | 1.040× |

A/A variation above 2%: dispatch gcc cpu before: 0.840×; dispatch gcc measured_wall before: 0.837×; dispatch clang cpu before: 0.958×; dispatch clang cpu after: 0.977×; dispatch clang measured_wall before: 0.957×; dispatch clang measured_wall after: 0.976×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.56 | 9.23 | 8.64 |
| arrays | 2.59 | 2.48 | 2.57 |
| strings | 40.97 | 39.66 | 41.15 |
| geometry | 5.98 | 6.36 | 5.78 |
| scene | 14.10 | 14.73 | 14.57 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.23 | 9.20 | +0.4% | `0c4a0141f` | steady |
| arrays | GCC | 2.48 | 2.48 | +0.1% | `0c4a0141f` | steady |
| strings | GCC | 39.66 | 39.68 | -0.0% | `0c4a0141f` | steady |
| geometry | GCC | 6.36 | 6.36 | -0.1% | `0c4a0141f` | steady |
| scene | GCC | 14.73 | 14.86 | -0.9% | `0c4a0141f` | steady |
| dispatch | Clang | 8.64 | 8.53 | +1.2% | `0c4a0141f` | steady |
| arrays | Clang | 2.57 | 2.59 | -0.9% | `0c4a0141f` | steady |
| strings | Clang | 41.15 | 41.00 | +0.4% | `0c4a0141f` | steady |
| geometry | Clang | 5.78 | 5.80 | -0.3% | `0c4a0141f` | steady |
| scene | Clang | 14.57 | 14.72 | -1.0% | `0c4a0141f` | steady |

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52355717171)
