# Compiling and running programs of well-known crates

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.92× |
| Compiling at `-O3` | 2.29× |
| Generated code at `-O3` | 0.87× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.903× | 1.915× | +0.6% |
| Compiling at `-O3` | 2.192× | 2.292× | +4.6% |
| Generated code at `-O3` | 0.812× | 0.874× | +7.7% |
| Standard library, CPU s | 26.8 | 34.2 | +27.4% |
| `-O0` compile bufreader, CPU s | 0.2 | 0.3 | +11.9% |
| arc-rc arc_deref, CPU ms | 0.7 | 0.1 | -80.1% |
| arc-rc arc_deref_slice, CPU ms | 0.8 | 0.3 | -66.9% |
| arc-rc rc_decrement, CPU ms | 0.4 | 0.3 | -18.9% |
| arc-rc rc_deref, CPU ms | 0.8 | 0.1 | -83.4% |
| arc-rc rc_deref_slice, CPU ms | 0.8 | 0.3 | -66.9% |
| arc-rc rc_increment, CPU ms | 0.7 | 0.6 | -12.1% |
| compression brotli-compress, CPU ms | 796.5 | 627.5 | -21.2% |
| hashmap hashmap_find_misses_1m, CPU ms | 5.7 | 4.5 | -20.8% |
| nes pinky-nes15, CPU ms | 322.1 | 277.2 | -14.0% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.22 | 0.61 | 0.4 | 0.5 |
| bufreader | 4 | 0.28 | 0.41 | 0.67 | 0.5 | 0.6 |
| compression | 12 | 2.33 | 4.24 | 0.55 | 2.2 | 3.6 |
| css | 102 | 20.90 | 51.18 | 0.41 | 12.4 | 24.5 |
| fmt | 2 | 0.11 | 0.18 | 0.62 | 0.3 | 0.4 |
| hashmap | 11 | 0.65 | 1.28 | 0.51 | 0.8 | 1.1 |
| nbody | 2 | 0.12 | 0.20 | 0.62 | 0.3 | 0.4 |
| nes | 9 | 0.51 | 1.02 | 0.50 | 0.8 | 1.1 |
| parsing | 5 | 0.65 | 1.62 | 0.40 | 0.8 | 1.6 |
| raytracer | 9 | 0.66 | 1.16 | 0.56 | 2.9 | 3.0 |
| svg | 63 | 8.63 | 20.26 | 0.43 | 5.0 | 7.0 |
| text-search | 13 | 2.73 | 5.83 | 0.47 | 2.1 | 3.4 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.25 | 0.62 | 0.41 | 0.5 | 0.9 |
| bufreader | 4 | 0.43 | 0.83 | 0.52 | 0.6 | 1.0 |
| compression | 12 | 6.02 | 17.70 | 0.34 | 4.9 | 13.0 |
| css | 102 | 43.17 | 100.52 | 0.43 | 32.0 | 65.9 |
| fmt | 2 | 0.19 | 0.39 | 0.48 | 0.4 | 0.6 |
| hashmap | 11 | 0.80 | 1.69 | 0.48 | 0.9 | 1.4 |
| nbody | 2 | 0.20 | 0.45 | 0.45 | 0.4 | 0.7 |
| nes | 9 | 0.86 | 1.85 | 0.47 | 1.0 | 1.7 |
| parsing | 5 | 1.08 | 2.98 | 0.36 | 1.1 | 2.6 |
| raytracer | 9 | 0.78 | 1.42 | 0.55 | 3.0 | 3.2 |
| svg | 63 | 20.69 | 52.90 | 0.39 | 8.4 | 16.1 |
| text-search | 13 | 7.38 | 17.95 | 0.41 | 4.2 | 8.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.89× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.92× | 2 | 0 |
| css | 0.99× | 0 | 1 |
| fmt | 0.86× | 2 | 0 |
| hashmap | 0.86× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 0.83× | 0 | 1 |
| parsing | 1.11× | 0 | 1 |
| raytracer | 0.95× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.63× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.56 | 6.12 | 1.07 | unverified |
| arc-rc: arc_alloc_slice | 219.99 | 216.89 | 1.01 | unverified |
| arc-rc: arc_decrement | 1.13 | 1.14 | 0.99 | unverified |
| arc-rc: arc_deref | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_deref_slice | 0.27 | 0.14 | 1.99 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.84 | 2.74 | 1.04 | unverified |
| arc-rc: arc_drop | 6.00 | 5.69 | 1.05 | unverified |
| arc-rc: arc_increment | 1.17 | 1.17 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.40 | 5.89 | 1.09 | unverified |
| arc-rc: rc_alloc_slice | 221.30 | 218.97 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.28 | 1.21 | unverified |
| arc-rc: rc_deref | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: rc_deref_slice | 0.27 | 0.14 | 1.99 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.27 | 1.13 | 1.12 | unverified |
| arc-rc: rc_drop | 5.94 | 5.56 | 1.07 | unverified |
| arc-rc: rc_increment | 0.61 | 0.69 | 0.87 | unverified |
| bufreader: bufreader_snappy | 82.68 | 83.10 | 0.99 | verified |
| compression: brotli-compress | 627.54 | 562.54 | 1.12 | verified |
| compression: brotli-decompress | 279.16 | 266.10 | 1.05 | verified |
| css: css-parse-fb | 199.24 | 197.96 | 1.01 | unverified |
| fmt: fmt-debug-derive | 157.92 | 135.36 | 1.17 | verified |
| fmt: fmt-write-str | 346.82 | 302.22 | 1.15 | verified |
| hashmap: hashmap_find_1m | 24.27 | 25.45 | 0.95 | unverified |
| hashmap: hashmap_find_misses_1m | 4.53 | 4.20 | 1.08 | unverified |
| hashmap: hashmap_insert_1m | 45.49 | 42.71 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 2.80 | 1.60 | 1.75 | verified |
| hashmap: hashmap_remove_1m | 33.81 | 31.13 | 1.09 | unverified |
| nbody: nbody_5k | 1,349.25 | 1,003.81 | 1.34 | unverified |
| nes: pinky-nes15 | 277.18 | 230.28 | 1.20 | unverified |
| parsing: nom-json | 149.41 | 166.19 | 0.90 | unverified |
| raytracer: raytracer | 708.66 | 674.69 | 1.05 | unverified |
| svg: svg-parse-1 | 468.69 | 404.45 | 1.16 | unverified |
| svg: svg-render-1 | 187.35 | 135.20 | 1.39 | verified |
| text-search: regex-capture-1 | 2.61 | 1.49 | 1.75 | verified |
| text-search: regex-search-1 | 5.88 | 4.05 | 1.45 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
