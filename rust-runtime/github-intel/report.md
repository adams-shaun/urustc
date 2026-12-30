# Compiling and running programs of well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.77× |
| Compiling at `-O3` | 2.09× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.766× | 1.773× | +0.4% |
| Compiling at `-O3` | 2.079× | 2.085× | +0.3% |
| Generated code at `-O3` | 1.005× | 1.009× | +0.4% |
| Standard library, CPU s | 32.5 | 32.0 | -1.6% |
| arc-rc arc_increment, CPU ms | 3.8 | 3.3 | -13.1% |
| hashmap hashmap_find_1m, CPU ms | 15.6 | 13.1 | -16.1% |
| hashmap hashmap_insert_1m, CPU ms | 31.8 | 26.8 | -15.9% |
| hashmap hashmap_iterate_1m, CPU ms | 2.0 | 1.6 | -19.4% |
| hashmap hashmap_remove_1m, CPU ms | 27.3 | 20.5 | -24.8% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.18 | 0.64 | 0.4 | 0.4 |
| bufreader | 4 | 0.23 | 0.35 | 0.65 | 0.4 | 0.5 |
| compression | 12 | 2.07 | 3.48 | 0.60 | 2.0 | 3.0 |
| css | 102 | 17.41 | 41.32 | 0.42 | 10.7 | 20.3 |
| fmt | 2 | 0.10 | 0.15 | 0.70 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 1.02 | 0.57 | 0.7 | 0.9 |
| nbody | 2 | 0.11 | 0.16 | 0.71 | 0.3 | 0.3 |
| nes | 9 | 0.44 | 0.81 | 0.55 | 0.7 | 0.9 |
| parsing | 5 | 0.57 | 1.34 | 0.43 | 0.7 | 1.4 |
| raytracer | 9 | 0.57 | 0.88 | 0.65 | 2.7 | 2.7 |
| svg | 63 | 7.37 | 16.15 | 0.46 | 4.4 | 5.7 |
| text-search | 13 | 2.47 | 4.85 | 0.51 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.57 | 0.46 | 0.5 | 0.8 |
| bufreader | 4 | 0.42 | 0.75 | 0.57 | 0.6 | 0.9 |
| compression | 12 | 6.21 | 15.44 | 0.40 | 5.0 | 11.7 |
| css | 102 | 43.59 | 87.21 | 0.50 | 34.1 | 58.5 |
| fmt | 2 | 0.19 | 0.36 | 0.52 | 0.4 | 0.5 |
| hashmap | 11 | 0.73 | 1.42 | 0.51 | 0.8 | 1.2 |
| nbody | 2 | 0.19 | 0.40 | 0.48 | 0.4 | 0.6 |
| nes | 9 | 0.84 | 1.65 | 0.51 | 1.0 | 1.6 |
| parsing | 5 | 1.04 | 2.60 | 0.40 | 1.0 | 2.2 |
| raytracer | 9 | 0.67 | 1.18 | 0.57 | 2.7 | 2.9 |
| svg | 63 | 19.52 | 46.97 | 0.42 | 7.9 | 14.6 |
| text-search | 13 | 7.45 | 16.04 | 0.46 | 4.1 | 7.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.05× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.93× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.01× | 0 | 1 |
| parsing | 1.43× | 0 | 1 |
| raytracer | 1.00× | 0 | 1 |
| svg | 1.02× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.66 | 4.94 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 153.43 | 152.82 | 1.00 | unverified |
| arc-rc: arc_decrement | 2.38 | 2.38 | 1.00 | unverified |
| arc-rc: arc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.20 | 0.13 | 1.54 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.99 | 8.45 | 1.06 | unverified |
| arc-rc: arc_drop | 9.81 | 9.77 | 1.00 | unverified |
| arc-rc: arc_increment | 3.34 | 3.32 | 1.01 | unverified |
| arc-rc: rc_alloc | 4.74 | 4.90 | 0.97 | unverified |
| arc-rc: rc_alloc_slice | 153.52 | 154.40 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.20 | 0.19 | 1.01 | unverified |
| arc-rc: rc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.34 | 1.21 | 1.11 | unverified |
| arc-rc: rc_drop | 4.53 | 4.48 | 1.01 | unverified |
| arc-rc: rc_increment | 0.67 | 0.66 | 1.00 | unverified |
| bufreader: bufreader_snappy | 73.62 | 74.06 | 0.99 | verified |
| compression: brotli-compress | 516.29 | 524.04 | 0.99 | verified |
| compression: brotli-decompress | 270.96 | 256.79 | 1.06 | verified |
| css: css-parse-fb | 113.52 | 132.42 | 0.86 | unverified |
| fmt: fmt-debug-derive | 131.62 | 130.64 | 1.01 | verified |
| fmt: fmt-write-str | 244.71 | 244.83 | 1.00 | verified |
| hashmap: hashmap_find_1m | 13.11 | 11.25 | 1.17 | unverified |
| hashmap: hashmap_find_misses_1m | 4.94 | 4.91 | 1.01 | unverified |
| hashmap: hashmap_insert_1m | 26.76 | 25.52 | 1.05 | unverified |
| hashmap: hashmap_iterate_1m | 1.63 | 1.56 | 1.05 | verified |
| hashmap: hashmap_remove_1m | 20.49 | 17.84 | 1.15 | unverified |
| nbody: nbody_5k | 1,040.49 | 782.95 | 1.33 | unverified |
| nes: pinky-nes15 | 190.73 | 192.12 | 0.99 | unverified |
| parsing: nom-json | 101.21 | 144.69 | 0.70 | unverified |
| raytracer: raytracer | 502.26 | 501.34 | 1.00 | unverified |
| svg: svg-parse-1 | 386.13 | 390.84 | 0.99 | unverified |
| svg: svg-render-1 | 116.39 | 119.21 | 0.98 | verified |
| text-search: regex-capture-1 | 1.89 | 1.80 | 1.05 | verified |
| text-search: regex-search-1 | 4.60 | 3.97 | 1.16 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385) · [Results](results.json)
