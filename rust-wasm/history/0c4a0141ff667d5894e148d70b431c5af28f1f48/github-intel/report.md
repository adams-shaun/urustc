# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `0c4a0141f`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.51× |
| Compiling at `-O3` | 1.65× |
| Generated code at `-O3` | 0.79× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.18 | 1.00 | 0.5 | 0.5 |
| bufreader | 4 | 0.36 | 0.37 | 0.96 | 0.6 | 0.6 |
| compression | 12 | 2.15 | 3.96 | 0.54 | 2.1 | 3.4 |
| css | 101 | 19.33 | 43.55 | 0.44 | 11.2 | 21.4 |
| fmt | 2 | 0.17 | 0.15 | 1.19 | 0.4 | 0.4 |
| hashmap | 11 | 0.67 | 1.09 | 0.62 | 0.9 | 1.0 |
| nbody | 2 | 0.17 | 0.16 | 1.05 | 0.4 | 0.4 |
| nes | 9 | 0.49 | 0.91 | 0.54 | 0.8 | 1.0 |
| parsing | 5 | 0.57 | 1.34 | 0.42 | 0.7 | 1.4 |
| raytracer | 9 | 0.66 | 0.71 | 0.93 | 2.2 | 2.1 |
| svg | 60 | 6.86 | 17.66 | 0.39 | 4.4 | 6.0 |
| text-search | 13 | 2.47 | 5.07 | 0.49 | 2.0 | 3.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.39 | 0.51 | 0.76 | 0.7 | 0.8 |
| bufreader | 4 | 0.57 | 0.71 | 0.80 | 0.8 | 0.9 |
| compression | 12 | 6.01 | 13.47 | 0.45 | 5.0 | 10.6 |
| css | 101 | 43.53 | 83.26 | 0.52 | 32.8 | 54.6 |
| fmt | 2 | 0.29 | 0.33 | 0.86 | 0.5 | 0.6 |
| hashmap | 11 | 0.86 | 1.46 | 0.59 | 1.0 | 1.3 |
| nbody | 2 | 0.32 | 0.38 | 0.84 | 0.5 | 0.6 |
| nes | 9 | 0.88 | 1.65 | 0.53 | 1.1 | 1.6 |
| parsing | 5 | 1.01 | 2.49 | 0.41 | 1.1 | 2.4 |
| raytracer | 9 | 0.83 | 0.95 | 0.87 | 2.4 | 2.3 |
| svg | 60 | 18.27 | 44.23 | 0.41 | 7.8 | 13.6 |
| text-search | 13 | 7.41 | 14.24 | 0.52 | 4.5 | 7.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.64× | 0 | 16 |
| bufreader | 0.91× | 1 | 0 |
| compression | 0.85× | 2 | 0 |
| css | 0.89× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.48× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.73× | 0 | 1 |
| parsing | 0.67× | 0 | 1 |
| raytracer | 0.85× | 0 | 1 |
| svg | 0.72× | 1 | 1 |
| text-search | 0.95× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.85 | 4.05 | 0.95 | unverified |
| arc-rc: arc_alloc_slice | 51.43 | 52.72 | 0.98 | unverified |
| arc-rc: arc_decrement | 0.97 | 0.97 | 1.00 | unverified |
| arc-rc: arc_deref | 0.39 | 0.03 | 12.10 | unverified |
| arc-rc: arc_deref_slice | 0.39 | 0.13 | 3.06 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.94 | 2.06 | 0.94 | unverified |
| arc-rc: arc_drop | 4.38 | 4.47 | 0.98 | unverified |
| arc-rc: arc_increment | 1.07 | 1.02 | 1.05 | unverified |
| arc-rc: rc_alloc | 3.82 | 4.01 | 0.95 | unverified |
| arc-rc: rc_alloc_slice | 51.46 | 51.98 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.97 | 0.97 | 1.00 | unverified |
| arc-rc: rc_deref | 0.39 | 0.03 | 12.28 | unverified |
| arc-rc: rc_deref_slice | 0.39 | 0.13 | 3.07 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.03 | 1.99 | 1.02 | unverified |
| arc-rc: rc_drop | 4.55 | 4.52 | 1.01 | unverified |
| arc-rc: rc_increment | 1.09 | 1.02 | 1.07 | unverified |
| bufreader: bufreader_snappy | 85.59 | 77.84 | 1.10 | verified |
| compression: brotli-compress | 719.26 | 668.75 | 1.08 | verified |
| compression: brotli-decompress | 311.07 | 239.62 | 1.30 | verified |
| css: css-parse-fb | 193.75 | 173.40 | 1.12 | unverified |
| fmt: fmt-debug-derive | 192.98 | 186.62 | 1.03 | verified |
| fmt: fmt-write-str | 367.96 | 350.24 | 1.05 | verified |
| hashmap: hashmap_find_1m | 66.75 | 19.65 | 3.40 | unverified |
| hashmap: hashmap_find_misses_1m | 65.07 | 23.85 | 2.73 | unverified |
| hashmap: hashmap_insert_1m | 21.36 | 11.61 | 1.84 | unverified |
| hashmap: hashmap_iterate_1m | 2.33 | 2.61 | 0.89 | verified |
| hashmap: hashmap_remove_1m | 76.61 | 30.69 | 2.50 | unverified |
| nbody: nbody_5k | 1,042.76 | 1,044.64 | 1.00 | unverified |
| nes: pinky-nes15 | 459.11 | 334.55 | 1.37 | unverified |
| parsing: nom-json | 267.72 | 178.84 | 1.50 | unverified |
| raytracer: raytracer | 827.18 | 703.00 | 1.18 | unverified |
| svg: svg-parse-1 | 674.53 | 564.28 | 1.20 | unverified |
| svg: svg-render-1 | 329.38 | 202.46 | 1.63 | verified |
| text-search: regex-capture-1 | 24.57 | 24.23 | 1.01 | verified |
| text-search: regex-search-1 | 13.41 | 12.34 | 1.09 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653) · [Results](results.json)
