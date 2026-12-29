# Compiling and running programs of well-known crates

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.77× |
| Compiling at `-O3` | 2.18× |
| Generated code at `-O3` | 0.87× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0eaa909ab` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.737× | 1.775× | +2.1% |
| Compiling at `-O3` | 2.181× | 2.184× | +0.1% |
| Generated code at `-O3` | 0.874× | 0.873× | -0.1% |
| Standard library, CPU s | 31.8 | 32.6 | +2.5% |
| arc-rc arc_increment, CPU ms | 4.3 | 3.3 | -24.5% |
| hashmap hashmap_insert_1m, CPU ms | 32.3 | 26.9 | -16.6% |
| hashmap hashmap_remove_1m, CPU ms | 27.9 | 24.7 | -11.4% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.19 | 0.64 | 0.4 | 0.4 |
| bufreader | 4 | 0.25 | 0.35 | 0.72 | 0.4 | 0.5 |
| compression | 12 | 2.04 | 3.47 | 0.59 | 2.0 | 3.0 |
| css | 102 | 17.40 | 41.77 | 0.42 | 10.8 | 20.4 |
| fmt | 2 | 0.11 | 0.15 | 0.73 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 1.03 | 0.57 | 0.7 | 0.9 |
| nbody | 2 | 0.11 | 0.16 | 0.68 | 0.3 | 0.3 |
| nes | 9 | 0.43 | 0.80 | 0.54 | 0.7 | 0.9 |
| parsing | 5 | 0.56 | 1.29 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.54 | 0.89 | 0.61 | 2.7 | 2.7 |
| svg | 63 | 7.13 | 15.93 | 0.45 | 4.3 | 5.7 |
| text-search | 13 | 2.44 | 4.78 | 0.51 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.58 | 0.42 | 0.5 | 0.8 |
| bufreader | 4 | 0.41 | 0.76 | 0.54 | 0.6 | 0.9 |
| compression | 12 | 5.91 | 15.26 | 0.39 | 4.8 | 11.6 |
| css | 102 | 39.56 | 86.41 | 0.46 | 30.4 | 57.9 |
| fmt | 2 | 0.19 | 0.36 | 0.52 | 0.4 | 0.5 |
| hashmap | 11 | 0.70 | 1.42 | 0.49 | 0.8 | 1.2 |
| nbody | 2 | 0.18 | 0.40 | 0.45 | 0.4 | 0.6 |
| nes | 9 | 0.79 | 1.62 | 0.48 | 0.9 | 1.5 |
| parsing | 5 | 1.01 | 2.56 | 0.40 | 1.0 | 2.2 |
| raytracer | 9 | 0.64 | 1.17 | 0.55 | 2.7 | 2.9 |
| svg | 63 | 19.02 | 47.34 | 0.40 | 7.7 | 14.3 |
| text-search | 13 | 7.04 | 16.21 | 0.43 | 4.1 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.95× | 0 | 16 |
| bufreader | 0.94× | 1 | 0 |
| compression | 0.94× | 2 | 0 |
| css | 1.04× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
| hashmap | 0.83× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.68× | 0 | 1 |
| parsing | 1.19× | 0 | 1 |
| raytracer | 0.89× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.67× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.02 | 4.88 | 1.03 | unverified |
| arc-rc: arc_alloc_slice | 152.34 | 152.62 | 1.00 | unverified |
| arc-rc: arc_decrement | 3.27 | 2.38 | 1.38 | unverified |
| arc-rc: arc_deref | 0.11 | 0.13 | 0.86 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 0.99 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.89 | 8.42 | 1.06 | unverified |
| arc-rc: arc_drop | 9.74 | 9.72 | 1.00 | unverified |
| arc-rc: arc_increment | 3.28 | 3.29 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.91 | 4.82 | 1.02 | unverified |
| arc-rc: rc_alloc_slice | 153.84 | 151.91 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.31 | 0.19 | 1.65 | unverified |
| arc-rc: rc_deref | 0.11 | 0.13 | 0.82 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.01 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.57 | 1.21 | 1.30 | unverified |
| arc-rc: rc_drop | 4.61 | 4.43 | 1.04 | unverified |
| arc-rc: rc_increment | 0.66 | 0.65 | 1.01 | unverified |
| bufreader: bufreader_snappy | 77.64 | 72.66 | 1.07 | verified |
| compression: brotli-compress | 566.86 | 513.72 | 1.10 | verified |
| compression: brotli-decompress | 259.72 | 251.12 | 1.03 | verified |
| css: css-parse-fb | 127.55 | 132.45 | 0.96 | unverified |
| fmt: fmt-debug-derive | 135.51 | 129.98 | 1.04 | verified |
| fmt: fmt-write-str | 265.05 | 243.54 | 1.09 | verified |
| hashmap: hashmap_find_1m | 14.01 | 12.23 | 1.15 | unverified |
| hashmap: hashmap_find_misses_1m | 5.36 | 5.24 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 26.94 | 26.74 | 1.01 | unverified |
| hashmap: hashmap_iterate_1m | 2.67 | 1.58 | 1.69 | verified |
| hashmap: hashmap_remove_1m | 24.71 | 19.31 | 1.28 | unverified |
| nbody: nbody_5k | 1,037.14 | 778.28 | 1.33 | unverified |
| nes: pinky-nes15 | 278.99 | 190.49 | 1.46 | unverified |
| parsing: nom-json | 120.68 | 143.63 | 0.84 | unverified |
| raytracer: raytracer | 563.14 | 501.57 | 1.12 | unverified |
| svg: svg-parse-1 | 455.04 | 393.34 | 1.16 | unverified |
| svg: svg-render-1 | 157.21 | 119.17 | 1.32 | verified |
| text-search: regex-capture-1 | 2.75 | 1.85 | 1.48 | verified |
| text-search: regex-search-1 | 6.09 | 3.99 | 1.53 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
