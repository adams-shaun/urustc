# Godot headless benchmarks

Compiler: `0c4a0141ff667d5894e148d70b431c5af28f1f48` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 889.50 | 228.44 |
| gcc | 3641.12 | 918.83 |
| clang | 2918.70 | 744.25 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.088× | 1.006× | 1.090× | 1.007× |
| arrays | 0.955× | 0.996× | 0.954× | 0.997× |
| strings | 0.966× | 0.994× | 0.965× | 0.996× |
| geometry | 1.060× | 0.968× | 1.061× | 0.967× |
| scene | 1.050× | 1.020× | 1.052× | 1.021× |

A/A variation above 2%: geometry gcc cpu before: 0.960×; geometry gcc measured_wall before: 0.959×; scene clang cpu before: 0.959×; scene clang measured_wall before: 0.958×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.47 | 9.20 | 8.53 |
| arrays | 2.59 | 2.48 | 2.59 |
| strings | 41.00 | 39.68 | 41.00 |
| geometry | 5.99 | 6.36 | 5.80 |
| scene | 14.21 | 14.86 | 14.72 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.20 | 9.22 | -0.3% | `2b1a413ea` | steady |
| arrays | GCC | 2.48 | 2.48 | +0.0% | `2b1a413ea` | steady |
| strings | GCC | 39.68 | 39.68 | -0.0% | `2b1a413ea` | steady |
| geometry | GCC | 6.36 | 6.39 | -0.4% | `2b1a413ea` | steady |
| scene | GCC | 14.86 | 14.78 | +0.5% | `2b1a413ea` | steady |
| dispatch | Clang | 8.53 | 8.52 | +0.2% | `2b1a413ea` | steady |
| arrays | Clang | 2.59 | 2.57 | +0.8% | `2b1a413ea` | steady |
| strings | Clang | 41.00 | 41.04 | -0.1% | `2b1a413ea` | steady |
| geometry | Clang | 5.80 | 5.83 | -0.5% | `2b1a413ea` | steady |
| scene | Clang | 14.72 | 14.52 | +1.4% | `2b1a413ea` | steady |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52022797653)
