# Compiling and running programs of well-known crates

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.73× |
| Compiling at `-O3` | 2.07× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.19 | 0.66 | 0.4 | 0.5 |
| bufreader | 4 | 0.25 | 0.36 | 0.70 | 0.4 | 0.5 |
| compression | 12 | 2.16 | 3.54 | 0.61 | 2.0 | 3.0 |
| css | 102 | 18.71 | 42.31 | 0.44 | 11.2 | 20.3 |
| fmt | 2 | 0.11 | 0.15 | 0.76 | 0.3 | 0.4 |
| hashmap | 11 | 0.60 | 1.06 | 0.57 | 0.7 | 0.9 |
| nbody | 2 | 0.12 | 0.17 | 0.70 | 0.3 | 0.4 |
| nes | 9 | 0.47 | 0.82 | 0.58 | 0.7 | 0.9 |
| parsing | 5 | 0.58 | 1.31 | 0.44 | 0.7 | 1.3 |
| raytracer | 9 | 0.61 | 0.98 | 0.62 | 2.5 | 2.5 |
| svg | 63 | 7.67 | 16.45 | 0.47 | 4.6 | 5.8 |
| text-search | 13 | 2.52 | 4.85 | 0.52 | 1.9 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.25 | 0.52 | 0.49 | 0.5 | 0.8 |
| bufreader | 4 | 0.42 | 0.70 | 0.60 | 0.6 | 0.8 |
| compression | 12 | 5.18 | 13.01 | 0.40 | 4.2 | 9.7 |
| css | 102 | 36.27 | 81.00 | 0.45 | 27.1 | 53.1 |
| fmt | 2 | 0.19 | 0.36 | 0.52 | 0.4 | 0.5 |
| hashmap | 11 | 0.76 | 1.44 | 0.53 | 0.9 | 1.2 |
| nbody | 2 | 0.19 | 0.37 | 0.53 | 0.4 | 0.6 |
| nes | 9 | 0.88 | 1.74 | 0.51 | 1.0 | 1.7 |
| parsing | 5 | 1.04 | 2.67 | 0.39 | 1.0 | 2.3 |
| raytracer | 9 | 0.75 | 1.29 | 0.59 | 2.7 | 2.9 |
| svg | 63 | 19.26 | 46.44 | 0.41 | 7.9 | 14.5 |
| text-search | 13 | 7.02 | 15.92 | 0.44 | 4.0 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.09× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 0.76× | 0 | 1 |
| nes | 1.07× | 0 | 1 |
| parsing | 1.51× | 0 | 1 |
| raytracer | 0.99× | 0 | 1 |
| svg | 1.00× | 1 | 1 |
| text-search | 0.84× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.71 | 3.67 | 1.01 | unverified |
| arc-rc: arc_alloc_slice | 170.97 | 168.35 | 1.02 | unverified |
| arc-rc: arc_decrement | 2.32 | 2.28 | 1.02 | unverified |
| arc-rc: arc_deref | 0.06 | 0.12 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.23 | 4.92 | 1.06 | unverified |
| arc-rc: arc_drop | 7.23 | 7.06 | 1.03 | unverified |
| arc-rc: arc_increment | 2.65 | 2.47 | 1.08 | unverified |
| arc-rc: rc_alloc | 3.72 | 3.49 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 174.29 | 168.89 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.13 | 0.12 | 1.11 | unverified |
| arc-rc: rc_deref | 0.06 | 0.12 | 0.52 | unverified |
| arc-rc: rc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.66 | 0.65 | 1.03 | unverified |
| arc-rc: rc_drop | 4.18 | 3.66 | 1.14 | unverified |
| arc-rc: rc_increment | 0.33 | 0.39 | 0.84 | unverified |
| bufreader: bufreader_snappy | 61.35 | 61.11 | 1.00 | verified |
| compression: brotli-compress | 412.92 | 411.91 | 1.00 | verified |
| compression: brotli-decompress | 206.52 | 197.82 | 1.04 | verified |
| css: css-parse-fb | 144.10 | 157.37 | 0.92 | unverified |
| fmt: fmt-debug-derive | 108.13 | 104.68 | 1.03 | verified |
| fmt: fmt-write-str | 237.72 | 225.92 | 1.05 | verified |
| hashmap: hashmap_find_1m | 28.50 | 24.89 | 1.15 | unverified |
| hashmap: hashmap_find_misses_1m | 3.45 | 3.49 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 38.03 | 39.28 | 0.97 | unverified |
| hashmap: hashmap_iterate_1m | 1.33 | 1.29 | 1.03 | verified |
| hashmap: hashmap_remove_1m | 38.82 | 36.21 | 1.07 | unverified |
| nbody: nbody_5k | 915.22 | 696.84 | 1.31 | unverified |
| nes: pinky-nes15 | 165.08 | 176.27 | 0.94 | unverified |
| parsing: nom-json | 86.25 | 130.56 | 0.66 | unverified |
| raytracer: raytracer | 437.85 | 433.03 | 1.01 | unverified |
| svg: svg-parse-1 | 323.93 | 322.12 | 1.01 | unverified |
| svg: svg-render-1 | 105.11 | 106.71 | 0.99 | verified |
| text-search: regex-capture-1 | 1.33 | 1.20 | 1.11 | verified |
| text-search: regex-search-1 | 3.74 | 2.94 | 1.27 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
