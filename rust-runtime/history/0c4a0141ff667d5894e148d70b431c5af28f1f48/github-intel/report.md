# Compiling and running programs of well-known crates

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.97× |
| Compiling at `-O3` | 2.26× |
| Generated code at `-O3` | 0.81× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.15 | 0.27 | 0.56 | 0.5 | 0.6 |
| bufreader | 4 | 0.30 | 0.51 | 0.60 | 0.6 | 0.7 |
| compression | 12 | 2.82 | 5.10 | 0.55 | 2.7 | 4.3 |
| css | 102 | 24.18 | 60.88 | 0.40 | 14.7 | 29.2 |
| fmt | 2 | 0.14 | 0.23 | 0.61 | 0.4 | 0.5 |
| hashmap | 11 | 0.80 | 1.54 | 0.52 | 1.0 | 1.3 |
| nbody | 2 | 0.15 | 0.23 | 0.63 | 0.4 | 0.5 |
| nes | 9 | 0.61 | 1.24 | 0.49 | 0.9 | 1.4 |
| parsing | 5 | 0.75 | 2.01 | 0.37 | 0.9 | 2.0 |
| raytracer | 9 | 0.78 | 1.36 | 0.57 | 3.6 | 3.7 |
| svg | 63 | 10.23 | 24.60 | 0.42 | 6.0 | 8.4 |
| text-search | 13 | 3.40 | 7.30 | 0.47 | 2.5 | 4.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.33 | 0.84 | 0.39 | 0.7 | 1.2 |
| bufreader | 4 | 0.55 | 1.08 | 0.51 | 0.8 | 1.2 |
| compression | 12 | 8.93 | 23.08 | 0.39 | 7.3 | 17.1 |
| css | 102 | 56.55 | 127.86 | 0.44 | 43.0 | 85.0 |
| fmt | 2 | 0.26 | 0.52 | 0.49 | 0.5 | 0.8 |
| hashmap | 11 | 0.97 | 2.11 | 0.46 | 1.1 | 1.7 |
| nbody | 2 | 0.25 | 0.58 | 0.44 | 0.5 | 0.8 |
| nes | 9 | 1.12 | 2.45 | 0.46 | 1.3 | 2.2 |
| parsing | 5 | 1.45 | 3.79 | 0.38 | 1.4 | 3.2 |
| raytracer | 9 | 0.94 | 1.76 | 0.54 | 3.7 | 4.0 |
| svg | 63 | 28.15 | 71.33 | 0.39 | 11.2 | 21.4 |
| text-search | 13 | 10.57 | 24.13 | 0.44 | 6.1 | 11.2 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.62× | 0 | 16 |
| bufreader | 0.94× | 1 | 0 |
| compression | 0.73× | 2 | 0 |
| css | 1.04× | 0 | 1 |
| fmt | 0.84× | 2 | 0 |
| hashmap | 0.85× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.63× | 0 | 1 |
| parsing | 1.19× | 0 | 1 |
| raytracer | 0.97× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.59× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 7.50 | 8.32 | 0.90 | unverified |
| arc-rc: arc_alloc_slice | 206.86 | 211.93 | 0.98 | unverified |
| arc-rc: arc_decrement | 4.22 | 3.06 | 1.38 | unverified |
| arc-rc: arc_deref | 0.73 | 0.17 | 4.36 | unverified |
| arc-rc: arc_deref_slice | 0.61 | 0.17 | 3.66 | unverified |
| arc-rc: arc_downgrade_upgrade | 12.09 | 11.60 | 1.04 | unverified |
| arc-rc: arc_drop | 12.99 | 12.82 | 1.01 | unverified |
| arc-rc: arc_increment | 4.24 | 4.24 | 1.00 | unverified |
| arc-rc: rc_alloc | 7.05 | 7.27 | 0.97 | unverified |
| arc-rc: rc_alloc_slice | 213.60 | 209.64 | 1.02 | unverified |
| arc-rc: rc_decrement | 0.91 | 0.25 | 3.60 | unverified |
| arc-rc: rc_deref | 0.78 | 0.17 | 4.67 | unverified |
| arc-rc: rc_deref_slice | 0.96 | 0.17 | 5.72 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.31 | 2.08 | 1.11 | unverified |
| arc-rc: rc_drop | 6.18 | 5.95 | 1.04 | unverified |
| arc-rc: rc_increment | 1.06 | 1.04 | 1.02 | unverified |
| bufreader: bufreader_snappy | 100.62 | 94.49 | 1.06 | verified |
| compression: brotli-compress | 916.47 | 680.25 | 1.35 | verified |
| compression: brotli-decompress | 463.55 | 333.34 | 1.39 | verified |
| css: css-parse-fb | 210.90 | 220.35 | 0.96 | unverified |
| fmt: fmt-debug-derive | 176.12 | 142.47 | 1.24 | verified |
| fmt: fmt-write-str | 367.26 | 319.31 | 1.15 | verified |
| hashmap: hashmap_find_1m | 26.01 | 23.04 | 1.13 | unverified |
| hashmap: hashmap_find_misses_1m | 6.89 | 5.78 | 1.19 | unverified |
| hashmap: hashmap_insert_1m | 46.28 | 45.90 | 1.01 | unverified |
| hashmap: hashmap_iterate_1m | 4.62 | 3.30 | 1.40 | verified |
| hashmap: hashmap_remove_1m | 41.76 | 34.68 | 1.20 | unverified |
| nbody: nbody_5k | 1,348.36 | 1,012.15 | 1.33 | unverified |
| nes: pinky-nes15 | 427.25 | 268.83 | 1.59 | unverified |
| parsing: nom-json | 162.44 | 193.77 | 0.84 | unverified |
| raytracer: raytracer | 769.75 | 745.60 | 1.03 | unverified |
| svg: svg-parse-1 | 610.64 | 530.70 | 1.15 | unverified |
| svg: svg-render-1 | 223.63 | 158.65 | 1.41 | verified |
| text-search: regex-capture-1 | 3.69 | 2.04 | 1.81 | verified |
| text-search: regex-search-1 | 8.32 | 5.26 | 1.58 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
