# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.44× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.426× | 1.445× | +1.3% |
| Compiling at `-O3` | 1.600× | 1.622× | +1.4% |
| Generated code at `-O3` | 1.044× | 1.032× | -1.1% |
| Standard library, CPU s | 0.0 | 0.0 | +5.4% |
| hashmap hashmap_find_1m, CPU ms | 41.0 | 47.2 | +15.0% |
| hashmap hashmap_remove_1m, CPU ms | 66.9 | 75.1 | +12.3% |

57 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.24 | 0.90 | 0.6 | 0.7 |
| bufreader | 4 | 0.47 | 0.49 | 0.97 | 0.8 | 0.8 |
| compression | 12 | 2.97 | 5.17 | 0.58 | 2.8 | 4.3 |
| css | 101 | 30.47 | 59.07 | 0.52 | 16.1 | 28.3 |
| fmt | 2 | 0.21 | 0.19 | 1.08 | 0.5 | 0.5 |
| hashmap | 11 | 0.99 | 1.46 | 0.68 | 1.2 | 1.3 |
| nbody | 2 | 0.22 | 0.21 | 1.02 | 0.5 | 0.5 |
| nes | 9 | 0.68 | 1.19 | 0.57 | 1.0 | 1.4 |
| parsing | 5 | 0.79 | 1.69 | 0.47 | 1.0 | 1.8 |
| raytracer | 9 | 0.97 | 0.98 | 0.99 | 3.3 | 3.2 |
| svg | 60 | 10.88 | 24.53 | 0.44 | 6.4 | 8.5 |
| text-search | 13 | 3.55 | 6.72 | 0.53 | 2.8 | 4.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.39 | 0.60 | 0.65 | 0.8 | 1.0 |
| bufreader | 4 | 0.68 | 0.87 | 0.79 | 1.0 | 1.1 |
| compression | 12 | 7.64 | 15.96 | 0.48 | 6.3 | 12.4 |
| css | 101 | 64.58 | 103.39 | 0.62 | 46.6 | 64.3 |
| fmt | 2 | 0.31 | 0.39 | 0.80 | 0.6 | 0.7 |
| hashmap | 11 | 1.17 | 1.91 | 0.61 | 1.4 | 1.7 |
| nbody | 2 | 0.32 | 0.44 | 0.74 | 0.6 | 0.7 |
| nes | 9 | 1.15 | 2.03 | 0.56 | 1.4 | 2.0 |
| parsing | 5 | 1.34 | 2.98 | 0.45 | 1.5 | 2.9 |
| raytracer | 9 | 1.12 | 1.22 | 0.92 | 3.4 | 3.4 |
| svg | 60 | 25.82 | 56.35 | 0.46 | 10.7 | 18.0 |
| text-search | 13 | 9.11 | 17.66 | 0.52 | 5.6 | 9.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.31× | 0 | 16 |
| bufreader | 0.95× | 1 | 0 |
| compression | 1.01× | 2 | 0 |
| css | 1.20× | 0 | 1 |
| fmt | 1.06× | 2 | 0 |
| hashmap | 0.90× | 1 | 4 |
| nbody | 0.99× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.22× | 0 | 1 |
| raytracer | 0.88× | 0 | 1 |
| svg | 0.99× | 1 | 1 |
| text-search | 0.92× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.07 | 6.77 | 0.90 | unverified |
| arc-rc: arc_alloc_slice | 36.88 | 37.46 | 0.98 | unverified |
| arc-rc: arc_decrement | 0.31 | 0.47 | 0.66 | unverified |
| arc-rc: arc_deref | 0.02 | 0.04 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.15 | 0.15 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.35 | 2.56 | 0.92 | unverified |
| arc-rc: arc_drop | 7.69 | 8.26 | 0.93 | unverified |
| arc-rc: arc_increment | 1.43 | 1.38 | 1.04 | unverified |
| arc-rc: rc_alloc | 5.84 | 6.74 | 0.87 | unverified |
| arc-rc: rc_alloc_slice | 37.96 | 38.46 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.47 | 0.47 | 1.01 | unverified |
| arc-rc: rc_deref | 0.04 | 0.08 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.15 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.41 | 2.50 | 0.96 | unverified |
| arc-rc: rc_drop | 7.64 | 8.32 | 0.92 | unverified |
| arc-rc: rc_increment | 1.53 | 1.37 | 1.12 | unverified |
| bufreader: bufreader_snappy | 101.01 | 96.00 | 1.05 | verified |
| compression: brotli-compress | 873.94 | 880.05 | 0.99 | verified |
| compression: brotli-decompress | 289.67 | 292.03 | 0.99 | verified |
| css: css-parse-fb | 249.39 | 298.35 | 0.84 | unverified |
| fmt: fmt-debug-derive | 343.71 | 381.54 | 0.90 | verified |
| fmt: fmt-write-str | 633.49 | 645.75 | 0.98 | verified |
| hashmap: hashmap_find_1m | 47.18 | 39.98 | 1.18 | unverified |
| hashmap: hashmap_find_misses_1m | 36.73 | 38.94 | 0.94 | unverified |
| hashmap: hashmap_insert_1m | 18.09 | 17.74 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 3.41 | 3.03 | 1.13 | verified |
| hashmap: hashmap_remove_1m | 75.15 | 56.31 | 1.33 | unverified |
| nbody: nbody_5k | 1,430.92 | 1,420.30 | 1.01 | unverified |
| nes: pinky-nes15 | 479.51 | 501.92 | 0.96 | unverified |
| parsing: nom-json | 235.48 | 287.67 | 0.82 | unverified |
| raytracer: raytracer | 1,343.56 | 1,188.47 | 1.13 | unverified |
| svg: svg-parse-1 | 811.37 | 849.28 | 0.96 | unverified |
| svg: svg-render-1 | 319.47 | 297.72 | 1.07 | verified |
| text-search: regex-capture-1 | 29.69 | 24.06 | 1.23 | verified |
| text-search: regex-search-1 | 14.02 | 14.61 | 0.96 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
