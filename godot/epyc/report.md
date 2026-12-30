# Godot headless benchmarks

Compiler: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1434.48 | 368.25 |
| gcc | 5557.19 | 1406.52 |
| clang | 5575.35 | 1418.64 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.222× | 1.031× | 1.231× | 1.034× |
| arrays | 0.785× | 0.915× | 0.779× | 0.913× |
| strings | 1.008× | 0.976× | 1.008× | 0.975× |
| geometry | 1.276× | 1.102× | 1.288× | 1.108× |
| scene | 1.113× | 0.974× | 1.117× | 0.974× |

A/A variation above 2%: dispatch gcc cpu before: 0.967×; dispatch gcc measured_wall before: 0.966×; dispatch clang cpu before: 1.025×; dispatch clang measured_wall before: 1.027×; strings gcc cpu before: 1.039×; strings gcc measured_wall before: 1.040×; strings clang cpu before: 1.039×; strings clang measured_wall before: 1.040×; geometry gcc cpu after: 1.070×; geometry gcc measured_wall after: 1.072×; geometry clang cpu before: 1.086×; geometry clang cpu after: 1.080×; geometry clang measured_wall before: 1.089×; geometry clang measured_wall after: 1.083×; scene gcc cpu before: 0.898×; scene gcc measured_wall before: 0.894×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.19 | 17.53 | 14.53 |
| arrays | 5.32 | 4.15 | 4.83 |
| strings | 54.77 | 55.23 | 53.46 |
| geometry | 13.24 | 17.08 | 14.66 |
| scene | 24.15 | 26.28 | 23.86 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.53 | 17.41 | +0.7% | `67b440b29` | steady |
| arrays | GCC | 4.15 | 4.14 | +0.1% | `67b440b29` | steady |
| strings | GCC | 55.23 | 54.37 | +1.6% | `67b440b29` | steady |
| geometry | GCC | 17.08 | 13.88 | +23.1% | `67b440b29` | **reference moved** |
| scene | GCC | 26.28 | 26.18 | +0.4% | `67b440b29` | steady |
| dispatch | Clang | 14.53 | 14.37 | +1.1% | `67b440b29` | steady |
| arrays | Clang | 4.83 | 4.83 | +0.1% | `67b440b29` | steady |
| strings | Clang | 53.46 | 53.98 | -1.0% | `67b440b29` | steady |
| geometry | Clang | 14.66 | 11.09 | +32.2% | `67b440b29` | **reference moved** |
| scene | Clang | 23.86 | 23.44 | +1.8% | `67b440b29` | steady |

## Toolchains

- cppgm: urc 0.18.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52746381823)
