# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `2b1a413ea`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.50× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 0.80× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `bba775538` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.24 | 1.01 | 0.6 | 0.6 |
| bufreader | 4 | 0.44 | 0.48 | 0.92 | 0.8 | 0.8 |
| compression | 12 | 2.88 | 5.28 | 0.55 | 2.8 | 4.6 |
| css | 101 | 26.27 | 58.50 | 0.45 | 14.9 | 28.1 |
| fmt | 2 | 0.23 | 0.19 | 1.21 | 0.5 | 0.5 |
| hashmap | 11 | 0.90 | 1.43 | 0.63 | 1.1 | 1.3 |
| nbody | 2 | 0.23 | 0.21 | 1.05 | 0.5 | 0.5 |
| nes | 9 | 0.65 | 1.24 | 0.52 | 1.0 | 1.4 |
| parsing | 5 | 0.75 | 1.82 | 0.41 | 1.0 | 1.9 |
| raytracer | 9 | 0.90 | 0.95 | 0.94 | 3.0 | 2.9 |
| svg | 60 | 9.61 | 23.57 | 0.41 | 6.0 | 8.3 |
| text-search | 13 | 3.41 | 6.79 | 0.50 | 2.7 | 4.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.51 | 0.66 | 0.77 | 0.9 | 1.1 |
| bufreader | 4 | 0.76 | 0.96 | 0.79 | 1.0 | 1.2 |
| compression | 12 | 8.11 | 18.12 | 0.45 | 6.7 | 14.2 |
| css | 101 | 58.41 | 109.87 | 0.53 | 43.7 | 70.6 |
| fmt | 2 | 0.39 | 0.43 | 0.91 | 0.7 | 0.7 |
| hashmap | 11 | 1.15 | 2.00 | 0.57 | 1.3 | 1.7 |
| nbody | 2 | 0.43 | 0.49 | 0.87 | 0.7 | 0.8 |
| nes | 9 | 1.19 | 2.20 | 0.54 | 1.4 | 2.1 |
| parsing | 5 | 1.33 | 3.25 | 0.41 | 1.5 | 3.2 |
| raytracer | 9 | 1.10 | 1.25 | 0.88 | 3.2 | 3.1 |
| svg | 60 | 25.08 | 58.52 | 0.43 | 10.2 | 18.0 |
| text-search | 13 | 9.94 | 18.54 | 0.54 | 5.9 | 9.9 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.59× | 0 | 16 |
| bufreader | 0.91× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 0.92× | 0 | 1 |
| fmt | 0.92× | 2 | 0 |
| hashmap | 0.50× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.72× | 0 | 1 |
| parsing | 0.74× | 0 | 1 |
| raytracer | 0.85× | 0 | 1 |
| svg | 0.76× | 1 | 1 |
| text-search | 0.95× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.17 | 5.35 | 0.97 | unverified |
| arc-rc: arc_alloc_slice | 80.53 | 82.59 | 0.98 | unverified |
| arc-rc: arc_decrement | 1.23 | 1.23 | 1.00 | unverified |
| arc-rc: arc_deref | 0.81 | 0.08 | 10.03 | unverified |
| arc-rc: arc_deref_slice | 0.65 | 0.16 | 4.03 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.62 | 2.67 | 0.98 | unverified |
| arc-rc: arc_drop | 5.53 | 5.62 | 0.98 | unverified |
| arc-rc: arc_increment | 1.37 | 1.20 | 1.14 | unverified |
| arc-rc: rc_alloc | 4.93 | 5.03 | 0.98 | unverified |
| arc-rc: rc_alloc_slice | 80.81 | 81.08 | 1.00 | unverified |
| arc-rc: rc_decrement | 1.23 | 1.24 | 0.99 | unverified |
| arc-rc: rc_deref | 0.83 | 0.04 | 20.46 | unverified |
| arc-rc: rc_deref_slice | 0.84 | 0.16 | 5.09 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.56 | 2.60 | 0.98 | unverified |
| arc-rc: rc_drop | 5.81 | 5.67 | 1.02 | unverified |
| arc-rc: rc_increment | 1.34 | 1.21 | 1.10 | unverified |
| bufreader: bufreader_snappy | 106.65 | 96.76 | 1.10 | verified |
| compression: brotli-compress | 952.01 | 908.86 | 1.05 | verified |
| compression: brotli-decompress | 368.25 | 378.86 | 0.97 | verified |
| css: css-parse-fb | 272.83 | 249.95 | 1.09 | unverified |
| fmt: fmt-debug-derive | 251.03 | 227.97 | 1.10 | verified |
| fmt: fmt-write-str | 494.24 | 462.22 | 1.07 | verified |
| hashmap: hashmap_find_1m | 148.36 | 43.85 | 3.38 | unverified |
| hashmap: hashmap_find_misses_1m | 73.41 | 40.38 | 1.82 | unverified |
| hashmap: hashmap_insert_1m | 46.95 | 20.45 | 2.30 | unverified |
| hashmap: hashmap_iterate_1m | 3.93 | 4.26 | 0.92 | verified |
| hashmap: hashmap_remove_1m | 161.74 | 66.86 | 2.42 | unverified |
| nbody: nbody_5k | 1,334.02 | 1,335.68 | 1.00 | unverified |
| nes: pinky-nes15 | 598.40 | 428.93 | 1.40 | unverified |
| parsing: nom-json | 346.93 | 256.90 | 1.35 | unverified |
| raytracer: raytracer | 1,069.91 | 913.57 | 1.17 | unverified |
| svg: svg-parse-1 | 849.46 | 788.43 | 1.08 | unverified |
| svg: svg-render-1 | 430.08 | 265.59 | 1.62 | verified |
| text-search: regex-capture-1 | 32.22 | 30.84 | 1.04 | verified |
| text-search: regex-search-1 | 16.14 | 15.15 | 1.07 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447) · [Results](results.json)
