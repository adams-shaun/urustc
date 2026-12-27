# Compiling and running programs of well-known crates

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.93× |
| Compiling at `-O3` | 2.45× |
| Generated code at `-O3` | 0.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.989× | 1.927× | -3.1% |
| Compiling at `-O3` | 2.342× | 2.452× | +4.7% |
| Generated code at `-O3` | 0.823× | 0.876× | +6.5% |
| Standard library, CPU s | 24.6 | 30.0 | +21.8% |
| `-O0` compile arc-rc, CPU s | 0.1 | 0.2 | +57.5% |
| arc-rc arc_deref, CPU ms | 0.6 | 0.1 | -80.9% |
| arc-rc arc_deref_slice, CPU ms | 0.7 | 0.1 | -80.5% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.2 | -41.1% |
| arc-rc rc_deref, CPU ms | 0.6 | 0.1 | -79.5% |
| arc-rc rc_deref_slice, CPU ms | 0.6 | 0.1 | -75.5% |
| arc-rc rc_downgrade_upgrade, CPU ms | 0.8 | 0.7 | -13.2% |
| arc-rc rc_drop, CPU ms | 4.8 | 4.0 | -16.4% |
| arc-rc rc_increment, CPU ms | 0.5 | 0.4 | -26.9% |
| compression brotli-compress, CPU ms | 662.5 | 507.6 | -23.4% |
| hashmap hashmap_find_1m, CPU ms | 34.3 | 29.3 | -14.7% |
| hashmap hashmap_find_misses_1m, CPU ms | 4.9 | 3.3 | -32.1% |
| nes pinky-nes15, CPU ms | 236.1 | 199.2 | -15.7% |
| `-O3` compile text-search, CPU s | 7.2 | 6.5 | -10.6% |
| text-search regex-capture-1, CPU ms | 2.4 | 2.1 | -10.7% |

44 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.21 | 0.88 | 0.4 | 0.5 |
| bufreader | 4 | 0.23 | 0.44 | 0.52 | 0.4 | 0.6 |
| compression | 12 | 2.05 | 3.79 | 0.54 | 2.0 | 3.2 |
| css | 102 | 17.45 | 44.99 | 0.39 | 10.7 | 21.6 |
| fmt | 2 | 0.11 | 0.17 | 0.64 | 0.3 | 0.4 |
| hashmap | 11 | 0.60 | 1.14 | 0.52 | 0.7 | 1.0 |
| nbody | 2 | 0.11 | 0.18 | 0.62 | 0.3 | 0.4 |
| nes | 9 | 0.46 | 0.95 | 0.48 | 0.7 | 1.1 |
| parsing | 5 | 0.56 | 1.45 | 0.38 | 0.7 | 1.4 |
| raytracer | 9 | 0.57 | 1.02 | 0.56 | 2.5 | 2.5 |
| svg | 63 | 7.36 | 17.79 | 0.41 | 4.4 | 6.2 |
| text-search | 13 | 2.38 | 5.37 | 0.44 | 1.8 | 3.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.59 | 0.38 | 0.5 | 0.8 |
| bufreader | 4 | 0.39 | 0.81 | 0.47 | 0.6 | 0.9 |
| compression | 12 | 5.34 | 16.84 | 0.32 | 4.4 | 12.6 |
| css | 102 | 35.45 | 91.08 | 0.39 | 26.3 | 60.1 |
| fmt | 2 | 0.17 | 0.37 | 0.45 | 0.4 | 0.6 |
| hashmap | 11 | 0.71 | 1.50 | 0.47 | 0.8 | 1.2 |
| nbody | 2 | 0.18 | 0.42 | 0.43 | 0.4 | 0.6 |
| nes | 9 | 0.77 | 1.83 | 0.42 | 0.9 | 1.7 |
| parsing | 5 | 0.92 | 2.71 | 0.34 | 0.9 | 2.3 |
| raytracer | 9 | 0.69 | 1.33 | 0.52 | 2.6 | 2.8 |
| svg | 63 | 18.13 | 49.36 | 0.37 | 7.6 | 15.0 |
| text-search | 13 | 6.45 | 16.83 | 0.38 | 3.7 | 7.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.93× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.93× | 2 | 0 |
| css | 1.03× | 0 | 1 |
| fmt | 0.91× | 2 | 0 |
| hashmap | 0.84× | 1 | 4 |
| nbody | 0.76× | 0 | 1 |
| nes | 0.85× | 0 | 1 |
| parsing | 1.05× | 0 | 1 |
| raytracer | 0.96× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.57× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.93 | 3.79 | 1.04 | unverified |
| arc-rc: arc_alloc_slice | 173.22 | 172.27 | 1.01 | unverified |
| arc-rc: arc_decrement | 2.46 | 2.31 | 1.06 | unverified |
| arc-rc: arc_deref | 0.12 | 0.12 | 1.01 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.12 | 1.22 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.59 | 4.97 | 1.13 | unverified |
| arc-rc: arc_drop | 7.71 | 7.19 | 1.07 | unverified |
| arc-rc: arc_increment | 2.70 | 2.54 | 1.06 | unverified |
| arc-rc: rc_alloc | 3.94 | 3.67 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 177.52 | 173.01 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.20 | 0.12 | 1.63 | unverified |
| arc-rc: rc_deref | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: rc_deref_slice | 0.14 | 0.12 | 1.23 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.73 | 0.97 | 0.75 | unverified |
| arc-rc: rc_drop | 4.04 | 3.66 | 1.10 | unverified |
| arc-rc: rc_increment | 0.37 | 0.39 | 0.93 | unverified |
| bufreader: bufreader_snappy | 65.10 | 64.70 | 1.01 | verified |
| compression: brotli-compress | 507.57 | 456.71 | 1.11 | verified |
| compression: brotli-decompress | 216.75 | 209.92 | 1.03 | verified |
| css: css-parse-fb | 151.74 | 155.64 | 0.97 | unverified |
| fmt: fmt-debug-derive | 110.00 | 94.97 | 1.16 | verified |
| fmt: fmt-write-str | 243.63 | 232.17 | 1.05 | verified |
| hashmap: hashmap_find_1m | 29.27 | 25.28 | 1.16 | unverified |
| hashmap: hashmap_find_misses_1m | 3.32 | 3.44 | 0.97 | unverified |
| hashmap: hashmap_insert_1m | 39.81 | 39.10 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 2.48 | 1.35 | 1.84 | verified |
| hashmap: hashmap_remove_1m | 42.56 | 37.07 | 1.15 | unverified |
| nbody: nbody_5k | 942.73 | 712.78 | 1.32 | unverified |
| nes: pinky-nes15 | 199.16 | 169.75 | 1.17 | unverified |
| parsing: nom-json | 117.66 | 123.95 | 0.95 | unverified |
| raytracer: raytracer | 504.06 | 483.94 | 1.04 | unverified |
| svg: svg-parse-1 | 362.66 | 319.30 | 1.14 | unverified |
| svg: svg-render-1 | 143.99 | 108.12 | 1.33 | verified |
| text-search: regex-capture-1 | 2.12 | 1.20 | 1.78 | verified |
| text-search: regex-search-1 | 5.19 | 2.98 | 1.74 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
