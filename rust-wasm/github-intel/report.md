# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.54× |
| Compiling at `-O3` | 1.76× |
| Generated code at `-O3` | 0.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.510× | 1.535× | +1.7% |
| Compiling at `-O3` | 1.648× | 1.760× | +6.8% |
| Generated code at `-O3` | 0.788× | 0.877× | +11.3% |
| Standard library, CPU s | 0.0 | 0.0 | +3.7% |
| arc-rc arc_deref, CPU ms | 0.4 | 0.1 | -67.0% |
| arc-rc arc_deref_slice, CPU ms | 0.4 | 0.1 | -67.3% |
| arc-rc rc_deref, CPU ms | 0.4 | 0.1 | -67.1% |
| arc-rc rc_deref_slice, CPU ms | 0.4 | 0.1 | -67.0% |
| hashmap hashmap_find_1m, CPU ms | 66.7 | 32.3 | -51.6% |
| hashmap hashmap_find_misses_1m, CPU ms | 65.1 | 35.9 | -44.9% |
| hashmap hashmap_insert_1m, CPU ms | 21.4 | 12.9 | -39.5% |
| hashmap hashmap_remove_1m, CPU ms | 76.6 | 57.1 | -25.4% |
| nes pinky-nes15, CPU ms | 459.1 | 394.7 | -14.0% |
| svg svg-parse-1, CPU ms | 674.5 | 598.1 | -11.3% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.19 | 0.99 | 0.5 | 0.5 |
| bufreader | 4 | 0.33 | 0.36 | 0.92 | 0.6 | 0.6 |
| compression | 12 | 2.18 | 3.99 | 0.54 | 2.1 | 3.4 |
| css | 101 | 19.37 | 44.57 | 0.43 | 11.2 | 22.1 |
| fmt | 2 | 0.17 | 0.15 | 1.12 | 0.4 | 0.4 |
| hashmap | 11 | 0.67 | 1.11 | 0.61 | 0.8 | 1.0 |
| nbody | 2 | 0.17 | 0.17 | 1.03 | 0.4 | 0.4 |
| nes | 9 | 0.49 | 0.92 | 0.53 | 0.8 | 1.1 |
| parsing | 5 | 0.57 | 1.37 | 0.42 | 0.8 | 1.4 |
| raytracer | 9 | 0.65 | 0.72 | 0.91 | 2.2 | 2.2 |
| svg | 60 | 7.07 | 18.18 | 0.39 | 4.5 | 6.2 |
| text-search | 13 | 2.58 | 5.24 | 0.49 | 2.0 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.36 | 0.51 | 0.71 | 0.7 | 0.8 |
| bufreader | 4 | 0.53 | 0.75 | 0.71 | 0.8 | 0.9 |
| compression | 12 | 5.58 | 13.89 | 0.40 | 4.7 | 10.8 |
| css | 101 | 40.98 | 83.27 | 0.49 | 30.1 | 54.7 |
| fmt | 2 | 0.27 | 0.33 | 0.81 | 0.5 | 0.6 |
| hashmap | 11 | 0.83 | 1.47 | 0.56 | 1.0 | 1.3 |
| nbody | 2 | 0.29 | 0.38 | 0.76 | 0.5 | 0.6 |
| nes | 9 | 0.84 | 1.66 | 0.51 | 1.0 | 1.6 |
| parsing | 5 | 0.99 | 2.51 | 0.39 | 1.1 | 2.4 |
| raytracer | 9 | 0.77 | 0.96 | 0.81 | 2.3 | 2.4 |
| svg | 60 | 17.86 | 44.17 | 0.40 | 7.7 | 13.7 |
| text-search | 13 | 7.06 | 14.01 | 0.50 | 4.1 | 7.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.86× | 0 | 16 |
| bufreader | 0.92× | 1 | 0 |
| compression | 0.89× | 2 | 0 |
| css | 0.93× | 0 | 1 |
| fmt | 0.98× | 2 | 0 |
| hashmap | 0.87× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.85× | 0 | 1 |
| parsing | 0.69× | 0 | 1 |
| raytracer | 0.84× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.97× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.04 | 4.04 | 1.00 | unverified |
| arc-rc: arc_alloc_slice | 46.59 | 53.48 | 0.87 | unverified |
| arc-rc: arc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: arc_deref | 0.13 | 0.03 | 3.99 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 0.98 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.91 | 2.05 | 0.93 | unverified |
| arc-rc: arc_drop | 4.36 | 4.46 | 0.98 | unverified |
| arc-rc: arc_increment | 1.05 | 1.03 | 1.02 | unverified |
| arc-rc: rc_alloc | 4.10 | 3.92 | 1.05 | unverified |
| arc-rc: rc_alloc_slice | 46.75 | 53.11 | 0.88 | unverified |
| arc-rc: rc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: rc_deref | 0.13 | 0.03 | 4.04 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.01 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.99 | 2.01 | 0.99 | unverified |
| arc-rc: rc_drop | 4.53 | 4.52 | 1.00 | unverified |
| arc-rc: rc_increment | 1.05 | 1.02 | 1.03 | unverified |
| bufreader: bufreader_snappy | 85.88 | 78.73 | 1.09 | verified |
| compression: brotli-compress | 729.43 | 688.05 | 1.06 | verified |
| compression: brotli-decompress | 284.21 | 239.81 | 1.19 | verified |
| css: css-parse-fb | 186.09 | 172.91 | 1.08 | unverified |
| fmt: fmt-debug-derive | 177.37 | 186.30 | 0.95 | verified |
| fmt: fmt-write-str | 382.72 | 348.88 | 1.10 | verified |
| hashmap: hashmap_find_1m | 32.32 | 24.57 | 1.32 | unverified |
| hashmap: hashmap_find_misses_1m | 35.85 | 35.67 | 1.01 | unverified |
| hashmap: hashmap_insert_1m | 12.91 | 11.84 | 1.09 | unverified |
| hashmap: hashmap_iterate_1m | 2.55 | 2.87 | 0.89 | verified |
| hashmap: hashmap_remove_1m | 57.14 | 37.22 | 1.54 | unverified |
| nbody: nbody_5k | 1,043.26 | 1,044.48 | 1.00 | unverified |
| nes: pinky-nes15 | 394.68 | 334.01 | 1.18 | unverified |
| parsing: nom-json | 259.43 | 177.93 | 1.46 | unverified |
| raytracer: raytracer | 837.52 | 699.47 | 1.20 | unverified |
| svg: svg-parse-1 | 598.08 | 564.66 | 1.06 | unverified |
| svg: svg-render-1 | 303.62 | 201.11 | 1.51 | verified |
| text-search: regex-capture-1 | 24.58 | 24.10 | 1.02 | verified |
| text-search: regex-search-1 | 12.23 | 11.82 | 1.03 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
