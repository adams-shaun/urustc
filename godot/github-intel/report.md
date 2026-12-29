# Godot headless benchmarks

Compiler: `a39549a7aade6387ab8cecca346ec5859ebbf656` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1320.80 | 339.75 |
| gcc | 5470.31 | 1381.72 |
| clang | 4296.24 | 1105.13 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.088× | 1.014× | 1.091× | 1.016× |
| arrays | 0.974× | 1.000× | 0.974× | 1.000× |
| strings | 0.997× | 1.005× | 0.996× | 1.005× |
| geometry | 1.079× | 0.944× | 1.082× | 0.942× |
| scene | 1.006× | 0.994× | 1.006× | 0.995× |

A/A variation above 2%: dispatch gcc cpu before: 0.913×; dispatch gcc measured_wall before: 0.909×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.45 | 12.53 | 11.57 |
| arrays | 3.37 | 3.29 | 3.37 |
| strings | 53.99 | 53.76 | 54.23 |
| geometry | 8.27 | 8.94 | 7.79 |
| scene | 20.00 | 19.87 | 19.72 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.53 | - | - | - | no earlier run |
| arrays | GCC | 3.29 | - | - | - | no earlier run |
| strings | GCC | 53.76 | - | - | - | no earlier run |
| geometry | GCC | 8.94 | - | - | - | no earlier run |
| scene | GCC | 19.87 | - | - | - | no earlier run |
| dispatch | Clang | 11.57 | - | - | - | no earlier run |
| arrays | Clang | 3.37 | - | - | - | no earlier run |
| strings | Clang | 54.23 | - | - | - | no earlier run |
| geometry | Clang | 7.79 | - | - | - | no earlier run |
| scene | Clang | 19.72 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.18.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52452491253)
