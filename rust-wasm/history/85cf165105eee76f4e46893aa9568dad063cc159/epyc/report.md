# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `85cf16510`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.46× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 0.89× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `e37f23a84` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.19 | 0.20 | 0.94 | 0.5 | 0.5 |
| bufreader | 4 | 0.39 | 0.39 | 0.99 | 0.6 | 0.6 |
| compression | 12 | 2.41 | 4.19 | 0.57 | 2.3 | 3.5 |
| css | 101 | 23.69 | 47.68 | 0.50 | 12.8 | 23.3 |
| fmt | 2 | 0.17 | 0.16 | 1.04 | 0.4 | 0.4 |
| hashmap | 11 | 0.77 | 1.16 | 0.66 | 0.9 | 1.1 |
| nbody | 2 | 0.19 | 0.18 | 1.06 | 0.4 | 0.4 |
| nes | 9 | 0.55 | 0.93 | 0.58 | 0.9 | 1.1 |
| parsing | 5 | 0.62 | 1.40 | 0.44 | 0.8 | 1.5 |
| raytracer | 9 | 0.80 | 0.80 | 1.00 | 2.5 | 2.4 |
| svg | 60 | 8.13 | 18.88 | 0.43 | 5.1 | 6.6 |
| text-search | 13 | 2.79 | 5.52 | 0.51 | 2.3 | 3.4 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.34 | 0.47 | 0.72 | 0.7 | 0.8 |
| bufreader | 4 | 0.56 | 0.70 | 0.81 | 0.8 | 0.9 |
| compression | 12 | 5.65 | 12.82 | 0.44 | 4.8 | 10.1 |
| css | 101 | 44.67 | 82.86 | 0.54 | 31.1 | 52.8 |
| fmt | 2 | 0.27 | 0.32 | 0.84 | 0.5 | 0.6 |
| hashmap | 11 | 0.93 | 1.50 | 0.62 | 1.1 | 1.3 |
| nbody | 2 | 0.29 | 0.37 | 0.79 | 0.5 | 0.6 |
| nes | 9 | 0.88 | 1.63 | 0.54 | 1.2 | 1.6 |
| parsing | 5 | 1.06 | 2.38 | 0.45 | 1.2 | 2.3 |
| raytracer | 9 | 0.93 | 1.00 | 0.93 | 2.6 | 2.5 |
| svg | 60 | 19.49 | 43.59 | 0.45 | 8.4 | 14.2 |
| text-search | 13 | 7.37 | 13.54 | 0.54 | 4.5 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.81× | 0 | 16 |
| bufreader | 0.84× | 1 | 0 |
| compression | 0.96× | 2 | 0 |
| css | 0.97× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.98× | 1 | 4 |
| nbody | 1.01× | 0 | 1 |
| nes | 0.91× | 0 | 1 |
| parsing | 0.77× | 0 | 1 |
| raytracer | 0.92× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.86× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.22 | 5.26 | 0.99 | unverified |
| arc-rc: arc_alloc_slice | 34.08 | 37.71 | 0.90 | unverified |
| arc-rc: arc_decrement | 0.41 | 0.41 | 0.99 | unverified |
| arc-rc: arc_deref | 0.16 | 0.03 | 4.78 | unverified |
| arc-rc: arc_deref_slice | 0.27 | 0.14 | 2.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.77 | 1.70 | 1.04 | unverified |
| arc-rc: arc_drop | 6.13 | 6.42 | 0.95 | unverified |
| arc-rc: arc_increment | 0.86 | 0.98 | 0.88 | unverified |
| arc-rc: rc_alloc | 5.22 | 5.21 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 35.22 | 39.76 | 0.89 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.41 | 0.84 | unverified |
| arc-rc: rc_deref | 0.27 | 0.07 | 3.99 | unverified |
| arc-rc: rc_deref_slice | 0.16 | 0.14 | 1.20 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.71 | 1.58 | 1.08 | unverified |
| arc-rc: rc_drop | 6.15 | 6.50 | 0.95 | unverified |
| arc-rc: rc_increment | 0.96 | 0.98 | 0.98 | unverified |
| bufreader: bufreader_snappy | 95.15 | 79.96 | 1.19 | verified |
| compression: brotli-compress | 724.25 | 743.05 | 0.97 | verified |
| compression: brotli-decompress | 270.90 | 243.78 | 1.11 | verified |
| css: css-parse-fb | 238.18 | 230.35 | 1.03 | unverified |
| fmt: fmt-debug-derive | 260.20 | 247.50 | 1.05 | verified |
| fmt: fmt-write-str | 505.76 | 489.58 | 1.03 | verified |
| hashmap: hashmap_find_1m | 55.54 | 44.74 | 1.24 | unverified |
| hashmap: hashmap_find_misses_1m | 35.90 | 37.98 | 0.95 | unverified |
| hashmap: hashmap_insert_1m | 18.46 | 20.77 | 0.89 | unverified |
| hashmap: hashmap_iterate_1m | 2.06 | 2.35 | 0.88 | verified |
| hashmap: hashmap_remove_1m | 81.57 | 68.57 | 1.19 | unverified |
| nbody: nbody_5k | 1,342.84 | 1,349.99 | 0.99 | unverified |
| nes: pinky-nes15 | 425.92 | 386.77 | 1.10 | unverified |
| parsing: nom-json | 299.67 | 229.44 | 1.31 | unverified |
| raytracer: raytracer | 1,123.78 | 1,029.72 | 1.09 | unverified |
| svg: svg-parse-1 | 676.35 | 690.98 | 0.98 | unverified |
| svg: svg-render-1 | 389.75 | 237.88 | 1.64 | verified |
| text-search: regex-capture-1 | 25.25 | 19.92 | 1.27 | verified |
| text-search: regex-search-1 | 12.80 | 12.00 | 1.07 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449) · [Results](results.json)
