# Godot headless benchmarks

Compiler: `85cf165105eee76f4e46893aa9568dad063cc159` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1058.75 | 273.99 |
| gcc | 4199.75 | 1063.23 |
| clang | 3791.39 | 973.59 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.059× | 1.002× | 1.062× | 1.004× |
| arrays | 0.888× | 0.964× | 0.886× | 0.964× |
| strings | 0.983× | 0.987× | 0.982× | 0.988× |
| geometry | 0.987× | 0.979× | 0.987× | 0.979× |
| scene | 1.061× | 1.005× | 1.065× | 1.007× |

A/A variation above 2%: none. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.50 | 12.24 | 11.46 |
| arrays | 4.20 | 3.75 | 4.11 |
| strings | 38.24 | 37.72 | 37.46 |
| geometry | 8.72 | 8.66 | 8.51 |
| scene | 17.95 | 18.97 | 18.29 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.24 | 12.26 | -0.2% | `42e8d622e` | steady |
| arrays | GCC | 3.75 | 3.64 | +3.1% | `42e8d622e` | steady |
| strings | GCC | 37.72 | 37.85 | -0.3% | `42e8d622e` | steady |
| geometry | GCC | 8.66 | 8.67 | -0.1% | `42e8d622e` | steady |
| scene | GCC | 18.97 | 19.00 | -0.2% | `42e8d622e` | steady |
| dispatch | Clang | 11.46 | 11.25 | +1.9% | `42e8d622e` | steady |
| arrays | Clang | 4.11 | 4.13 | -0.3% | `42e8d622e` | steady |
| strings | Clang | 37.46 | 37.51 | -0.1% | `42e8d622e` | steady |
| geometry | Clang | 8.51 | 8.51 | +0.0% | `42e8d622e` | steady |
| scene | Clang | 18.29 | 18.05 | +1.3% | `42e8d622e` | steady |

## Toolchains

- cppgm: urc 0.18.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52360571449)
