# Compiling and running programs of well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.77× |
| Compiling at `-O3` | 2.08× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.755× | 1.766× | +0.6% |
| Compiling at `-O3` | 2.075× | 2.079× | +0.2% |
| Generated code at `-O3` | 1.008× | 1.005× | -0.3% |
| Standard library, CPU s | 32.3 | 32.5 | +0.6% |
| arc-rc arc_increment, CPU ms | 3.3 | 3.8 | +15.8% |
| hashmap hashmap_iterate_1m, CPU ms | 1.7 | 2.0 | +15.9% |
| hashmap hashmap_remove_1m, CPU ms | 23.7 | 27.3 | +14.9% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.19 | 0.67 | 0.4 | 0.4 |
| bufreader | 4 | 0.24 | 0.37 | 0.65 | 0.4 | 0.5 |
| compression | 12 | 2.04 | 3.47 | 0.59 | 2.0 | 3.0 |
| css | 102 | 17.55 | 41.36 | 0.42 | 10.7 | 20.3 |
| fmt | 2 | 0.11 | 0.15 | 0.73 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 1.04 | 0.56 | 0.7 | 0.9 |
| nbody | 2 | 0.11 | 0.16 | 0.67 | 0.3 | 0.3 |
| nes | 9 | 0.48 | 0.81 | 0.59 | 0.7 | 0.9 |
| parsing | 5 | 0.57 | 1.35 | 0.42 | 0.7 | 1.4 |
| raytracer | 9 | 0.58 | 0.88 | 0.67 | 2.7 | 2.8 |
| svg | 63 | 7.37 | 16.43 | 0.45 | 4.4 | 5.9 |
| text-search | 13 | 2.43 | 4.88 | 0.50 | 1.8 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.25 | 0.58 | 0.44 | 0.5 | 0.8 |
| bufreader | 4 | 0.43 | 0.75 | 0.57 | 0.6 | 0.9 |
| compression | 12 | 6.25 | 15.47 | 0.40 | 5.0 | 11.8 |
| css | 102 | 44.79 | 87.25 | 0.51 | 34.9 | 58.5 |
| fmt | 2 | 0.20 | 0.37 | 0.53 | 0.4 | 0.6 |
| hashmap | 11 | 0.73 | 1.46 | 0.50 | 0.8 | 1.2 |
| nbody | 2 | 0.20 | 0.41 | 0.49 | 0.4 | 0.6 |
| nes | 9 | 0.86 | 1.72 | 0.50 | 1.0 | 1.6 |
| parsing | 5 | 1.09 | 2.65 | 0.41 | 1.1 | 2.3 |
| raytracer | 9 | 0.71 | 1.25 | 0.56 | 2.8 | 3.0 |
| svg | 63 | 20.13 | 48.37 | 0.42 | 8.1 | 14.9 |
| text-search | 13 | 7.76 | 16.55 | 0.47 | 4.2 | 7.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.90× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.00× | 0 | 1 |
| parsing | 1.42× | 0 | 1 |
| raytracer | 1.01× | 0 | 1 |
| svg | 1.02× | 1 | 1 |
| text-search | 0.90× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.53 | 4.91 | 0.92 | unverified |
| arc-rc: arc_alloc_slice | 152.17 | 152.08 | 1.00 | unverified |
| arc-rc: arc_decrement | 2.37 | 2.38 | 1.00 | unverified |
| arc-rc: arc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.19 | 0.13 | 1.50 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.91 | 8.40 | 1.06 | unverified |
| arc-rc: arc_drop | 9.73 | 9.74 | 1.00 | unverified |
| arc-rc: arc_increment | 3.84 | 3.29 | 1.17 | unverified |
| arc-rc: rc_alloc | 4.63 | 4.86 | 0.95 | unverified |
| arc-rc: rc_alloc_slice | 151.61 | 151.74 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.19 | 1.00 | unverified |
| arc-rc: rc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.33 | 1.20 | 1.10 | unverified |
| arc-rc: rc_drop | 4.46 | 4.46 | 1.00 | unverified |
| arc-rc: rc_increment | 0.66 | 0.71 | 0.92 | unverified |
| bufreader: bufreader_snappy | 73.94 | 72.94 | 1.01 | verified |
| compression: brotli-compress | 519.09 | 524.32 | 0.99 | verified |
| compression: brotli-decompress | 270.65 | 256.50 | 1.06 | verified |
| css: css-parse-fb | 114.99 | 134.17 | 0.86 | unverified |
| fmt: fmt-debug-derive | 130.75 | 130.75 | 1.00 | verified |
| fmt: fmt-write-str | 245.68 | 244.32 | 1.01 | verified |
| hashmap: hashmap_find_1m | 15.62 | 12.88 | 1.21 | unverified |
| hashmap: hashmap_find_misses_1m | 5.08 | 5.07 | 1.00 | unverified |
| hashmap: hashmap_insert_1m | 31.83 | 30.88 | 1.03 | unverified |
| hashmap: hashmap_iterate_1m | 2.02 | 1.80 | 1.13 | verified |
| hashmap: hashmap_remove_1m | 27.25 | 22.62 | 1.20 | unverified |
| nbody: nbody_5k | 1,040.33 | 780.86 | 1.33 | unverified |
| nes: pinky-nes15 | 190.18 | 191.07 | 1.00 | unverified |
| parsing: nom-json | 102.29 | 144.97 | 0.71 | unverified |
| raytracer: raytracer | 493.80 | 498.45 | 0.99 | unverified |
| svg: svg-parse-1 | 393.74 | 400.04 | 0.98 | unverified |
| svg: svg-render-1 | 118.34 | 121.32 | 0.98 | verified |
| text-search: regex-capture-1 | 1.92 | 1.84 | 1.05 | verified |
| text-search: regex-search-1 | 4.67 | 4.00 | 1.17 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
