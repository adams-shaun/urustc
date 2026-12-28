# Compiling and running programs of well-known crates

Measured compiler: urustc at `0eaa909ab`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.74× |
| Compiling at `-O3` | 2.18× |
| Generated code at `-O3` | 0.87× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.18 | 0.70 | 0.4 | 0.4 |
| bufreader | 4 | 0.25 | 0.35 | 0.73 | 0.4 | 0.5 |
| compression | 12 | 2.08 | 3.38 | 0.62 | 2.0 | 2.9 |
| css | 102 | 17.31 | 41.26 | 0.42 | 10.6 | 20.2 |
| fmt | 2 | 0.11 | 0.15 | 0.73 | 0.3 | 0.3 |
| hashmap | 11 | 0.56 | 1.02 | 0.55 | 0.7 | 0.9 |
| nbody | 2 | 0.11 | 0.16 | 0.71 | 0.3 | 0.3 |
| nes | 9 | 0.46 | 0.81 | 0.57 | 0.7 | 0.9 |
| parsing | 5 | 0.57 | 1.35 | 0.42 | 0.7 | 1.3 |
| raytracer | 9 | 0.57 | 0.87 | 0.66 | 2.7 | 2.7 |
| svg | 63 | 7.16 | 15.79 | 0.45 | 4.4 | 5.7 |
| text-search | 13 | 2.38 | 4.80 | 0.49 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.57 | 0.45 | 0.5 | 0.8 |
| bufreader | 4 | 0.41 | 0.76 | 0.54 | 0.6 | 0.9 |
| compression | 12 | 5.79 | 15.45 | 0.37 | 4.7 | 11.7 |
| css | 102 | 39.77 | 87.86 | 0.45 | 30.4 | 59.0 |
| fmt | 2 | 0.18 | 0.37 | 0.48 | 0.4 | 0.6 |
| hashmap | 11 | 0.74 | 1.48 | 0.50 | 0.8 | 1.3 |
| nbody | 2 | 0.19 | 0.41 | 0.46 | 0.4 | 0.6 |
| nes | 9 | 0.84 | 1.69 | 0.50 | 1.0 | 1.6 |
| parsing | 5 | 1.04 | 2.67 | 0.39 | 1.0 | 2.3 |
| raytracer | 9 | 0.67 | 1.23 | 0.55 | 2.8 | 3.0 |
| svg | 63 | 19.56 | 48.29 | 0.40 | 7.9 | 14.8 |
| text-search | 13 | 7.31 | 16.53 | 0.44 | 4.1 | 8.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.93× | 0 | 16 |
| bufreader | 0.94× | 1 | 0 |
| compression | 0.94× | 2 | 0 |
| css | 1.05× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
| hashmap | 0.83× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.68× | 0 | 1 |
| parsing | 1.19× | 0 | 1 |
| raytracer | 0.89× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.68× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.98 | 4.93 | 1.01 | unverified |
| arc-rc: arc_alloc_slice | 155.42 | 151.23 | 1.03 | unverified |
| arc-rc: arc_decrement | 3.30 | 2.38 | 1.38 | unverified |
| arc-rc: arc_deref | 0.11 | 0.13 | 0.83 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.96 | 8.42 | 1.06 | unverified |
| arc-rc: arc_drop | 9.80 | 9.77 | 1.00 | unverified |
| arc-rc: arc_increment | 4.35 | 3.30 | 1.32 | unverified |
| arc-rc: rc_alloc | 4.89 | 4.87 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 156.77 | 151.22 | 1.04 | unverified |
| arc-rc: rc_decrement | 0.32 | 0.19 | 1.72 | unverified |
| arc-rc: rc_deref | 0.11 | 0.13 | 0.83 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.02 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.61 | 1.23 | 1.31 | unverified |
| arc-rc: rc_drop | 4.67 | 4.46 | 1.05 | unverified |
| arc-rc: rc_increment | 0.60 | 0.65 | 0.93 | unverified |
| bufreader: bufreader_snappy | 77.26 | 72.96 | 1.06 | verified |
| compression: brotli-compress | 568.70 | 514.93 | 1.10 | verified |
| compression: brotli-decompress | 262.93 | 254.44 | 1.03 | verified |
| css: css-parse-fb | 128.44 | 134.26 | 0.96 | unverified |
| fmt: fmt-debug-derive | 137.65 | 132.27 | 1.04 | verified |
| fmt: fmt-write-str | 270.05 | 247.15 | 1.09 | verified |
| hashmap: hashmap_find_1m | 15.10 | 13.25 | 1.14 | unverified |
| hashmap: hashmap_find_misses_1m | 5.54 | 5.16 | 1.07 | unverified |
| hashmap: hashmap_insert_1m | 32.31 | 30.55 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 2.86 | 1.91 | 1.50 | verified |
| hashmap: hashmap_remove_1m | 27.90 | 21.38 | 1.31 | unverified |
| nbody: nbody_5k | 1,044.48 | 783.27 | 1.33 | unverified |
| nes: pinky-nes15 | 279.68 | 190.76 | 1.47 | unverified |
| parsing: nom-json | 121.70 | 144.73 | 0.84 | unverified |
| raytracer: raytracer | 568.87 | 503.86 | 1.13 | unverified |
| svg: svg-parse-1 | 461.07 | 400.03 | 1.15 | unverified |
| svg: svg-render-1 | 159.95 | 120.44 | 1.33 | verified |
| text-search: regex-capture-1 | 2.72 | 1.90 | 1.44 | verified |
| text-search: regex-search-1 | 6.16 | 4.08 | 1.51 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52355717171) · [Results](results.json)
