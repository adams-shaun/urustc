# Compiling and running programs of well-known crates

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.99× |
| Compiling at `-O3` | 2.34× |
| Generated code at `-O3` | 0.82× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.11 | 0.21 | 0.55 | 0.4 | 0.5 |
| bufreader | 4 | 0.24 | 0.40 | 0.59 | 0.4 | 0.6 |
| compression | 12 | 1.98 | 3.78 | 0.52 | 1.9 | 3.2 |
| css | 102 | 17.32 | 45.25 | 0.38 | 10.5 | 21.9 |
| fmt | 2 | 0.11 | 0.16 | 0.69 | 0.3 | 0.4 |
| hashmap | 11 | 0.57 | 1.14 | 0.50 | 0.7 | 1.0 |
| nbody | 2 | 0.11 | 0.18 | 0.61 | 0.3 | 0.4 |
| nes | 9 | 0.46 | 0.99 | 0.47 | 0.7 | 1.1 |
| parsing | 5 | 0.57 | 1.48 | 0.38 | 0.7 | 1.4 |
| raytracer | 9 | 0.61 | 1.04 | 0.59 | 2.6 | 2.6 |
| svg | 63 | 7.34 | 18.25 | 0.40 | 4.5 | 6.5 |
| text-search | 13 | 2.41 | 5.36 | 0.45 | 1.8 | 3.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.23 | 0.59 | 0.39 | 0.5 | 0.9 |
| bufreader | 4 | 0.41 | 0.80 | 0.51 | 0.6 | 0.9 |
| compression | 12 | 5.93 | 17.19 | 0.34 | 4.9 | 12.6 |
| css | 102 | 39.01 | 96.96 | 0.40 | 29.3 | 64.5 |
| fmt | 2 | 0.18 | 0.39 | 0.45 | 0.4 | 0.6 |
| hashmap | 11 | 0.72 | 1.54 | 0.46 | 0.8 | 1.3 |
| nbody | 2 | 0.18 | 0.42 | 0.43 | 0.4 | 0.6 |
| nes | 9 | 0.84 | 1.86 | 0.45 | 1.0 | 1.7 |
| parsing | 5 | 1.00 | 2.80 | 0.36 | 1.0 | 2.4 |
| raytracer | 9 | 0.73 | 1.39 | 0.52 | 2.7 | 2.9 |
| svg | 63 | 18.97 | 48.47 | 0.39 | 7.8 | 14.8 |
| text-search | 13 | 7.22 | 16.19 | 0.45 | 3.9 | 7.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.58× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.85× | 2 | 0 |
| css | 1.06× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
| hashmap | 0.78× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.74× | 0 | 1 |
| parsing | 1.15× | 0 | 1 |
| raytracer | 0.93× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.52× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.95 | 3.77 | 1.05 | unverified |
| arc-rc: arc_alloc_slice | 174.05 | 167.50 | 1.04 | unverified |
| arc-rc: arc_decrement | 2.50 | 2.33 | 1.07 | unverified |
| arc-rc: arc_deref | 0.61 | 0.12 | 5.30 | unverified |
| arc-rc: arc_deref_slice | 0.73 | 0.12 | 6.29 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.70 | 5.00 | 1.14 | unverified |
| arc-rc: arc_drop | 7.69 | 7.23 | 1.06 | unverified |
| arc-rc: arc_increment | 2.84 | 2.57 | 1.10 | unverified |
| arc-rc: rc_alloc | 3.95 | 3.54 | 1.12 | unverified |
| arc-rc: rc_alloc_slice | 175.91 | 176.13 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.13 | 2.69 | unverified |
| arc-rc: rc_deref | 0.57 | 0.12 | 4.74 | unverified |
| arc-rc: rc_deref_slice | 0.59 | 0.12 | 4.94 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.84 | 0.80 | 1.04 | unverified |
| arc-rc: rc_drop | 4.83 | 3.66 | 1.32 | unverified |
| arc-rc: rc_increment | 0.50 | 0.40 | 1.24 | unverified |
| bufreader: bufreader_snappy | 64.72 | 64.31 | 1.01 | verified |
| compression: brotli-compress | 662.51 | 493.44 | 1.34 | verified |
| compression: brotli-decompress | 219.90 | 214.49 | 1.03 | verified |
| css: css-parse-fb | 150.23 | 158.84 | 0.95 | unverified |
| fmt: fmt-debug-derive | 105.66 | 94.77 | 1.11 | verified |
| fmt: fmt-write-str | 231.33 | 226.36 | 1.02 | verified |
| hashmap: hashmap_find_1m | 34.30 | 26.32 | 1.30 | unverified |
| hashmap: hashmap_find_misses_1m | 4.90 | 3.92 | 1.25 | unverified |
| hashmap: hashmap_insert_1m | 41.01 | 40.63 | 1.01 | unverified |
| hashmap: hashmap_iterate_1m | 2.49 | 1.35 | 1.85 | verified |
| hashmap: hashmap_remove_1m | 43.20 | 38.01 | 1.14 | unverified |
| nbody: nbody_5k | 967.28 | 727.26 | 1.33 | unverified |
| nes: pinky-nes15 | 236.13 | 175.15 | 1.35 | unverified |
| parsing: nom-json | 109.90 | 126.46 | 0.87 | unverified |
| raytracer: raytracer | 531.63 | 493.32 | 1.08 | unverified |
| svg: svg-parse-1 | 376.46 | 327.64 | 1.15 | unverified |
| svg: svg-render-1 | 150.13 | 113.76 | 1.32 | verified |
| text-search: regex-capture-1 | 2.38 | 1.21 | 1.96 | verified |
| text-search: regex-search-1 | 5.64 | 3.03 | 1.86 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
