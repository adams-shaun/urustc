# Compiling and running programs of well-known crates

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.77× |
| Compiling at `-O3` | 2.18× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `d0c3ed3a7` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.775× | 1.769× | -0.3% |
| Compiling at `-O3` | 2.184× | 2.176× | -0.3% |
| Generated code at `-O3` | 0.873× | 0.975× | +11.7% |
| Standard library, CPU s | 32.6 | 31.0 | -5.0% |
| arc-rc arc_decrement, CPU ms | 3.3 | 2.4 | -27.7% |
| arc-rc arc_deref, CPU ms | 0.1 | 0.1 | -41.5% |
| arc-rc rc_alloc, CPU ms | 4.9 | 4.4 | -10.3% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.2 | -37.5% |
| arc-rc rc_deref, CPU ms | 0.1 | 0.1 | -39.9% |
| arc-rc rc_downgrade_upgrade, CPU ms | 1.6 | 1.3 | -15.3% |
| hashmap hashmap_iterate_1m, CPU ms | 2.7 | 1.6 | -40.4% |
| hashmap hashmap_remove_1m, CPU ms | 24.7 | 20.3 | -17.7% |
| nes pinky-nes15, CPU ms | 279.0 | 204.7 | -26.6% |
| svg svg-parse-1, CPU ms | 455.0 | 385.3 | -15.3% |
| svg svg-render-1, CPU ms | 157.2 | 116.0 | -26.2% |
| text-search regex-capture-1, CPU ms | 2.7 | 2.0 | -27.4% |
| text-search regex-search-1, CPU ms | 6.1 | 4.7 | -22.9% |

46 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.18 | 0.67 | 0.4 | 0.4 |
| bufreader | 4 | 0.23 | 0.34 | 0.68 | 0.4 | 0.5 |
| compression | 12 | 2.03 | 3.34 | 0.61 | 1.9 | 2.9 |
| css | 102 | 16.59 | 39.43 | 0.42 | 10.3 | 19.3 |
| fmt | 2 | 0.10 | 0.14 | 0.70 | 0.3 | 0.3 |
| hashmap | 11 | 0.54 | 0.96 | 0.56 | 0.7 | 0.9 |
| nbody | 2 | 0.10 | 0.15 | 0.64 | 0.3 | 0.3 |
| nes | 9 | 0.44 | 0.77 | 0.57 | 0.7 | 0.9 |
| parsing | 5 | 0.55 | 1.27 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.56 | 0.84 | 0.66 | 2.6 | 2.7 |
| svg | 63 | 6.98 | 15.70 | 0.44 | 4.2 | 5.5 |
| text-search | 13 | 2.33 | 4.63 | 0.50 | 1.8 | 2.7 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.23 | 0.56 | 0.42 | 0.5 | 0.8 |
| bufreader | 4 | 0.39 | 0.73 | 0.53 | 0.6 | 0.9 |
| compression | 12 | 5.88 | 15.04 | 0.39 | 4.8 | 11.5 |
| css | 102 | 40.88 | 85.63 | 0.48 | 31.7 | 57.5 |
| fmt | 2 | 0.18 | 0.36 | 0.49 | 0.4 | 0.5 |
| hashmap | 11 | 0.69 | 1.41 | 0.49 | 0.8 | 1.2 |
| nbody | 2 | 0.19 | 0.41 | 0.47 | 0.4 | 0.6 |
| nes | 9 | 0.80 | 1.62 | 0.49 | 0.9 | 1.5 |
| parsing | 5 | 0.99 | 2.58 | 0.38 | 1.0 | 2.2 |
| raytracer | 9 | 0.66 | 1.17 | 0.56 | 2.7 | 2.9 |
| svg | 63 | 19.09 | 47.07 | 0.41 | 7.8 | 14.3 |
| text-search | 13 | 6.93 | 15.83 | 0.44 | 4.0 | 7.6 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.09× | 0 | 16 |
| bufreader | 0.98× | 1 | 0 |
| compression | 0.95× | 2 | 0 |
| css | 1.08× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.94× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.93× | 0 | 1 |
| parsing | 1.24× | 0 | 1 |
| raytracer | 0.97× | 0 | 1 |
| svg | 1.02× | 1 | 1 |
| text-search | 0.88× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.68 | 4.96 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 149.74 | 146.91 | 1.02 | unverified |
| arc-rc: arc_decrement | 2.37 | 2.37 | 1.00 | unverified |
| arc-rc: arc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.91 | 8.39 | 1.06 | unverified |
| arc-rc: arc_drop | 9.73 | 9.70 | 1.00 | unverified |
| arc-rc: arc_increment | 3.29 | 3.29 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.40 | 4.84 | 0.91 | unverified |
| arc-rc: rc_alloc_slice | 149.94 | 147.32 | 1.02 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.19 | 1.00 | unverified |
| arc-rc: rc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.33 | 1.20 | 1.11 | unverified |
| arc-rc: rc_drop | 4.42 | 4.42 | 1.00 | unverified |
| arc-rc: rc_increment | 0.59 | 0.66 | 0.90 | unverified |
| bufreader: bufreader_snappy | 70.49 | 68.83 | 1.02 | verified |
| compression: brotli-compress | 511.08 | 507.78 | 1.01 | verified |
| compression: brotli-decompress | 277.98 | 251.33 | 1.11 | verified |
| css: css-parse-fb | 122.89 | 132.38 | 0.93 | unverified |
| fmt: fmt-debug-derive | 139.18 | 132.12 | 1.05 | verified |
| fmt: fmt-write-str | 251.55 | 243.30 | 1.03 | verified |
| hashmap: hashmap_find_1m | 12.72 | 11.40 | 1.12 | unverified |
| hashmap: hashmap_find_misses_1m | 5.09 | 5.13 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 27.06 | 25.59 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 1.59 | 1.51 | 1.05 | verified |
| hashmap: hashmap_remove_1m | 20.33 | 18.06 | 1.13 | unverified |
| nbody: nbody_5k | 1,038.63 | 778.46 | 1.33 | unverified |
| nes: pinky-nes15 | 204.73 | 190.62 | 1.07 | unverified |
| parsing: nom-json | 115.89 | 143.96 | 0.81 | unverified |
| raytracer: raytracer | 515.95 | 501.35 | 1.03 | unverified |
| svg: svg-parse-1 | 385.26 | 391.57 | 0.98 | unverified |
| svg: svg-render-1 | 115.99 | 117.73 | 0.99 | verified |
| text-search: regex-capture-1 | 2.00 | 1.81 | 1.10 | verified |
| text-search: regex-search-1 | 4.70 | 4.00 | 1.17 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
