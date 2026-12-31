# Compiling and running programs of well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.68× |
| Compiling at `-O3` | 2.01× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.718× | 1.684× | -2.0% |
| Compiling at `-O3` | 2.019× | 2.008× | -0.5% |
| Generated code at `-O3` | 1.000× | 1.005× | +0.6% |
| Standard library, CPU s | 41.7 | 36.4 | -12.7% |
| `-O0` compile compression, CPU s | 2.7 | 2.4 | -12.1% |
| `-O0` compile css, CPU s | 24.6 | 21.3 | -13.8% |
| `-O3` compile arc-rc, CPU s | 0.3 | 0.3 | -10.6% |
| arc-rc arc_decrement, CPU ms | 1.3 | 1.1 | -10.8% |
| arc-rc arc_deref, CPU ms | 0.1 | 0.1 | -10.8% |
| arc-rc arc_deref_slice, CPU ms | 0.2 | 0.1 | -41.6% |
| arc-rc arc_downgrade_upgrade, CPU ms | 3.2 | 2.8 | -11.9% |
| arc-rc arc_drop, CPU ms | 6.8 | 5.9 | -13.1% |
| arc-rc arc_increment, CPU ms | 1.3 | 1.2 | -11.1% |
| arc-rc rc_decrement, CPU ms | 0.2 | 0.2 | -11.1% |
| arc-rc rc_deref, CPU ms | 0.1 | 0.1 | -11.1% |
| arc-rc rc_deref_slice, CPU ms | 0.2 | 0.3 | +16.4% |
| arc-rc rc_downgrade_upgrade, CPU ms | 1.4 | 1.3 | -11.2% |
| compression brotli-compress, CPU ms | 653.3 | 553.1 | -15.3% |
| compression brotli-decompress, CPU ms | 315.1 | 276.2 | -12.4% |
| `-O3` compile css, CPU s | 53.4 | 46.2 | -13.3% |
| css css-parse-fb, CPU ms | 202.9 | 180.4 | -11.1% |
| `-O3` compile fmt, CPU s | 0.2 | 0.2 | -10.1% |
| fmt fmt-write-str, CPU ms | 360.1 | 310.8 | -13.7% |
| hashmap hashmap_find_1m, CPU ms | 31.0 | 27.6 | -11.0% |
| hashmap hashmap_find_misses_1m, CPU ms | 5.9 | 4.9 | -16.0% |
| `-O3` compile nbody, CPU s | 0.2 | 0.2 | -11.4% |
| nbody nbody_5k, CPU ms | 1,572.0 | 1,349.0 | -14.2% |
| `-O3` compile nes, CPU s | 1.1 | 0.9 | -15.8% |
| nes pinky-nes15, CPU ms | 252.8 | 225.7 | -10.7% |
| raytracer raytracer, CPU ms | 740.6 | 634.2 | -14.4% |
| `-O3` compile svg, CPU s | 25.1 | 21.1 | -16.1% |
| svg svg-parse-1, CPU ms | 497.0 | 431.2 | -13.2% |
| svg svg-render-1, CPU ms | 153.3 | 129.2 | -15.7% |
| `-O3` compile text-search, CPU s | 8.8 | 7.8 | -11.2% |
| text-search regex-capture-1, CPU ms | 1.9 | 1.7 | -12.7% |

28 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.21 | 0.66 | 0.4 | 0.5 |
| bufreader | 4 | 0.29 | 0.39 | 0.74 | 0.5 | 0.6 |
| compression | 12 | 2.36 | 3.90 | 0.61 | 2.2 | 3.3 |
| css | 102 | 21.26 | 47.22 | 0.45 | 12.6 | 22.8 |
| fmt | 2 | 0.13 | 0.16 | 0.78 | 0.3 | 0.4 |
| hashmap | 11 | 0.71 | 1.17 | 0.60 | 0.8 | 1.0 |
| nbody | 2 | 0.13 | 0.17 | 0.74 | 0.3 | 0.4 |
| nes | 9 | 0.56 | 0.90 | 0.62 | 0.8 | 1.0 |
| parsing | 5 | 0.65 | 1.46 | 0.45 | 0.8 | 1.5 |
| raytracer | 9 | 0.68 | 1.08 | 0.63 | 3.0 | 3.0 |
| svg | 63 | 8.83 | 18.79 | 0.47 | 5.1 | 6.5 |
| text-search | 13 | 2.84 | 5.64 | 0.50 | 2.1 | 3.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.27 | 0.58 | 0.48 | 0.6 | 0.9 |
| bufreader | 4 | 0.46 | 0.78 | 0.58 | 0.6 | 0.9 |
| compression | 12 | 6.43 | 16.15 | 0.40 | 5.2 | 12.0 |
| css | 102 | 46.25 | 92.79 | 0.50 | 34.6 | 60.6 |
| fmt | 2 | 0.20 | 0.37 | 0.55 | 0.4 | 0.6 |
| hashmap | 11 | 0.85 | 1.61 | 0.53 | 0.9 | 1.3 |
| nbody | 2 | 0.22 | 0.41 | 0.53 | 0.4 | 0.6 |
| nes | 9 | 0.92 | 1.71 | 0.54 | 1.1 | 1.6 |
| parsing | 5 | 1.11 | 2.71 | 0.41 | 1.1 | 2.3 |
| raytracer | 9 | 0.79 | 1.34 | 0.59 | 3.0 | 3.1 |
| svg | 63 | 21.09 | 48.31 | 0.44 | 8.6 | 15.0 |
| text-search | 13 | 7.85 | 16.50 | 0.48 | 4.3 | 7.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.02× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.96× | 2 | 0 |
| css | 1.11× | 0 | 1 |
| fmt | 1.02× | 2 | 0 |
| hashmap | 0.99× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 1.03× | 0 | 1 |
| parsing | 1.45× | 0 | 1 |
| raytracer | 0.99× | 0 | 1 |
| svg | 0.98× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.82 | 5.86 | 0.99 | unverified |
| arc-rc: arc_alloc_slice | 219.19 | 218.62 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.13 | 1.13 | 1.00 | unverified |
| arc-rc: arc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.78 | 2.73 | 1.02 | unverified |
| arc-rc: arc_drop | 5.94 | 5.69 | 1.04 | unverified |
| arc-rc: arc_increment | 1.18 | 1.17 | 1.00 | unverified |
| arc-rc: rc_alloc | 5.77 | 6.05 | 0.95 | unverified |
| arc-rc: rc_alloc_slice | 221.11 | 217.11 | 1.02 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.17 | 1.14 | unverified |
| arc-rc: rc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.27 | 0.14 | 1.99 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.25 | 1.12 | 1.12 | unverified |
| arc-rc: rc_drop | 6.05 | 5.63 | 1.07 | unverified |
| arc-rc: rc_increment | 0.69 | 0.69 | 0.99 | unverified |
| bufreader: bufreader_snappy | 85.50 | 85.10 | 1.00 | verified |
| compression: brotli-compress | 553.11 | 536.27 | 1.03 | verified |
| compression: brotli-decompress | 276.15 | 262.18 | 1.05 | verified |
| css: css-parse-fb | 180.36 | 200.24 | 0.90 | unverified |
| fmt: fmt-debug-derive | 150.75 | 156.28 | 0.96 | verified |
| fmt: fmt-write-str | 310.76 | 312.84 | 0.99 | verified |
| hashmap: hashmap_find_1m | 27.59 | 29.58 | 0.93 | unverified |
| hashmap: hashmap_find_misses_1m | 4.93 | 4.98 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 47.70 | 45.56 | 1.05 | unverified |
| hashmap: hashmap_iterate_1m | 1.71 | 1.56 | 1.10 | verified |
| hashmap: hashmap_remove_1m | 35.34 | 35.56 | 0.99 | unverified |
| nbody: nbody_5k | 1,348.97 | 995.98 | 1.35 | unverified |
| nes: pinky-nes15 | 225.70 | 232.49 | 0.97 | unverified |
| parsing: nom-json | 111.26 | 161.46 | 0.69 | unverified |
| raytracer: raytracer | 634.20 | 627.83 | 1.01 | unverified |
| svg: svg-parse-1 | 431.23 | 404.82 | 1.07 | unverified |
| svg: svg-render-1 | 129.24 | 131.66 | 0.98 | verified |
| text-search: regex-capture-1 | 1.68 | 1.51 | 1.11 | verified |
| text-search: regex-search-1 | 4.28 | 3.94 | 1.08 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
