# Godot headless benchmarks

Compiler: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1416.91 | 363.79 |
| gcc | 5561.08 | 1407.01 |
| clang | 5477.92 | 1391.72 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.198× | 1.334× | 1.205× | 1.350× |
| arrays | 0.818× | 0.965× | 0.813× | 0.966× |
| strings | 1.035× | 0.980× | 1.036× | 0.981× |
| geometry | 1.047× | 0.835× | 1.048× | 0.830× |
| scene | 1.067× | 1.054× | 1.069× | 1.057× |

A/A variation above 2%: dispatch gcc cpu after: 1.034×; dispatch gcc measured_wall after: 1.035×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.21 | 17.39 | 19.21 |
| arrays | 5.27 | 4.15 | 4.84 |
| strings | 54.91 | 54.30 | 53.56 |
| geometry | 13.28 | 13.86 | 11.09 |
| scene | 24.32 | 25.87 | 25.63 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.39 | 17.41 | -0.1% | `67b440b29` | steady |
| arrays | GCC | 4.15 | 4.14 | +0.3% | `67b440b29` | steady |
| strings | GCC | 54.30 | 54.37 | -0.1% | `67b440b29` | steady |
| geometry | GCC | 13.86 | 13.88 | -0.1% | `67b440b29` | steady |
| scene | GCC | 25.87 | 26.18 | -1.2% | `67b440b29` | steady |
| dispatch | Clang | 19.21 | 14.37 | +33.7% | `67b440b29` | **reference moved** |
| arrays | Clang | 4.84 | 4.83 | +0.3% | `67b440b29` | steady |
| strings | Clang | 53.56 | 53.98 | -0.8% | `67b440b29` | steady |
| geometry | Clang | 11.09 | 11.09 | -0.0% | `67b440b29` | steady |
| scene | Clang | 25.63 | 23.44 | +9.3% | `67b440b29` | **reference moved** |

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52742335248)
