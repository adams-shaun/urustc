# Compiling and running programs of well-known crates

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.72× |
| Compiling at `-O3` | 2.02× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `7acb7850c` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.738× | 1.718× | -1.1% |
| Compiling at `-O3` | 2.125× | 2.019× | -5.0% |
| Generated code at `-O3` | 0.877× | 1.000× | +14.0% |
| Standard library, CPU s | 35.8 | 41.7 | +16.5% |
| `-O0` compile bufreader, CPU s | 0.3 | 0.3 | +24.7% |
| `-O0` compile compression, CPU s | 2.3 | 2.7 | +16.1% |
| `-O0` compile css, CPU s | 20.5 | 24.6 | +20.2% |
| `-O0` compile fmt, CPU s | 0.1 | 0.1 | +11.8% |
| `-O0` compile raytracer, CPU s | 0.7 | 0.7 | +10.5% |
| `-O3` compile arc-rc, CPU s | 0.3 | 0.3 | +16.3% |
| arc-rc arc_decrement, CPU ms | 1.1 | 1.3 | +12.4% |
| arc-rc arc_deref, CPU ms | 0.1 | 0.1 | -43.7% |
| arc-rc arc_deref_slice, CPU ms | 0.1 | 0.2 | +71.2% |
| arc-rc arc_downgrade_upgrade, CPU ms | 2.8 | 3.2 | +11.4% |
| arc-rc arc_drop, CPU ms | 6.1 | 6.8 | +12.5% |
| arc-rc arc_increment, CPU ms | 1.2 | 1.3 | +12.6% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.2 | -36.4% |
| arc-rc rc_deref, CPU ms | 0.1 | 0.1 | -43.4% |
| arc-rc rc_deref_slice, CPU ms | 0.1 | 0.2 | +71.3% |
| arc-rc rc_downgrade_upgrade, CPU ms | 1.3 | 1.4 | +11.6% |
| arc-rc rc_drop, CPU ms | 5.9 | 6.6 | +11.4% |
| `-O3` compile bufreader, CPU s | 0.4 | 0.5 | +13.2% |
| compression brotli-decompress, CPU ms | 275.5 | 315.1 | +14.4% |
| `-O3` compile css, CPU s | 43.6 | 53.4 | +22.3% |
| `-O3` compile fmt, CPU s | 0.2 | 0.2 | +14.3% |
| hashmap hashmap_find_1m, CPU ms | 27.7 | 31.0 | +11.8% |
| hashmap hashmap_find_misses_1m, CPU ms | 5.3 | 5.9 | +11.8% |
| hashmap hashmap_insert_1m, CPU ms | 46.5 | 51.8 | +11.6% |
| hashmap hashmap_iterate_1m, CPU ms | 2.8 | 1.9 | -32.6% |
| `-O3` compile nbody, CPU s | 0.2 | 0.2 | +24.6% |
| nbody nbody_5k, CPU ms | 1,348.9 | 1,572.0 | +16.5% |
| `-O3` compile nes, CPU s | 0.9 | 1.1 | +21.4% |
| parsing nom-json, CPU ms | 144.7 | 116.5 | -19.4% |
| `-O3` compile svg, CPU s | 20.8 | 25.1 | +21.0% |
| svg svg-render-1, CPU ms | 189.3 | 153.3 | -19.0% |
| `-O3` compile text-search, CPU s | 7.5 | 8.8 | +18.0% |
| text-search regex-capture-1, CPU ms | 2.6 | 1.9 | -26.1% |
| text-search regex-search-1, CPU ms | 5.9 | 4.7 | -21.0% |

25 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.15 | 0.24 | 0.60 | 0.5 | 0.6 |
| bufreader | 4 | 0.32 | 0.47 | 0.70 | 0.6 | 0.7 |
| compression | 12 | 2.69 | 4.64 | 0.58 | 2.5 | 4.0 |
| css | 102 | 24.65 | 53.84 | 0.46 | 14.4 | 25.7 |
| fmt | 2 | 0.13 | 0.17 | 0.76 | 0.4 | 0.4 |
| hashmap | 11 | 0.72 | 1.23 | 0.59 | 0.9 | 1.1 |
| nbody | 2 | 0.14 | 0.18 | 0.74 | 0.4 | 0.4 |
| nes | 9 | 0.56 | 0.96 | 0.58 | 0.8 | 1.1 |
| parsing | 5 | 0.69 | 1.54 | 0.45 | 0.8 | 1.6 |
| raytracer | 9 | 0.74 | 1.10 | 0.67 | 3.2 | 3.2 |
| svg | 63 | 9.17 | 20.88 | 0.44 | 5.3 | 7.4 |
| text-search | 13 | 3.04 | 5.77 | 0.53 | 2.3 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.31 | 0.65 | 0.47 | 0.6 | 1.0 |
| bufreader | 4 | 0.49 | 0.81 | 0.60 | 0.7 | 1.0 |
| compression | 12 | 6.39 | 16.72 | 0.38 | 5.2 | 12.4 |
| css | 102 | 53.36 | 106.52 | 0.50 | 40.3 | 69.9 |
| fmt | 2 | 0.23 | 0.43 | 0.54 | 0.5 | 0.7 |
| hashmap | 11 | 0.86 | 1.67 | 0.51 | 0.9 | 1.4 |
| nbody | 2 | 0.25 | 0.47 | 0.53 | 0.5 | 0.7 |
| nes | 9 | 1.09 | 2.01 | 0.54 | 1.2 | 1.9 |
| parsing | 5 | 1.22 | 2.95 | 0.41 | 1.2 | 2.6 |
| raytracer | 9 | 0.84 | 1.42 | 0.59 | 3.3 | 3.4 |
| svg | 63 | 25.14 | 58.05 | 0.43 | 10.3 | 18.1 |
| text-search | 13 | 8.84 | 18.59 | 0.48 | 4.8 | 9.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.98× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.93× | 2 | 0 |
| css | 1.12× | 0 | 1 |
| fmt | 1.01× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 0.72× | 0 | 1 |
| nes | 1.03× | 0 | 1 |
| parsing | 1.51× | 0 | 1 |
| raytracer | 1.00× | 0 | 1 |
| svg | 0.96× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.35 | 6.45 | 0.99 | unverified |
| arc-rc: arc_alloc_slice | 234.22 | 238.60 | 0.98 | unverified |
| arc-rc: arc_decrement | 1.26 | 1.18 | 1.07 | unverified |
| arc-rc: arc_deref | 0.08 | 0.14 | 0.54 | unverified |
| arc-rc: arc_deref_slice | 0.23 | 0.14 | 1.65 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.15 | 2.82 | 1.12 | unverified |
| arc-rc: arc_drop | 6.83 | 6.09 | 1.12 | unverified |
| arc-rc: arc_increment | 1.32 | 1.31 | 1.01 | unverified |
| arc-rc: rc_alloc | 6.25 | 6.46 | 0.97 | unverified |
| arc-rc: rc_alloc_slice | 238.04 | 232.13 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.22 | 0.18 | 1.17 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.52 | unverified |
| arc-rc: rc_deref_slice | 0.23 | 0.15 | 1.55 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.41 | 1.24 | 1.14 | unverified |
| arc-rc: rc_drop | 6.62 | 6.17 | 1.07 | unverified |
| arc-rc: rc_increment | 0.76 | 0.77 | 0.99 | unverified |
| bufreader: bufreader_snappy | 83.82 | 84.80 | 0.99 | verified |
| compression: brotli-compress | 653.34 | 613.07 | 1.07 | verified |
| compression: brotli-decompress | 315.11 | 292.02 | 1.08 | verified |
| css: css-parse-fb | 202.95 | 227.01 | 0.89 | unverified |
| fmt: fmt-debug-derive | 167.03 | 177.17 | 0.94 | verified |
| fmt: fmt-write-str | 360.10 | 346.99 | 1.04 | verified |
| hashmap: hashmap_find_1m | 31.00 | 31.64 | 0.98 | unverified |
| hashmap: hashmap_find_misses_1m | 5.87 | 4.93 | 1.19 | unverified |
| hashmap: hashmap_insert_1m | 51.83 | 51.02 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 1.89 | 1.76 | 1.08 | verified |
| hashmap: hashmap_remove_1m | 38.24 | 37.89 | 1.01 | unverified |
| nbody: nbody_5k | 1,572.03 | 1,128.06 | 1.39 | unverified |
| nes: pinky-nes15 | 252.84 | 261.15 | 0.97 | unverified |
| parsing: nom-json | 116.54 | 176.32 | 0.66 | unverified |
| raytracer: raytracer | 740.62 | 738.50 | 1.00 | unverified |
| svg: svg-parse-1 | 497.01 | 464.54 | 1.07 | unverified |
| svg: svg-render-1 | 153.33 | 150.46 | 1.02 | verified |
| text-search: regex-capture-1 | 1.93 | 1.73 | 1.12 | verified |
| text-search: regex-search-1 | 4.70 | 4.56 | 1.03 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
