# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.43× |
| Compiling at `-O3` | 1.60× |
| Generated code at `-O3` | 1.04× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `d0c3ed3a7` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.364× | 1.426× | +4.5% |
| Compiling at `-O3` | 1.564× | 1.600× | +2.3% |
| Generated code at `-O3` | 0.887× | 1.044× | +17.7% |
| Standard library, CPU s | 0.0 | 0.0 | +0.0% |
| `-O0` compile fmt, CPU s | 0.2 | 0.2 | -11.4% |
| `-O0` compile nbody, CPU s | 0.2 | 0.2 | -13.9% |
| `-O3` compile arc-rc, CPU s | 0.5 | 0.4 | -15.8% |
| arc-rc arc_alloc, CPU ms | 6.7 | 6.0 | -10.5% |
| arc-rc arc_alloc_slice, CPU ms | 40.2 | 36.0 | -10.4% |
| arc-rc arc_decrement, CPU ms | 0.5 | 0.3 | -34.1% |
| arc-rc arc_deref, CPU ms | 0.2 | 0.0 | -90.2% |
| arc-rc arc_deref_slice, CPU ms | 0.3 | 0.2 | -50.2% |
| arc-rc arc_downgrade_upgrade, CPU ms | 2.6 | 2.3 | -11.1% |
| arc-rc arc_increment, CPU ms | 1.2 | 1.4 | +20.3% |
| arc-rc rc_alloc, CPU ms | 6.7 | 5.8 | -13.7% |
| arc-rc rc_decrement, CPU ms | 0.4 | 0.5 | +25.7% |
| arc-rc rc_deref, CPU ms | 0.3 | 0.0 | -87.4% |
| arc-rc rc_deref_slice, CPU ms | 0.2 | 0.0 | -89.7% |
| arc-rc rc_downgrade_upgrade, CPU ms | 2.9 | 2.4 | -18.0% |
| bufreader bufreader_snappy, CPU ms | 115.5 | 100.7 | -12.8% |
| compression brotli-decompress, CPU ms | 407.0 | 290.1 | -28.7% |
| `-O3` compile css, CPU s | 56.7 | 63.7 | +12.2% |
| css css-parse-fb, CPU ms | 304.6 | 254.7 | -16.4% |
| `-O3` compile fmt, CPU s | 0.4 | 0.3 | -11.1% |
| hashmap hashmap_find_1m, CPU ms | 53.4 | 41.0 | -23.2% |
| hashmap hashmap_find_misses_1m, CPU ms | 39.6 | 34.4 | -13.0% |
| hashmap hashmap_insert_1m, CPU ms | 22.7 | 18.0 | -20.5% |
| hashmap hashmap_iterate_1m, CPU ms | 2.9 | 3.4 | +17.3% |
| hashmap hashmap_remove_1m, CPU ms | 86.7 | 66.9 | -22.8% |
| `-O3` compile nbody, CPU s | 0.4 | 0.3 | -15.7% |
| nes pinky-nes15, CPU ms | 581.5 | 476.9 | -18.0% |
| parsing nom-json, CPU ms | 339.1 | 237.4 | -30.0% |
| svg svg-render-1, CPU ms | 473.5 | 320.8 | -32.2% |
| text-search regex-capture-1, CPU ms | 37.1 | 29.8 | -19.7% |

29 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.23 | 0.95 | 0.6 | 0.6 |
| bufreader | 4 | 0.47 | 0.48 | 0.98 | 0.8 | 0.8 |
| compression | 12 | 2.91 | 4.97 | 0.58 | 2.7 | 4.3 |
| css | 101 | 29.77 | 57.97 | 0.51 | 15.8 | 27.7 |
| fmt | 2 | 0.21 | 0.19 | 1.09 | 0.5 | 0.5 |
| hashmap | 11 | 0.96 | 1.40 | 0.69 | 1.1 | 1.3 |
| nbody | 2 | 0.20 | 0.20 | 1.00 | 0.5 | 0.5 |
| nes | 9 | 0.69 | 1.13 | 0.61 | 1.0 | 1.3 |
| parsing | 5 | 0.79 | 1.63 | 0.48 | 1.0 | 1.8 |
| raytracer | 9 | 0.96 | 0.96 | 1.00 | 3.3 | 3.2 |
| svg | 60 | 10.61 | 23.78 | 0.45 | 6.3 | 8.1 |
| text-search | 13 | 3.41 | 6.57 | 0.52 | 2.7 | 4.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.38 | 0.58 | 0.65 | 0.8 | 1.0 |
| bufreader | 4 | 0.67 | 0.86 | 0.78 | 1.0 | 1.1 |
| compression | 12 | 7.54 | 15.96 | 0.47 | 6.2 | 12.3 |
| css | 101 | 63.67 | 100.25 | 0.64 | 45.8 | 62.6 |
| fmt | 2 | 0.32 | 0.39 | 0.82 | 0.6 | 0.7 |
| hashmap | 11 | 1.16 | 1.82 | 0.64 | 1.3 | 1.6 |
| nbody | 2 | 0.32 | 0.43 | 0.74 | 0.6 | 0.7 |
| nes | 9 | 1.19 | 2.03 | 0.58 | 1.4 | 2.0 |
| parsing | 5 | 1.37 | 2.93 | 0.47 | 1.5 | 2.8 |
| raytracer | 9 | 1.11 | 1.26 | 0.88 | 3.4 | 3.4 |
| svg | 60 | 25.83 | 55.79 | 0.46 | 10.8 | 17.8 |
| text-search | 13 | 9.15 | 17.05 | 0.54 | 5.5 | 9.2 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.31× | 0 | 16 |
| bufreader | 0.95× | 1 | 0 |
| compression | 1.01× | 2 | 0 |
| css | 1.18× | 0 | 1 |
| fmt | 1.07× | 2 | 0 |
| hashmap | 0.93× | 1 | 4 |
| nbody | 0.99× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.21× | 0 | 1 |
| raytracer | 0.99× | 0 | 1 |
| svg | 0.99× | 1 | 1 |
| text-search | 0.92× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.98 | 6.77 | 0.88 | unverified |
| arc-rc: arc_alloc_slice | 36.03 | 36.48 | 0.99 | unverified |
| arc-rc: arc_decrement | 0.31 | 0.47 | 0.67 | unverified |
| arc-rc: arc_deref | 0.02 | 0.04 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.15 | 0.15 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.35 | 2.55 | 0.92 | unverified |
| arc-rc: arc_drop | 7.67 | 8.60 | 0.89 | unverified |
| arc-rc: arc_increment | 1.43 | 1.37 | 1.04 | unverified |
| arc-rc: rc_alloc | 5.79 | 6.74 | 0.86 | unverified |
| arc-rc: rc_alloc_slice | 37.37 | 37.45 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.47 | 0.47 | 1.01 | unverified |
| arc-rc: rc_deref | 0.04 | 0.08 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.15 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.40 | 2.49 | 0.96 | unverified |
| arc-rc: rc_drop | 7.57 | 8.72 | 0.87 | unverified |
| arc-rc: rc_increment | 1.52 | 1.37 | 1.11 | unverified |
| bufreader: bufreader_snappy | 100.72 | 95.91 | 1.05 | verified |
| compression: brotli-compress | 862.74 | 879.88 | 0.98 | verified |
| compression: brotli-decompress | 290.13 | 291.70 | 0.99 | verified |
| css: css-parse-fb | 254.74 | 301.02 | 0.85 | unverified |
| fmt: fmt-debug-derive | 338.21 | 378.37 | 0.89 | verified |
| fmt: fmt-write-str | 637.20 | 652.02 | 0.98 | verified |
| hashmap: hashmap_find_1m | 41.04 | 39.33 | 1.04 | unverified |
| hashmap: hashmap_find_misses_1m | 34.44 | 33.87 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 18.01 | 17.29 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 3.40 | 3.03 | 1.12 | verified |
| hashmap: hashmap_remove_1m | 66.94 | 56.92 | 1.18 | unverified |
| nbody: nbody_5k | 1,431.27 | 1,419.77 | 1.01 | unverified |
| nes: pinky-nes15 | 476.85 | 499.56 | 0.95 | unverified |
| parsing: nom-json | 237.39 | 287.48 | 0.83 | unverified |
| raytracer: raytracer | 1,298.53 | 1,280.85 | 1.01 | unverified |
| svg: svg-parse-1 | 813.19 | 852.71 | 0.95 | unverified |
| svg: svg-render-1 | 320.84 | 298.37 | 1.08 | verified |
| text-search: regex-capture-1 | 29.76 | 24.10 | 1.24 | verified |
| text-search: regex-search-1 | 13.84 | 14.46 | 0.96 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248) · [Results](results.json)
