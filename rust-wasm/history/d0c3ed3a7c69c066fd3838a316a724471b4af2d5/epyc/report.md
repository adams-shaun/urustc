# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `d0c3ed3a7`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.36× |
| Compiling at `-O3` | 1.56× |
| Generated code at `-O3` | 0.89× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `dd2aa5ce8` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.24 | 1.01 | 0.6 | 0.6 |
| bufreader | 4 | 0.47 | 0.47 | 0.99 | 0.8 | 0.8 |
| compression | 12 | 3.00 | 5.03 | 0.60 | 2.8 | 4.3 |
| css | 101 | 30.22 | 58.39 | 0.52 | 16.1 | 27.9 |
| fmt | 2 | 0.23 | 0.18 | 1.27 | 0.5 | 0.5 |
| hashmap | 11 | 0.99 | 1.41 | 0.70 | 1.2 | 1.3 |
| nbody | 2 | 0.24 | 0.21 | 1.14 | 0.5 | 0.5 |
| nes | 9 | 0.71 | 1.16 | 0.61 | 1.1 | 1.3 |
| parsing | 5 | 0.85 | 1.67 | 0.51 | 1.0 | 1.8 |
| raytracer | 9 | 1.00 | 0.96 | 1.03 | 3.3 | 3.2 |
| svg | 60 | 10.68 | 24.08 | 0.44 | 6.3 | 8.3 |
| text-search | 13 | 3.60 | 6.64 | 0.54 | 2.8 | 4.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.45 | 0.58 | 0.77 | 0.8 | 1.0 |
| bufreader | 4 | 0.69 | 0.85 | 0.81 | 1.0 | 1.1 |
| compression | 12 | 7.18 | 15.63 | 0.46 | 6.0 | 12.1 |
| css | 101 | 56.75 | 103.75 | 0.55 | 39.3 | 64.3 |
| fmt | 2 | 0.36 | 0.40 | 0.91 | 0.7 | 0.7 |
| hashmap | 11 | 1.22 | 1.94 | 0.63 | 1.4 | 1.7 |
| nbody | 2 | 0.38 | 0.44 | 0.86 | 0.7 | 0.8 |
| nes | 9 | 1.16 | 2.09 | 0.56 | 1.4 | 2.0 |
| parsing | 5 | 1.43 | 3.09 | 0.46 | 1.6 | 3.0 |
| raytracer | 9 | 1.19 | 1.27 | 0.93 | 3.5 | 3.5 |
| svg | 60 | 25.65 | 56.91 | 0.45 | 10.9 | 18.1 |
| text-search | 13 | 9.58 | 17.27 | 0.55 | 5.4 | 9.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.79× | 0 | 16 |
| bufreader | 0.83× | 1 | 0 |
| compression | 0.85× | 2 | 0 |
| css | 1.00× | 0 | 1 |
| fmt | 1.04× | 2 | 0 |
| hashmap | 0.91× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.86× | 0 | 1 |
| parsing | 0.85× | 0 | 1 |
| raytracer | 0.96× | 0 | 1 |
| svg | 0.80× | 1 | 1 |
| text-search | 0.79× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.69 | 6.72 | 0.99 | unverified |
| arc-rc: arc_alloc_slice | 40.22 | 40.24 | 1.00 | unverified |
| arc-rc: arc_decrement | 0.47 | 0.47 | 1.00 | unverified |
| arc-rc: arc_deref | 0.20 | 0.04 | 5.15 | unverified |
| arc-rc: arc_deref_slice | 0.31 | 0.15 | 2.01 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.64 | 2.55 | 1.04 | unverified |
| arc-rc: arc_drop | 7.70 | 8.25 | 0.93 | unverified |
| arc-rc: arc_increment | 1.18 | 1.37 | 0.86 | unverified |
| arc-rc: rc_alloc | 6.71 | 6.73 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 41.47 | 40.85 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.38 | 0.47 | 0.79 | unverified |
| arc-rc: rc_deref | 0.31 | 0.08 | 3.99 | unverified |
| arc-rc: rc_deref_slice | 0.19 | 0.15 | 1.22 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.93 | 2.50 | 1.17 | unverified |
| arc-rc: rc_drop | 7.73 | 8.32 | 0.93 | unverified |
| arc-rc: rc_increment | 1.57 | 1.38 | 1.14 | unverified |
| bufreader: bufreader_snappy | 115.54 | 95.99 | 1.20 | verified |
| compression: brotli-compress | 867.90 | 857.48 | 1.01 | verified |
| compression: brotli-decompress | 407.04 | 294.90 | 1.38 | verified |
| css: css-parse-fb | 304.60 | 303.28 | 1.00 | unverified |
| fmt: fmt-debug-derive | 348.20 | 380.89 | 0.91 | verified |
| fmt: fmt-write-str | 650.39 | 644.94 | 1.01 | verified |
| hashmap: hashmap_find_1m | 53.45 | 47.17 | 1.13 | unverified |
| hashmap: hashmap_find_misses_1m | 39.57 | 41.08 | 0.96 | unverified |
| hashmap: hashmap_insert_1m | 22.67 | 19.44 | 1.17 | unverified |
| hashmap: hashmap_iterate_1m | 2.90 | 3.07 | 0.94 | verified |
| hashmap: hashmap_remove_1m | 86.71 | 66.32 | 1.31 | unverified |
| nbody: nbody_5k | 1,415.40 | 1,420.30 | 1.00 | unverified |
| nes: pinky-nes15 | 581.50 | 502.57 | 1.16 | unverified |
| parsing: nom-json | 339.15 | 288.67 | 1.17 | unverified |
| raytracer: raytracer | 1,393.00 | 1,341.31 | 1.04 | unverified |
| svg: svg-parse-1 | 853.51 | 856.83 | 1.00 | unverified |
| svg: svg-render-1 | 473.53 | 299.71 | 1.58 | verified |
| text-search: regex-capture-1 | 37.07 | 24.09 | 1.54 | verified |
| text-search: regex-search-1 | 15.14 | 14.46 | 1.05 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755) · [Results](results.json)
