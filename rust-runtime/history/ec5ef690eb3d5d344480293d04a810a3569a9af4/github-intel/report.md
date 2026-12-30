# Compiling and running programs of well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.75× |
| Compiling at `-O3` | 2.07× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.769× | 1.755× | -0.8% |
| Compiling at `-O3` | 2.059× | 2.075× | +0.8% |
| Generated code at `-O3` | 0.980× | 1.008× | +2.9% |
| Standard library, CPU s | 32.2 | 32.3 | +0.5% |
| `-O0` compile nbody, CPU s | 0.1 | 0.1 | +11.8% |
| arc-rc arc_deref_slice, CPU ms | 0.1 | 0.2 | +52.5% |
| `-O3` compile css, CPU s | 56.5 | 45.3 | -19.7% |
| hashmap hashmap_find_1m, CPU ms | 13.0 | 14.9 | +15.0% |
| hashmap hashmap_insert_1m, CPU ms | 28.1 | 31.7 | +12.8% |
| hashmap hashmap_remove_1m, CPU ms | 21.0 | 23.7 | +13.1% |
| parsing nom-json, CPU ms | 116.2 | 101.6 | -12.5% |

52 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.19 | 0.67 | 0.4 | 0.4 |
| bufreader | 4 | 0.24 | 0.36 | 0.67 | 0.4 | 0.5 |
| compression | 12 | 2.07 | 3.51 | 0.59 | 1.9 | 3.0 |
| css | 102 | 17.83 | 41.97 | 0.42 | 10.9 | 20.7 |
| fmt | 2 | 0.11 | 0.15 | 0.71 | 0.3 | 0.3 |
| hashmap | 11 | 0.61 | 1.05 | 0.57 | 0.7 | 0.9 |
| nbody | 2 | 0.12 | 0.16 | 0.73 | 0.3 | 0.4 |
| nes | 9 | 0.48 | 0.85 | 0.56 | 0.7 | 1.0 |
| parsing | 5 | 0.60 | 1.38 | 0.43 | 0.7 | 1.4 |
| raytracer | 9 | 0.60 | 0.92 | 0.65 | 2.7 | 2.8 |
| svg | 63 | 7.69 | 17.03 | 0.45 | 4.5 | 6.0 |
| text-search | 13 | 2.51 | 5.12 | 0.49 | 1.9 | 3.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.59 | 0.45 | 0.5 | 0.9 |
| bufreader | 4 | 0.43 | 0.77 | 0.56 | 0.6 | 0.9 |
| compression | 12 | 6.38 | 15.88 | 0.40 | 5.1 | 12.1 |
| css | 102 | 45.32 | 88.94 | 0.51 | 35.4 | 59.4 |
| fmt | 2 | 0.20 | 0.37 | 0.53 | 0.4 | 0.6 |
| hashmap | 11 | 0.74 | 1.46 | 0.50 | 0.8 | 1.2 |
| nbody | 2 | 0.20 | 0.41 | 0.50 | 0.4 | 0.6 |
| nes | 9 | 0.87 | 1.68 | 0.52 | 1.0 | 1.6 |
| parsing | 5 | 1.06 | 2.65 | 0.40 | 1.0 | 2.3 |
| raytracer | 9 | 0.70 | 1.22 | 0.57 | 2.8 | 3.0 |
| svg | 63 | 19.92 | 47.89 | 0.42 | 8.0 | 14.5 |
| text-search | 13 | 7.45 | 15.97 | 0.47 | 4.3 | 7.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.05× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.16× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.90× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.01× | 0 | 1 |
| parsing | 1.42× | 0 | 1 |
| raytracer | 1.01× | 0 | 1 |
| svg | 1.03× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.89 | 5.20 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 160.96 | 158.32 | 1.02 | unverified |
| arc-rc: arc_decrement | 2.37 | 2.39 | 0.99 | unverified |
| arc-rc: arc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.20 | 0.13 | 1.54 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.96 | 8.42 | 1.06 | unverified |
| arc-rc: arc_drop | 9.80 | 9.73 | 1.01 | unverified |
| arc-rc: arc_increment | 3.31 | 3.32 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.77 | 4.83 | 0.99 | unverified |
| arc-rc: rc_alloc_slice | 159.37 | 159.66 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.19 | 1.00 | unverified |
| arc-rc: rc_deref | 0.07 | 0.13 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 0.97 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.33 | 1.20 | 1.11 | unverified |
| arc-rc: rc_drop | 4.64 | 4.51 | 1.03 | unverified |
| arc-rc: rc_increment | 0.66 | 0.66 | 1.00 | unverified |
| bufreader: bufreader_snappy | 74.96 | 74.56 | 1.01 | verified |
| compression: brotli-compress | 540.33 | 552.41 | 0.98 | verified |
| compression: brotli-decompress | 272.10 | 259.04 | 1.05 | verified |
| css: css-parse-fb | 114.35 | 132.59 | 0.86 | unverified |
| fmt: fmt-debug-derive | 131.73 | 131.78 | 1.00 | verified |
| fmt: fmt-write-str | 244.58 | 243.69 | 1.00 | verified |
| hashmap: hashmap_find_1m | 14.94 | 12.35 | 1.21 | unverified |
| hashmap: hashmap_find_misses_1m | 5.35 | 5.16 | 1.04 | unverified |
| hashmap: hashmap_insert_1m | 31.66 | 29.84 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 1.75 | 1.65 | 1.06 | verified |
| hashmap: hashmap_remove_1m | 23.73 | 20.18 | 1.18 | unverified |
| nbody: nbody_5k | 1,038.96 | 779.94 | 1.33 | unverified |
| nes: pinky-nes15 | 190.14 | 191.13 | 0.99 | unverified |
| parsing: nom-json | 101.62 | 144.76 | 0.70 | unverified |
| raytracer: raytracer | 495.91 | 498.58 | 0.99 | unverified |
| svg: svg-parse-1 | 390.37 | 399.93 | 0.98 | unverified |
| svg: svg-render-1 | 116.70 | 120.53 | 0.97 | verified |
| text-search: regex-capture-1 | 1.95 | 1.87 | 1.04 | verified |
| text-search: regex-search-1 | 4.62 | 4.02 | 1.15 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
