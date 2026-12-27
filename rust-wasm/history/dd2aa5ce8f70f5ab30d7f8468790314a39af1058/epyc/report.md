# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.42× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 0.90× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.422× | 1.416× | -0.4% |
| Compiling at `-O3` | 1.547× | 1.624× | +5.0% |
| Generated code at `-O3` | 0.793× | 0.903× | +13.9% |
| Standard library, CPU s | 0.0 | 0.0 | -3.5% |
| `-O0` compile raytracer, CPU s | 1.1 | 1.0 | -10.9% |
| `-O3` compile arc-rc, CPU s | 0.5 | 0.5 | -10.0% |
| arc-rc arc_deref, CPU ms | 1.1 | 0.3 | -71.6% |
| arc-rc arc_deref_slice, CPU ms | 0.9 | 0.2 | -79.8% |
| arc-rc arc_downgrade_upgrade, CPU ms | 3.2 | 2.7 | -15.1% |
| arc-rc arc_increment, CPU ms | 2.6 | 1.2 | -54.4% |
| arc-rc rc_deref, CPU ms | 1.1 | 0.2 | -83.0% |
| arc-rc rc_deref_slice, CPU ms | 1.1 | 0.3 | -71.6% |
| arc-rc rc_downgrade_upgrade, CPU ms | 3.6 | 2.9 | -18.2% |
| arc-rc rc_increment, CPU ms | 2.4 | 1.6 | -33.1% |
| `-O3` compile bufreader, CPU s | 0.8 | 0.7 | -11.5% |
| hashmap hashmap_find_1m, CPU ms | 192.1 | 40.0 | -79.2% |
| hashmap hashmap_find_misses_1m, CPU ms | 85.0 | 35.3 | -58.5% |
| hashmap hashmap_insert_1m, CPU ms | 46.6 | 22.4 | -51.9% |
| hashmap hashmap_remove_1m, CPU ms | 219.3 | 69.7 | -68.2% |
| `-O3` compile nbody, CPU s | 0.5 | 0.4 | -14.7% |
| nes pinky-nes15, CPU ms | 686.5 | 585.2 | -14.8% |
| raytracer raytracer, CPU ms | 1,339.2 | 1,497.6 | +11.8% |
| text-search regex-capture-1, CPU ms | 37.0 | 30.2 | -18.4% |

40 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.25 | 1.06 | 0.7 | 0.7 |
| bufreader | 4 | 0.51 | 0.50 | 1.02 | 0.8 | 0.8 |
| compression | 12 | 3.07 | 5.50 | 0.56 | 2.9 | 4.6 |
| css | 101 | 30.32 | 62.74 | 0.48 | 16.2 | 29.7 |
| fmt | 2 | 0.25 | 0.20 | 1.29 | 0.6 | 0.5 |
| hashmap | 11 | 1.02 | 1.57 | 0.65 | 1.2 | 1.4 |
| nbody | 2 | 0.26 | 0.22 | 1.19 | 0.6 | 0.5 |
| nes | 9 | 0.74 | 1.27 | 0.58 | 1.1 | 1.4 |
| parsing | 5 | 0.83 | 1.83 | 0.45 | 1.1 | 1.9 |
| raytracer | 9 | 0.97 | 1.03 | 0.94 | 3.3 | 3.2 |
| svg | 60 | 10.79 | 26.37 | 0.41 | 6.6 | 8.8 |
| text-search | 13 | 3.74 | 7.12 | 0.53 | 2.9 | 4.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.49 | 0.63 | 0.78 | 0.9 | 1.0 |
| bufreader | 4 | 0.71 | 0.92 | 0.77 | 1.0 | 1.2 |
| compression | 12 | 7.23 | 17.32 | 0.42 | 6.1 | 13.4 |
| css | 101 | 56.84 | 108.44 | 0.52 | 39.5 | 67.4 |
| fmt | 2 | 0.38 | 0.41 | 0.92 | 0.7 | 0.7 |
| hashmap | 11 | 1.24 | 1.99 | 0.62 | 1.4 | 1.7 |
| nbody | 2 | 0.39 | 0.46 | 0.84 | 0.7 | 0.8 |
| nes | 9 | 1.18 | 2.20 | 0.53 | 1.4 | 2.1 |
| parsing | 5 | 1.41 | 3.22 | 0.44 | 1.5 | 3.1 |
| raytracer | 9 | 1.16 | 1.32 | 0.88 | 3.5 | 3.4 |
| svg | 60 | 25.24 | 57.78 | 0.44 | 10.5 | 18.0 |
| text-search | 13 | 9.30 | 17.92 | 0.52 | 5.5 | 9.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.81× | 0 | 16 |
| bufreader | 0.82× | 1 | 0 |
| compression | 0.84× | 2 | 0 |
| css | 0.98× | 0 | 1 |
| fmt | 1.07× | 2 | 0 |
| hashmap | 0.91× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.86× | 0 | 1 |
| parsing | 0.85× | 0 | 1 |
| raytracer | 0.86× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 1.09× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.61 | 6.58 | 1.00 | unverified |
| arc-rc: arc_alloc_slice | 37.16 | 41.42 | 0.90 | unverified |
| arc-rc: arc_decrement | 0.46 | 0.46 | 1.00 | unverified |
| arc-rc: arc_deref | 0.31 | 0.08 | 4.00 | unverified |
| arc-rc: arc_deref_slice | 0.19 | 0.15 | 1.22 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.69 | 2.55 | 1.06 | unverified |
| arc-rc: arc_drop | 7.57 | 7.93 | 0.95 | unverified |
| arc-rc: arc_increment | 1.18 | 1.45 | 0.82 | unverified |
| arc-rc: rc_alloc | 6.67 | 6.57 | 1.01 | unverified |
| arc-rc: rc_alloc_slice | 37.46 | 42.25 | 0.89 | unverified |
| arc-rc: rc_decrement | 0.37 | 0.47 | 0.77 | unverified |
| arc-rc: rc_deref | 0.19 | 0.04 | 4.78 | unverified |
| arc-rc: rc_deref_slice | 0.31 | 0.15 | 2.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.94 | 2.49 | 1.18 | unverified |
| arc-rc: rc_drop | 7.59 | 7.99 | 0.95 | unverified |
| arc-rc: rc_increment | 1.58 | 1.45 | 1.09 | unverified |
| bufreader: bufreader_snappy | 115.81 | 94.96 | 1.22 | verified |
| compression: brotli-compress | 899.43 | 891.64 | 1.01 | verified |
| compression: brotli-decompress | 415.71 | 293.38 | 1.42 | verified |
| css: css-parse-fb | 301.64 | 294.68 | 1.02 | unverified |
| fmt: fmt-debug-derive | 292.24 | 335.62 | 0.87 | verified |
| fmt: fmt-write-str | 646.21 | 640.87 | 1.01 | verified |
| hashmap: hashmap_find_1m | 39.96 | 39.14 | 1.02 | unverified |
| hashmap: hashmap_find_misses_1m | 35.32 | 33.44 | 1.06 | unverified |
| hashmap: hashmap_insert_1m | 22.44 | 18.92 | 1.19 | unverified |
| hashmap: hashmap_iterate_1m | 2.89 | 3.04 | 0.95 | verified |
| hashmap: hashmap_remove_1m | 69.70 | 52.39 | 1.33 | unverified |
| nbody: nbody_5k | 1,421.63 | 1,415.40 | 1.00 | unverified |
| nes: pinky-nes15 | 585.25 | 505.56 | 1.16 | unverified |
| parsing: nom-json | 339.56 | 289.43 | 1.17 | unverified |
| raytracer: raytracer | 1,497.59 | 1,290.81 | 1.16 | unverified |
| svg: svg-parse-1 | 830.85 | 855.23 | 0.97 | unverified |
| svg: svg-render-1 | 472.53 | 303.63 | 1.56 | verified |
| text-search: regex-capture-1 | 30.21 | 38.58 | 0.78 | verified |
| text-search: regex-search-1 | 15.21 | 14.24 | 1.07 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
