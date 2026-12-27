# Compiling and running programs of well-known crates

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.91× |
| Compiling at `-O3` | 2.28× |
| Generated code at `-O3` | 0.87× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.915× | 1.908× | -0.4% |
| Compiling at `-O3` | 2.292× | 2.283× | -0.4% |
| Generated code at `-O3` | 0.874× | 0.874× | -0.0% |
| Standard library, CPU s | 34.2 | 33.0 | -3.4% |
| arc-rc rc_deref_slice, CPU ms | 0.3 | 0.1 | -49.9% |
| arc-rc rc_increment, CPU ms | 0.6 | 0.7 | +16.5% |

57 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.22 | 0.59 | 0.4 | 0.5 |
| bufreader | 4 | 0.26 | 0.41 | 0.65 | 0.5 | 0.6 |
| compression | 12 | 2.27 | 4.06 | 0.56 | 2.2 | 3.4 |
| css | 102 | 19.85 | 48.91 | 0.41 | 11.9 | 23.3 |
| fmt | 2 | 0.12 | 0.17 | 0.69 | 0.3 | 0.4 |
| hashmap | 11 | 0.64 | 1.22 | 0.52 | 0.8 | 1.0 |
| nbody | 2 | 0.12 | 0.19 | 0.62 | 0.3 | 0.4 |
| nes | 9 | 0.49 | 0.98 | 0.50 | 0.7 | 1.1 |
| parsing | 5 | 0.61 | 1.57 | 0.39 | 0.8 | 1.5 |
| raytracer | 9 | 0.63 | 1.07 | 0.59 | 2.9 | 3.0 |
| svg | 63 | 8.17 | 19.71 | 0.41 | 4.8 | 6.7 |
| text-search | 13 | 2.68 | 5.74 | 0.47 | 2.0 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.25 | 0.61 | 0.41 | 0.5 | 0.9 |
| bufreader | 4 | 0.42 | 0.82 | 0.52 | 0.6 | 1.0 |
| compression | 12 | 5.95 | 17.19 | 0.35 | 4.8 | 12.5 |
| css | 102 | 41.59 | 97.06 | 0.43 | 30.9 | 63.6 |
| fmt | 2 | 0.19 | 0.39 | 0.49 | 0.4 | 0.6 |
| hashmap | 11 | 0.80 | 1.64 | 0.48 | 0.9 | 1.4 |
| nbody | 2 | 0.19 | 0.43 | 0.44 | 0.4 | 0.6 |
| nes | 9 | 0.85 | 1.85 | 0.46 | 1.0 | 1.7 |
| parsing | 5 | 1.11 | 2.87 | 0.39 | 1.1 | 2.5 |
| raytracer | 9 | 0.76 | 1.41 | 0.54 | 3.0 | 3.2 |
| svg | 63 | 20.09 | 51.82 | 0.39 | 8.2 | 15.6 |
| text-search | 13 | 7.17 | 17.51 | 0.41 | 4.2 | 7.9 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.94× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.92× | 2 | 0 |
| css | 1.00× | 0 | 1 |
| fmt | 0.87× | 2 | 0 |
| hashmap | 0.85× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 0.83× | 0 | 1 |
| parsing | 1.10× | 0 | 1 |
| raytracer | 0.95× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.61× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.57 | 6.16 | 1.07 | unverified |
| arc-rc: arc_alloc_slice | 213.69 | 213.17 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.12 | 1.14 | 0.99 | unverified |
| arc-rc: arc_deref | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_deref_slice | 0.27 | 0.14 | 1.99 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.83 | 2.74 | 1.04 | unverified |
| arc-rc: arc_drop | 6.19 | 5.67 | 1.09 | unverified |
| arc-rc: arc_increment | 1.17 | 1.18 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.31 | 5.89 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 214.29 | 215.49 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.29 | 1.16 | unverified |
| arc-rc: rc_deref | 0.14 | 0.19 | 0.72 | unverified |
| arc-rc: rc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.27 | 1.12 | 1.13 | unverified |
| arc-rc: rc_drop | 6.19 | 5.54 | 1.12 | unverified |
| arc-rc: rc_increment | 0.71 | 0.70 | 1.02 | unverified |
| bufreader: bufreader_snappy | 83.85 | 83.39 | 1.01 | verified |
| compression: brotli-compress | 595.15 | 531.78 | 1.12 | verified |
| compression: brotli-decompress | 274.32 | 260.38 | 1.05 | verified |
| css: css-parse-fb | 196.61 | 197.41 | 1.00 | unverified |
| fmt: fmt-debug-derive | 158.33 | 136.24 | 1.16 | verified |
| fmt: fmt-write-str | 337.69 | 295.08 | 1.14 | verified |
| hashmap: hashmap_find_1m | 22.64 | 23.74 | 0.95 | unverified |
| hashmap: hashmap_find_misses_1m | 4.57 | 4.20 | 1.09 | unverified |
| hashmap: hashmap_insert_1m | 43.39 | 41.27 | 1.05 | unverified |
| hashmap: hashmap_iterate_1m | 2.80 | 1.50 | 1.87 | verified |
| hashmap: hashmap_remove_1m | 31.61 | 28.91 | 1.09 | unverified |
| nbody: nbody_5k | 1,350.92 | 999.75 | 1.35 | unverified |
| nes: pinky-nes15 | 277.05 | 230.38 | 1.20 | unverified |
| parsing: nom-json | 148.76 | 163.13 | 0.91 | unverified |
| raytracer: raytracer | 709.48 | 673.85 | 1.05 | unverified |
| svg: svg-parse-1 | 471.83 | 402.11 | 1.17 | unverified |
| svg: svg-render-1 | 186.29 | 136.93 | 1.36 | verified |
| text-search: regex-capture-1 | 2.62 | 1.49 | 1.76 | verified |
| text-search: regex-search-1 | 5.89 | 3.85 | 1.53 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
