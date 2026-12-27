# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `42e8d622e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.53× |
| Compiling at `-O3` | 1.78× |
| Generated code at `-O3` | 0.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.20 | 0.20 | 1.03 | 0.5 | 0.5 |
| bufreader | 4 | 0.38 | 0.40 | 0.94 | 0.6 | 0.6 |
| compression | 12 | 2.32 | 4.33 | 0.54 | 2.3 | 3.7 |
| css | 101 | 20.18 | 46.42 | 0.43 | 11.5 | 22.7 |
| fmt | 2 | 0.18 | 0.16 | 1.15 | 0.4 | 0.4 |
| hashmap | 11 | 0.70 | 1.21 | 0.57 | 0.9 | 1.0 |
| nbody | 2 | 0.19 | 0.17 | 1.10 | 0.4 | 0.4 |
| nes | 9 | 0.52 | 0.97 | 0.54 | 0.8 | 1.1 |
| parsing | 5 | 0.58 | 1.43 | 0.41 | 0.8 | 1.5 |
| raytracer | 9 | 0.68 | 0.73 | 0.93 | 2.3 | 2.1 |
| svg | 60 | 7.20 | 18.96 | 0.38 | 4.6 | 6.5 |
| text-search | 13 | 2.65 | 5.36 | 0.49 | 2.1 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.36 | 0.52 | 0.69 | 0.7 | 0.8 |
| bufreader | 4 | 0.54 | 0.75 | 0.71 | 0.8 | 0.9 |
| compression | 12 | 5.65 | 14.23 | 0.40 | 4.8 | 11.0 |
| css | 101 | 42.92 | 90.14 | 0.48 | 31.3 | 58.6 |
| fmt | 2 | 0.29 | 0.33 | 0.86 | 0.5 | 0.6 |
| hashmap | 11 | 0.89 | 1.64 | 0.54 | 1.1 | 1.4 |
| nbody | 2 | 0.31 | 0.42 | 0.73 | 0.5 | 0.7 |
| nes | 9 | 0.93 | 1.87 | 0.50 | 1.2 | 1.8 |
| parsing | 5 | 1.08 | 2.72 | 0.40 | 1.2 | 2.6 |
| raytracer | 9 | 0.86 | 1.08 | 0.80 | 2.5 | 2.5 |
| svg | 60 | 19.67 | 47.31 | 0.42 | 8.4 | 14.6 |
| text-search | 13 | 7.64 | 15.81 | 0.48 | 4.4 | 8.6 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.83× | 0 | 16 |
| bufreader | 0.92× | 1 | 0 |
| compression | 0.87× | 2 | 0 |
| css | 0.95× | 0 | 1 |
| fmt | 0.97× | 2 | 0 |
| hashmap | 0.89× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.85× | 0 | 1 |
| parsing | 0.71× | 0 | 1 |
| raytracer | 0.84× | 0 | 1 |
| svg | 0.78× | 1 | 1 |
| text-search | 0.99× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.25 | 4.67 | 0.91 | unverified |
| arc-rc: arc_alloc_slice | 67.03 | 76.59 | 0.88 | unverified |
| arc-rc: arc_decrement | 1.04 | 0.99 | 1.05 | unverified |
| arc-rc: arc_deref | 0.16 | 0.03 | 5.15 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.13 | 1.10 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.11 | 2.03 | 1.04 | unverified |
| arc-rc: arc_drop | 4.61 | 4.55 | 1.01 | unverified |
| arc-rc: arc_increment | 1.14 | 1.06 | 1.07 | unverified |
| arc-rc: rc_alloc | 4.50 | 4.07 | 1.11 | unverified |
| arc-rc: rc_alloc_slice | 67.95 | 78.31 | 0.87 | unverified |
| arc-rc: rc_decrement | 0.99 | 0.98 | 1.01 | unverified |
| arc-rc: rc_deref | 0.13 | 0.03 | 4.14 | unverified |
| arc-rc: rc_deref_slice | 0.13 | 0.13 | 1.01 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.93 | 2.13 | 0.91 | unverified |
| arc-rc: rc_drop | 4.52 | 4.31 | 1.05 | unverified |
| arc-rc: rc_increment | 1.04 | 1.02 | 1.02 | unverified |
| bufreader: bufreader_snappy | 86.81 | 80.26 | 1.08 | verified |
| compression: brotli-compress | 743.46 | 679.79 | 1.09 | verified |
| compression: brotli-decompress | 299.08 | 246.27 | 1.21 | verified |
| css: css-parse-fb | 217.18 | 205.29 | 1.06 | unverified |
| fmt: fmt-debug-derive | 187.04 | 192.37 | 0.97 | verified |
| fmt: fmt-write-str | 412.94 | 376.84 | 1.10 | verified |
| hashmap: hashmap_find_1m | 33.63 | 29.07 | 1.16 | unverified |
| hashmap: hashmap_find_misses_1m | 39.16 | 35.37 | 1.11 | unverified |
| hashmap: hashmap_insert_1m | 14.73 | 14.83 | 0.99 | unverified |
| hashmap: hashmap_iterate_1m | 2.52 | 2.93 | 0.86 | verified |
| hashmap: hashmap_remove_1m | 58.86 | 36.68 | 1.60 | unverified |
| nbody: nbody_5k | 1,093.88 | 1,094.70 | 1.00 | unverified |
| nes: pinky-nes15 | 420.90 | 357.89 | 1.18 | unverified |
| parsing: nom-json | 277.30 | 197.22 | 1.41 | unverified |
| raytracer: raytracer | 876.79 | 734.46 | 1.19 | unverified |
| svg: svg-parse-1 | 648.22 | 604.50 | 1.07 | unverified |
| svg: svg-render-1 | 320.79 | 210.53 | 1.52 | verified |
| text-search: regex-capture-1 | 25.78 | 25.42 | 1.01 | verified |
| text-search: regex-search-1 | 13.78 | 13.62 | 1.01 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098) · [Results](results.json)
