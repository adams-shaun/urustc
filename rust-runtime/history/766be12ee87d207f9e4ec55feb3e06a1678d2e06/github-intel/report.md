# Compiling and running programs of well-known crates

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.71× |
| Compiling at `-O3` | 2.06× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `85cf16510` on Intel(R) Xeon(R) 6973P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.794× | 1.712× | -4.6% |
| Compiling at `-O3` | 2.130× | 2.055× | -3.5% |
| Generated code at `-O3` | 0.876× | 1.014× | +15.8% |
| Standard library, CPU s | 33.0 | 31.6 | -4.3% |
| `-O0` compile nbody, CPU s | 0.1 | 0.1 | +11.5% |
| arc-rc arc_decrement, CPU ms | 3.1 | 2.2 | -29.6% |
| arc-rc arc_deref, CPU ms | 0.1 | 0.1 | -41.3% |
| arc-rc arc_deref_slice, CPU ms | 0.1 | 0.2 | +48.4% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.2 | -41.5% |
| arc-rc rc_deref, CPU ms | 0.1 | 0.1 | -41.4% |
| arc-rc rc_downgrade_upgrade, CPU ms | 1.5 | 1.2 | -17.2% |
| arc-rc rc_increment, CPU ms | 0.6 | 0.6 | +10.1% |
| bufreader bufreader_snappy, CPU ms | 77.2 | 65.1 | -15.7% |
| compression brotli-compress, CPU ms | 551.5 | 465.7 | -15.6% |
| css css-parse-fb, CPU ms | 154.1 | 133.7 | -13.3% |
| fmt fmt-debug-derive, CPU ms | 147.3 | 129.8 | -11.9% |
| fmt fmt-write-str, CPU ms | 260.4 | 231.5 | -11.1% |
| hashmap hashmap_insert_1m, CPU ms | 36.9 | 27.5 | -25.4% |
| hashmap hashmap_iterate_1m, CPU ms | 2.8 | 1.6 | -41.5% |
| hashmap hashmap_remove_1m, CPU ms | 25.5 | 20.9 | -18.1% |
| nes pinky-nes15, CPU ms | 265.9 | 175.5 | -34.0% |
| parsing nom-json, CPU ms | 126.5 | 99.9 | -21.1% |
| raytracer raytracer, CPU ms | 541.6 | 466.0 | -14.0% |
| svg svg-parse-1, CPU ms | 449.2 | 370.4 | -17.5% |
| svg svg-render-1, CPU ms | 150.1 | 107.4 | -28.4% |
| text-search regex-capture-1, CPU ms | 2.6 | 1.8 | -31.6% |
| text-search regex-search-1, CPU ms | 5.7 | 4.3 | -25.9% |

36 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.18 | 0.68 | 0.3 | 0.4 |
| bufreader | 4 | 0.24 | 0.34 | 0.70 | 0.4 | 0.5 |
| compression | 12 | 1.93 | 3.28 | 0.59 | 1.8 | 2.8 |
| css | 102 | 16.87 | 39.30 | 0.43 | 10.2 | 19.0 |
| fmt | 2 | 0.12 | 0.15 | 0.78 | 0.3 | 0.3 |
| hashmap | 11 | 0.63 | 1.08 | 0.59 | 0.7 | 1.0 |
| nbody | 2 | 0.12 | 0.17 | 0.71 | 0.3 | 0.4 |
| nes | 9 | 0.47 | 0.77 | 0.61 | 0.7 | 0.9 |
| parsing | 5 | 0.53 | 1.26 | 0.43 | 0.6 | 1.3 |
| raytracer | 9 | 0.58 | 0.84 | 0.69 | 2.5 | 2.5 |
| svg | 63 | 7.25 | 15.80 | 0.46 | 4.2 | 5.5 |
| text-search | 13 | 2.28 | 4.61 | 0.49 | 1.7 | 2.7 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.25 | 0.54 | 0.47 | 0.5 | 0.8 |
| bufreader | 4 | 0.41 | 0.71 | 0.57 | 0.6 | 0.8 |
| compression | 12 | 5.83 | 14.61 | 0.40 | 4.7 | 11.2 |
| css | 102 | 42.39 | 83.51 | 0.51 | 33.1 | 55.7 |
| fmt | 2 | 0.18 | 0.34 | 0.52 | 0.3 | 0.5 |
| hashmap | 11 | 0.72 | 1.38 | 0.52 | 0.8 | 1.2 |
| nbody | 2 | 0.19 | 0.38 | 0.49 | 0.4 | 0.6 |
| nes | 9 | 0.81 | 1.56 | 0.52 | 0.9 | 1.5 |
| parsing | 5 | 1.00 | 2.48 | 0.40 | 1.0 | 2.1 |
| raytracer | 9 | 0.71 | 1.26 | 0.56 | 2.8 | 2.9 |
| svg | 63 | 19.24 | 45.85 | 0.42 | 7.8 | 14.1 |
| text-search | 13 | 7.60 | 15.38 | 0.49 | 4.0 | 7.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.13× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.91× | 1 | 4 |
| nbody | 0.73× | 0 | 1 |
| nes | 1.01× | 0 | 1 |
| parsing | 1.41× | 0 | 1 |
| raytracer | 1.00× | 0 | 1 |
| svg | 1.11× | 1 | 1 |
| text-search | 0.96× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.35 | 4.49 | 0.97 | unverified |
| arc-rc: arc_alloc_slice | 160.16 | 160.43 | 1.00 | unverified |
| arc-rc: arc_decrement | 2.18 | 2.19 | 1.00 | unverified |
| arc-rc: arc_deref | 0.06 | 0.12 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.18 | 0.12 | 1.52 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.24 | 7.76 | 1.06 | unverified |
| arc-rc: arc_drop | 8.96 | 8.96 | 1.00 | unverified |
| arc-rc: arc_increment | 3.04 | 3.04 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.38 | 4.50 | 0.97 | unverified |
| arc-rc: rc_alloc_slice | 160.85 | 160.99 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.18 | 0.18 | 0.99 | unverified |
| arc-rc: rc_deref | 0.06 | 0.12 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.23 | 1.12 | 1.10 | unverified |
| arc-rc: rc_drop | 4.34 | 4.34 | 1.00 | unverified |
| arc-rc: rc_increment | 0.61 | 0.60 | 1.02 | unverified |
| bufreader: bufreader_snappy | 65.09 | 65.82 | 0.99 | verified |
| compression: brotli-compress | 465.70 | 473.85 | 0.98 | verified |
| compression: brotli-decompress | 265.69 | 252.67 | 1.05 | verified |
| css: css-parse-fb | 133.68 | 150.61 | 0.89 | unverified |
| fmt: fmt-debug-derive | 129.75 | 127.66 | 1.02 | verified |
| fmt: fmt-write-str | 231.48 | 233.58 | 0.99 | verified |
| hashmap: hashmap_find_1m | 13.17 | 11.39 | 1.16 | unverified |
| hashmap: hashmap_find_misses_1m | 4.94 | 4.73 | 1.05 | unverified |
| hashmap: hashmap_insert_1m | 27.50 | 25.84 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 1.65 | 1.58 | 1.04 | verified |
| hashmap: hashmap_remove_1m | 20.90 | 17.98 | 1.16 | unverified |
| nbody: nbody_5k | 995.16 | 721.67 | 1.38 | unverified |
| nes: pinky-nes15 | 175.53 | 176.70 | 0.99 | unverified |
| parsing: nom-json | 99.88 | 140.39 | 0.71 | unverified |
| raytracer: raytracer | 465.98 | 464.70 | 1.00 | unverified |
| svg: svg-parse-1 | 370.38 | 389.67 | 0.95 | unverified |
| svg: svg-render-1 | 107.44 | 126.57 | 0.85 | verified |
| text-search: regex-capture-1 | 1.75 | 1.86 | 0.94 | verified |
| text-search: regex-search-1 | 4.26 | 3.74 | 1.14 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
