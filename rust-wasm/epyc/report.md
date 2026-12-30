# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.49× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `85cf16510` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.457× | 1.493× | +2.5% |
| Compiling at `-O3` | 1.617× | 1.620× | +0.1% |
| Generated code at `-O3` | 0.894× | 1.031× | +15.3% |
| Standard library, CPU s | 0.0 | 0.0 | -1.5% |
| `-O0` compile arc-rc, CPU s | 0.2 | 0.2 | -14.4% |
| `-O0` compile nbody, CPU s | 0.2 | 0.2 | -12.4% |
| `-O3` compile arc-rc, CPU s | 0.3 | 0.3 | -11.9% |
| arc-rc arc_decrement, CPU ms | 0.4 | 0.3 | -33.3% |
| arc-rc arc_deref, CPU ms | 0.2 | 0.0 | -89.5% |
| arc-rc arc_deref_slice, CPU ms | 0.3 | 0.1 | -50.0% |
| arc-rc rc_alloc_slice, CPU ms | 35.2 | 31.6 | -10.2% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.3 | -20.3% |
| arc-rc rc_deref, CPU ms | 0.3 | 0.0 | -87.5% |
| arc-rc rc_deref_slice, CPU ms | 0.2 | 0.0 | -89.5% |
| compression brotli-decompress, CPU ms | 270.9 | 242.4 | -10.5% |
| `-O3` compile css, CPU s | 44.7 | 50.4 | +12.8% |
| css css-parse-fb, CPU ms | 238.2 | 195.3 | -18.0% |
| hashmap hashmap_find_1m, CPU ms | 55.5 | 38.1 | -31.4% |
| hashmap hashmap_find_misses_1m, CPU ms | 35.9 | 29.2 | -18.6% |
| hashmap hashmap_remove_1m, CPU ms | 81.6 | 61.1 | -25.2% |
| nes pinky-nes15, CPU ms | 425.9 | 360.9 | -15.3% |
| parsing nom-json, CPU ms | 299.7 | 209.7 | -30.0% |
| svg svg-render-1, CPU ms | 389.7 | 272.7 | -30.0% |

40 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.16 | 0.19 | 0.84 | 0.5 | 0.5 |
| bufreader | 4 | 0.36 | 0.40 | 0.91 | 0.6 | 0.6 |
| compression | 12 | 2.37 | 4.08 | 0.58 | 2.3 | 3.5 |
| css | 101 | 23.28 | 45.46 | 0.51 | 12.6 | 22.3 |
| fmt | 2 | 0.15 | 0.16 | 0.98 | 0.4 | 0.4 |
| hashmap | 11 | 0.73 | 1.12 | 0.65 | 0.9 | 1.0 |
| nbody | 2 | 0.16 | 0.17 | 0.95 | 0.4 | 0.4 |
| nes | 9 | 0.52 | 0.93 | 0.56 | 0.8 | 1.1 |
| parsing | 5 | 0.62 | 1.34 | 0.46 | 0.8 | 1.4 |
| raytracer | 9 | 0.78 | 0.77 | 1.00 | 2.5 | 2.4 |
| svg | 60 | 8.13 | 18.31 | 0.44 | 5.0 | 6.5 |
| text-search | 13 | 2.73 | 5.30 | 0.52 | 2.2 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.30 | 0.47 | 0.64 | 0.6 | 0.8 |
| bufreader | 4 | 0.54 | 0.70 | 0.78 | 0.8 | 0.9 |
| compression | 12 | 6.08 | 12.81 | 0.48 | 5.0 | 9.9 |
| css | 101 | 50.37 | 80.28 | 0.63 | 37.0 | 51.0 |
| fmt | 2 | 0.25 | 0.35 | 0.71 | 0.5 | 0.6 |
| hashmap | 11 | 0.89 | 1.44 | 0.62 | 1.0 | 1.3 |
| nbody | 2 | 0.27 | 0.35 | 0.77 | 0.5 | 0.6 |
| nes | 9 | 0.88 | 1.59 | 0.56 | 1.1 | 1.6 |
| parsing | 5 | 1.05 | 2.35 | 0.45 | 1.2 | 2.3 |
| raytracer | 9 | 0.93 | 0.97 | 0.96 | 2.6 | 2.5 |
| svg | 60 | 19.40 | 42.24 | 0.46 | 8.3 | 13.5 |
| text-search | 13 | 7.35 | 13.21 | 0.56 | 4.2 | 7.2 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.36× | 0 | 16 |
| bufreader | 0.90× | 1 | 0 |
| compression | 1.00× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 0.95× | 2 | 0 |
| hashmap | 1.02× | 1 | 4 |
| nbody | 1.01× | 0 | 1 |
| nes | 1.06× | 0 | 1 |
| parsing | 1.08× | 0 | 1 |
| raytracer | 1.03× | 0 | 1 |
| svg | 0.96× | 1 | 1 |
| text-search | 0.89× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.92 | 5.24 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 32.10 | 35.62 | 0.90 | unverified |
| arc-rc: arc_decrement | 0.27 | 0.41 | 0.66 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.66 | 1.70 | 0.97 | unverified |
| arc-rc: arc_drop | 6.16 | 6.41 | 0.96 | unverified |
| arc-rc: arc_increment | 0.91 | 0.98 | 0.92 | unverified |
| arc-rc: rc_alloc | 4.86 | 5.22 | 0.93 | unverified |
| arc-rc: rc_alloc_slice | 31.62 | 38.12 | 0.83 | unverified |
| arc-rc: rc_decrement | 0.27 | 0.41 | 0.67 | unverified |
| arc-rc: rc_deref | 0.03 | 0.07 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.14 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.64 | 1.54 | 1.07 | unverified |
| arc-rc: rc_drop | 6.16 | 6.48 | 0.95 | unverified |
| arc-rc: rc_increment | 0.91 | 0.99 | 0.92 | unverified |
| bufreader: bufreader_snappy | 88.11 | 79.65 | 1.11 | verified |
| compression: brotli-compress | 729.74 | 731.60 | 1.00 | verified |
| compression: brotli-decompress | 242.40 | 243.79 | 0.99 | verified |
| css: css-parse-fb | 195.26 | 228.61 | 0.85 | unverified |
| fmt: fmt-debug-derive | 261.17 | 246.14 | 1.06 | verified |
| fmt: fmt-write-str | 500.31 | 482.03 | 1.04 | verified |
| hashmap: hashmap_find_1m | 38.11 | 37.33 | 1.02 | unverified |
| hashmap: hashmap_find_misses_1m | 29.23 | 30.92 | 0.95 | unverified |
| hashmap: hashmap_insert_1m | 16.91 | 18.37 | 0.92 | unverified |
| hashmap: hashmap_iterate_1m | 2.00 | 2.34 | 0.85 | verified |
| hashmap: hashmap_remove_1m | 61.06 | 51.66 | 1.18 | unverified |
| nbody: nbody_5k | 1,340.83 | 1,349.82 | 0.99 | unverified |
| nes: pinky-nes15 | 360.86 | 384.16 | 0.94 | unverified |
| parsing: nom-json | 209.75 | 226.59 | 0.93 | unverified |
| raytracer: raytracer | 1,032.02 | 1,064.80 | 0.97 | unverified |
| svg: svg-parse-1 | 645.81 | 688.51 | 0.94 | unverified |
| svg: svg-render-1 | 272.71 | 237.59 | 1.15 | verified |
| text-search: regex-capture-1 | 24.74 | 19.94 | 1.24 | verified |
| text-search: regex-search-1 | 12.12 | 12.00 | 1.01 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
