# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `bba775538`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.42× |
| Compiling at `-O3` | 1.55× |
| Generated code at `-O3` | 0.79× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.28 | 0.26 | 1.07 | 0.7 | 0.7 |
| bufreader | 4 | 0.53 | 0.52 | 1.02 | 0.8 | 0.8 |
| compression | 12 | 3.12 | 5.66 | 0.55 | 2.9 | 4.8 |
| css | 101 | 31.11 | 64.29 | 0.48 | 16.5 | 30.5 |
| fmt | 2 | 0.26 | 0.21 | 1.22 | 0.6 | 0.6 |
| hashmap | 11 | 1.01 | 1.58 | 0.64 | 1.3 | 1.4 |
| nbody | 2 | 0.26 | 0.23 | 1.16 | 0.6 | 0.5 |
| nes | 9 | 0.75 | 1.33 | 0.56 | 1.1 | 1.5 |
| parsing | 5 | 0.87 | 1.91 | 0.46 | 1.1 | 2.0 |
| raytracer | 9 | 1.09 | 1.10 | 1.00 | 3.5 | 3.4 |
| svg | 60 | 11.01 | 26.77 | 0.41 | 6.7 | 9.2 |
| text-search | 13 | 3.83 | 7.29 | 0.53 | 3.0 | 4.5 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.55 | 0.66 | 0.83 | 1.0 | 1.1 |
| bufreader | 4 | 0.80 | 0.97 | 0.82 | 1.1 | 1.2 |
| compression | 12 | 7.94 | 17.48 | 0.45 | 6.5 | 13.6 |
| css | 101 | 61.45 | 110.73 | 0.55 | 43.5 | 68.9 |
| fmt | 2 | 0.41 | 0.42 | 0.97 | 0.7 | 0.7 |
| hashmap | 11 | 1.24 | 2.02 | 0.61 | 1.4 | 1.7 |
| nbody | 2 | 0.46 | 0.49 | 0.93 | 0.8 | 0.8 |
| nes | 9 | 1.25 | 2.22 | 0.56 | 1.5 | 2.1 |
| parsing | 5 | 1.41 | 3.16 | 0.45 | 1.6 | 3.1 |
| raytracer | 9 | 1.24 | 1.31 | 0.94 | 3.5 | 3.4 |
| svg | 60 | 25.90 | 59.89 | 0.43 | 10.9 | 18.2 |
| text-search | 13 | 10.09 | 18.47 | 0.55 | 6.0 | 9.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.51× | 0 | 16 |
| bufreader | 0.81× | 1 | 0 |
| compression | 0.84× | 2 | 0 |
| css | 0.95× | 0 | 1 |
| fmt | 1.03× | 2 | 0 |
| hashmap | 0.45× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.74× | 0 | 1 |
| parsing | 0.85× | 0 | 1 |
| raytracer | 0.91× | 0 | 1 |
| svg | 0.75× | 1 | 1 |
| text-search | 0.97× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.44 | 6.65 | 0.97 | unverified |
| arc-rc: arc_alloc_slice | 38.76 | 42.42 | 0.91 | unverified |
| arc-rc: arc_decrement | 0.47 | 0.46 | 1.01 | unverified |
| arc-rc: arc_deref | 1.09 | 0.08 | 14.09 | unverified |
| arc-rc: arc_deref_slice | 0.93 | 0.15 | 6.05 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.18 | 2.58 | 1.23 | unverified |
| arc-rc: arc_drop | 7.76 | 7.94 | 0.98 | unverified |
| arc-rc: arc_increment | 2.60 | 1.45 | 1.79 | unverified |
| arc-rc: rc_alloc | 6.33 | 6.59 | 0.96 | unverified |
| arc-rc: rc_alloc_slice | 40.20 | 43.93 | 0.92 | unverified |
| arc-rc: rc_decrement | 0.37 | 0.48 | 0.78 | unverified |
| arc-rc: rc_deref | 1.09 | 0.04 | 28.07 | unverified |
| arc-rc: rc_deref_slice | 1.09 | 0.15 | 7.05 | unverified |
| arc-rc: rc_downgrade_upgrade | 3.59 | 2.52 | 1.43 | unverified |
| arc-rc: rc_drop | 7.68 | 8.02 | 0.96 | unverified |
| arc-rc: rc_increment | 2.36 | 1.45 | 1.63 | unverified |
| bufreader: bufreader_snappy | 118.27 | 95.36 | 1.24 | verified |
| compression: brotli-compress | 902.11 | 904.33 | 1.00 | verified |
| compression: brotli-decompress | 424.66 | 296.34 | 1.43 | verified |
| css: css-parse-fb | 313.91 | 297.51 | 1.06 | unverified |
| fmt: fmt-debug-derive | 319.54 | 336.34 | 0.95 | verified |
| fmt: fmt-write-str | 638.37 | 637.96 | 1.00 | verified |
| hashmap: hashmap_find_1m | 192.12 | 46.89 | 4.10 | unverified |
| hashmap: hashmap_find_misses_1m | 85.01 | 40.78 | 2.08 | unverified |
| hashmap: hashmap_insert_1m | 46.63 | 21.66 | 2.15 | unverified |
| hashmap: hashmap_iterate_1m | 3.04 | 3.18 | 0.96 | verified |
| hashmap: hashmap_remove_1m | 219.28 | 70.01 | 3.13 | unverified |
| nbody: nbody_5k | 1,420.13 | 1,415.44 | 1.00 | unverified |
| nes: pinky-nes15 | 686.53 | 505.87 | 1.36 | unverified |
| parsing: nom-json | 342.26 | 289.37 | 1.18 | unverified |
| raytracer: raytracer | 1,339.23 | 1,217.65 | 1.10 | unverified |
| svg: svg-parse-1 | 913.53 | 856.74 | 1.07 | unverified |
| svg: svg-render-1 | 511.32 | 309.98 | 1.65 | verified |
| text-search: regex-capture-1 | 37.01 | 38.57 | 0.96 | verified |
| text-search: regex-search-1 | 15.88 | 14.44 | 1.10 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969) · [Results](results.json)
