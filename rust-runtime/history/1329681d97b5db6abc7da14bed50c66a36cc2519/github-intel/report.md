# Compiling and running programs of well-known crates

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.77× |
| Compiling at `-O3` | 2.06× |
| Generated code at `-O3` | 0.98× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.769× | 1.769× | +0.0% |
| Compiling at `-O3` | 2.176× | 2.059× | -5.4% |
| Generated code at `-O3` | 0.975× | 0.980× | +0.5% |
| Standard library, CPU s | 31.0 | 32.2 | +3.9% |
| `-O3` compile arc-rc, CPU s | 0.2 | 0.3 | +13.0% |
| `-O3` compile bufreader, CPU s | 0.4 | 0.4 | +10.4% |
| `-O3` compile css, CPU s | 40.9 | 56.5 | +38.2% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.19 | 0.67 | 0.4 | 0.4 |
| bufreader | 4 | 0.23 | 0.35 | 0.67 | 0.4 | 0.5 |
| compression | 12 | 1.97 | 3.39 | 0.58 | 1.9 | 2.9 |
| css | 102 | 16.87 | 39.78 | 0.42 | 10.3 | 19.5 |
| fmt | 2 | 0.10 | 0.14 | 0.70 | 0.3 | 0.3 |
| hashmap | 11 | 0.56 | 1.00 | 0.56 | 0.7 | 0.9 |
| nbody | 2 | 0.11 | 0.15 | 0.69 | 0.3 | 0.3 |
| nes | 9 | 0.45 | 0.80 | 0.57 | 0.7 | 0.9 |
| parsing | 5 | 0.56 | 1.30 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.56 | 0.86 | 0.66 | 2.6 | 2.7 |
| svg | 63 | 7.12 | 15.97 | 0.45 | 4.2 | 5.7 |
| text-search | 13 | 2.37 | 4.76 | 0.50 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.27 | 0.58 | 0.46 | 0.5 | 0.8 |
| bufreader | 4 | 0.43 | 0.76 | 0.56 | 0.6 | 0.9 |
| compression | 12 | 6.01 | 15.34 | 0.39 | 4.9 | 11.6 |
| css | 102 | 56.47 | 86.03 | 0.66 | 47.0 | 57.8 |
| fmt | 2 | 0.19 | 0.36 | 0.53 | 0.4 | 0.5 |
| hashmap | 11 | 0.70 | 1.43 | 0.49 | 0.8 | 1.2 |
| nbody | 2 | 0.19 | 0.40 | 0.48 | 0.4 | 0.6 |
| nes | 9 | 0.82 | 1.65 | 0.50 | 0.9 | 1.5 |
| parsing | 5 | 1.01 | 2.57 | 0.39 | 1.0 | 2.2 |
| raytracer | 9 | 0.67 | 1.16 | 0.58 | 2.7 | 2.9 |
| svg | 63 | 19.54 | 47.36 | 0.41 | 7.8 | 14.5 |
| text-search | 13 | 7.18 | 15.82 | 0.45 | 4.1 | 7.6 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.08× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.07× | 0 | 1 |
| fmt | 0.95× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.94× | 0 | 1 |
| parsing | 1.24× | 0 | 1 |
| raytracer | 0.96× | 0 | 1 |
| svg | 1.02× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.59 | 4.93 | 0.93 | unverified |
| arc-rc: arc_alloc_slice | 154.11 | 150.06 | 1.03 | unverified |
| arc-rc: arc_decrement | 2.40 | 2.39 | 1.00 | unverified |
| arc-rc: arc_deref | 0.07 | 0.13 | 0.51 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.95 | 8.45 | 1.06 | unverified |
| arc-rc: arc_drop | 9.79 | 9.81 | 1.00 | unverified |
| arc-rc: arc_increment | 3.32 | 3.32 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.48 | 4.88 | 0.92 | unverified |
| arc-rc: rc_alloc_slice | 152.77 | 150.92 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.19 | 1.03 | unverified |
| arc-rc: rc_deref | 0.06 | 0.13 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 0.99 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.33 | 1.21 | 1.10 | unverified |
| arc-rc: rc_drop | 4.52 | 4.45 | 1.02 | unverified |
| arc-rc: rc_increment | 0.65 | 0.59 | 1.09 | unverified |
| bufreader: bufreader_snappy | 72.40 | 71.35 | 1.01 | verified |
| compression: brotli-compress | 512.65 | 516.17 | 0.99 | verified |
| compression: brotli-decompress | 259.26 | 251.75 | 1.03 | verified |
| css: css-parse-fb | 124.42 | 132.94 | 0.94 | unverified |
| fmt: fmt-debug-derive | 138.81 | 130.66 | 1.06 | verified |
| fmt: fmt-write-str | 251.71 | 241.47 | 1.04 | verified |
| hashmap: hashmap_find_1m | 13.00 | 11.83 | 1.10 | unverified |
| hashmap: hashmap_find_misses_1m | 4.95 | 4.96 | 1.00 | unverified |
| hashmap: hashmap_insert_1m | 28.06 | 27.22 | 1.03 | unverified |
| hashmap: hashmap_iterate_1m | 1.70 | 1.63 | 1.04 | verified |
| hashmap: hashmap_remove_1m | 20.98 | 18.68 | 1.12 | unverified |
| nbody: nbody_5k | 1,038.01 | 779.28 | 1.33 | unverified |
| nes: pinky-nes15 | 204.02 | 191.30 | 1.07 | unverified |
| parsing: nom-json | 116.19 | 144.17 | 0.81 | unverified |
| raytracer: raytracer | 519.17 | 498.22 | 1.04 | unverified |
| svg: svg-parse-1 | 387.32 | 400.09 | 0.97 | unverified |
| svg: svg-render-1 | 118.29 | 118.95 | 0.99 | verified |
| text-search: regex-capture-1 | 1.90 | 1.80 | 1.06 | verified |
| text-search: regex-search-1 | 4.63 | 4.06 | 1.14 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
