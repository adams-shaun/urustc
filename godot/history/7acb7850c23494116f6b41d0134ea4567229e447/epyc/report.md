# Godot headless benchmarks

Compiler: `7acb7850c23494116f6b41d0134ea4567229e447` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1433.76 | 369.22 |
| gcc | 5721.97 | 1449.43 |
| clang | 5619.35 | 1429.42 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.220× | 0.998× | 1.230× | 1.000× |
| arrays | 0.796× | 0.932× | 0.791× | 0.931× |
| strings | 0.998× | 0.979× | 0.999× | 0.979× |
| geometry | 1.086× | 0.862× | 1.090× | 0.858× |
| scene | 1.074× | 0.956× | 1.076× | 0.956× |

A/A variation above 2%: dispatch gcc cpu before: 0.761×; dispatch gcc cpu after: 0.967×; dispatch gcc measured_wall before: 0.755×; dispatch gcc measured_wall after: 0.966×; geometry gcc cpu after: 1.045×; geometry gcc measured_wall after: 1.046×; geometry clang cpu after: 1.244×; geometry clang measured_wall after: 1.256×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.34 | 17.69 | 14.32 |
| arrays | 5.22 | 4.15 | 4.83 |
| strings | 55.56 | 54.91 | 54.14 |
| geometry | 13.00 | 14.22 | 11.03 |
| scene | 24.52 | 26.15 | 23.57 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.69 | 17.31 | +2.2% | `68bc9028a` | steady |
| arrays | GCC | 4.15 | 4.15 | -0.1% | `68bc9028a` | steady |
| strings | GCC | 54.91 | 54.07 | +1.6% | `68bc9028a` | steady |
| geometry | GCC | 14.22 | 13.85 | +2.7% | `68bc9028a` | steady |
| scene | GCC | 26.15 | 26.19 | -0.2% | `68bc9028a` | steady |
| dispatch | Clang | 14.32 | 18.68 | -23.4% | `68bc9028a` | **reference moved** |
| arrays | Clang | 4.83 | 4.84 | -0.1% | `68bc9028a` | steady |
| strings | Clang | 54.14 | 53.77 | +0.7% | `68bc9028a` | steady |
| geometry | Clang | 11.03 | 11.31 | -2.4% | `68bc9028a` | steady |
| scene | Clang | 23.57 | 23.65 | -0.3% | `68bc9028a` | steady |

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52422796166)
