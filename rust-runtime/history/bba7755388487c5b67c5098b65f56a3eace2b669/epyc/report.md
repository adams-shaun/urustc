# Compiling and running programs of well-known crates

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.90× |
| Compiling at `-O3` | 2.19× |
| Generated code at `-O3` | 0.81× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.916× | 1.903× | -0.6% |
| Compiling at `-O3` | 2.196× | 2.192× | -0.2% |
| Generated code at `-O3` | 0.812× | 0.812× | -0.1% |
| Standard library, CPU s | 27.5 | 26.8 | -2.6% |
| arc-rc rc_increment, CPU ms | 0.8 | 0.7 | -16.6% |
| hashmap hashmap_find_1m, CPU ms | 29.7 | 25.1 | -15.5% |
| hashmap hashmap_remove_1m, CPU ms | 36.0 | 31.6 | -12.4% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.22 | 0.59 | 0.4 | 0.5 |
| bufreader | 4 | 0.25 | 0.41 | 0.60 | 0.5 | 0.6 |
| compression | 12 | 2.23 | 4.08 | 0.55 | 2.1 | 3.4 |
| css | 102 | 19.79 | 48.74 | 0.41 | 11.7 | 23.4 |
| fmt | 2 | 0.12 | 0.17 | 0.68 | 0.3 | 0.4 |
| hashmap | 11 | 0.65 | 1.21 | 0.53 | 0.7 | 1.0 |
| nbody | 2 | 0.12 | 0.19 | 0.66 | 0.3 | 0.4 |
| nes | 9 | 0.49 | 0.97 | 0.51 | 0.7 | 1.1 |
| parsing | 5 | 0.61 | 1.55 | 0.40 | 0.7 | 1.5 |
| raytracer | 9 | 0.64 | 1.08 | 0.59 | 2.9 | 2.9 |
| svg | 63 | 8.28 | 19.55 | 0.42 | 4.8 | 6.7 |
| text-search | 13 | 2.71 | 5.77 | 0.47 | 2.0 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.62 | 0.43 | 0.5 | 0.9 |
| bufreader | 4 | 0.44 | 0.82 | 0.53 | 0.6 | 1.0 |
| compression | 12 | 6.58 | 17.19 | 0.38 | 5.4 | 12.5 |
| css | 102 | 43.59 | 96.76 | 0.45 | 32.6 | 63.6 |
| fmt | 2 | 0.19 | 0.39 | 0.49 | 0.4 | 0.6 |
| hashmap | 11 | 0.80 | 1.62 | 0.49 | 0.9 | 1.4 |
| nbody | 2 | 0.20 | 0.43 | 0.46 | 0.4 | 0.6 |
| nes | 9 | 0.89 | 1.83 | 0.49 | 1.0 | 1.7 |
| parsing | 5 | 1.13 | 2.87 | 0.39 | 1.1 | 2.4 |
| raytracer | 9 | 0.76 | 1.41 | 0.54 | 2.9 | 3.2 |
| svg | 63 | 20.75 | 51.78 | 0.40 | 8.5 | 15.8 |
| text-search | 13 | 7.80 | 17.45 | 0.45 | 4.5 | 8.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.61× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.79× | 2 | 0 |
| css | 0.98× | 0 | 1 |
| fmt | 0.91× | 2 | 0 |
| hashmap | 0.80× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.71× | 0 | 1 |
| parsing | 1.12× | 0 | 1 |
| raytracer | 0.90× | 0 | 1 |
| svg | 0.77× | 1 | 1 |
| text-search | 0.57× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.35 | 6.22 | 1.02 | unverified |
| arc-rc: arc_alloc_slice | 220.43 | 217.47 | 1.01 | unverified |
| arc-rc: arc_decrement | 1.13 | 1.14 | 0.99 | unverified |
| arc-rc: arc_deref | 0.68 | 0.14 | 5.02 | unverified |
| arc-rc: arc_deref_slice | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.05 | 2.73 | 1.12 | unverified |
| arc-rc: arc_drop | 5.99 | 5.67 | 1.06 | unverified |
| arc-rc: arc_increment | 1.17 | 1.17 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.31 | 5.92 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 219.65 | 219.47 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.42 | 0.28 | 1.47 | unverified |
| arc-rc: rc_deref | 0.82 | 0.14 | 6.03 | unverified |
| arc-rc: rc_deref_slice | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.27 | 1.12 | 1.13 | unverified |
| arc-rc: rc_drop | 6.06 | 5.53 | 1.10 | unverified |
| arc-rc: rc_increment | 0.69 | 0.69 | 1.00 | unverified |
| bufreader: bufreader_snappy | 82.09 | 81.27 | 1.01 | verified |
| compression: brotli-compress | 796.50 | 533.27 | 1.49 | verified |
| compression: brotli-decompress | 276.43 | 260.79 | 1.06 | verified |
| css: css-parse-fb | 200.88 | 197.63 | 1.02 | unverified |
| fmt: fmt-debug-derive | 152.72 | 136.91 | 1.12 | verified |
| fmt: fmt-write-str | 330.14 | 303.14 | 1.09 | verified |
| hashmap: hashmap_find_1m | 25.07 | 24.10 | 1.04 | unverified |
| hashmap: hashmap_find_misses_1m | 5.72 | 4.19 | 1.37 | unverified |
| hashmap: hashmap_insert_1m | 43.27 | 41.76 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 2.83 | 1.50 | 1.89 | verified |
| hashmap: hashmap_remove_1m | 31.58 | 28.83 | 1.10 | unverified |
| nbody: nbody_5k | 1,348.56 | 1,005.03 | 1.34 | unverified |
| nes: pinky-nes15 | 322.14 | 230.22 | 1.40 | unverified |
| parsing: nom-json | 144.30 | 161.90 | 0.89 | unverified |
| raytracer: raytracer | 741.01 | 669.25 | 1.11 | unverified |
| svg: svg-parse-1 | 468.49 | 402.74 | 1.16 | unverified |
| svg: svg-render-1 | 197.15 | 136.47 | 1.44 | verified |
| text-search: regex-capture-1 | 2.82 | 1.49 | 1.89 | verified |
| text-search: regex-search-1 | 6.40 | 3.91 | 1.64 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
