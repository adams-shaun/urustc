# Godot headless benchmarks

Compiler: `2b1a413ea592a60797be842811b3263e8b78e471` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 895.40 | 229.71 |
| gcc | 3708.67 | 935.35 |
| clang | 2999.73 | 766.34 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.083× | 1.030× | 1.085× | 1.031× |
| arrays | 0.959× | 0.995× | 0.958× | 0.996× |
| strings | 0.972× | 0.982× | 0.971× | 0.982× |
| geometry | 1.065× | 0.967× | 1.066× | 0.967× |
| scene | 1.065× | 1.019× | 1.067× | 1.020× |

A/A variation above 2%: scene clang cpu before: 0.963×; scene clang cpu after: 1.022×; scene clang measured_wall before: 0.962×; scene clang measured_wall after: 1.023×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.47 | 9.22 | 8.52 |
| arrays | 2.59 | 2.48 | 2.57 |
| strings | 41.00 | 39.68 | 41.04 |
| geometry | 6.00 | 6.39 | 5.83 |
| scene | 14.22 | 14.78 | 14.52 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.22 | 9.28 | -0.6% | `2e7dce15e` | steady |
| arrays | GCC | 2.48 | 2.48 | -0.1% | `2e7dce15e` | steady |
| strings | GCC | 39.68 | 39.86 | -0.5% | `2e7dce15e` | steady |
| geometry | GCC | 6.39 | 6.37 | +0.2% | `2e7dce15e` | steady |
| scene | GCC | 14.78 | 14.75 | +0.3% | `2e7dce15e` | steady |
| dispatch | Clang | 8.52 | 8.52 | -0.1% | `2e7dce15e` | steady |
| arrays | Clang | 2.57 | 2.57 | -0.1% | `2e7dce15e` | steady |
| strings | Clang | 41.04 | 41.20 | -0.4% | `2e7dce15e` | steady |
| geometry | Clang | 5.83 | 5.82 | +0.2% | `2e7dce15e` | steady |
| scene | Clang | 14.52 | 14.51 | +0.0% | `2e7dce15e` | steady |

## Toolchains

- cppgm: urc 0.17.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52015012447)
