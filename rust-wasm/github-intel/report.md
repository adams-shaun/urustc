# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.55× |
| Compiling at `-O3` | 1.72× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.543× | 1.548× | +0.3% |
| Compiling at `-O3` | 1.739× | 1.724× | -0.8% |
| Generated code at `-O3` | 1.029× | 1.026× | -0.2% |
| Standard library, CPU s | 0.0 | 0.0 | +1.1% |
| hashmap hashmap_find_1m, CPU ms | 21.2 | 24.9 | +17.2% |
| hashmap hashmap_find_misses_1m, CPU ms | 22.0 | 27.3 | +24.2% |
| hashmap hashmap_remove_1m, CPU ms | 36.3 | 46.7 | +28.7% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.17 | 0.86 | 0.4 | 0.5 |
| bufreader | 4 | 0.31 | 0.35 | 0.88 | 0.5 | 0.6 |
| compression | 12 | 1.99 | 3.60 | 0.55 | 1.9 | 3.1 |
| css | 101 | 18.26 | 39.55 | 0.46 | 10.4 | 19.7 |
| fmt | 2 | 0.14 | 0.13 | 1.02 | 0.3 | 0.4 |
| hashmap | 11 | 0.62 | 0.96 | 0.64 | 0.8 | 0.9 |
| nbody | 2 | 0.14 | 0.15 | 0.93 | 0.4 | 0.4 |
| nes | 9 | 0.45 | 0.81 | 0.55 | 0.7 | 1.0 |
| parsing | 5 | 0.51 | 1.19 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.59 | 0.66 | 0.90 | 2.1 | 2.1 |
| svg | 60 | 6.64 | 15.93 | 0.42 | 4.2 | 5.6 |
| text-search | 13 | 2.27 | 4.59 | 0.50 | 1.8 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.46 | 0.58 | 0.5 | 0.7 |
| bufreader | 4 | 0.50 | 0.67 | 0.75 | 0.7 | 0.9 |
| compression | 12 | 5.69 | 12.20 | 0.47 | 4.7 | 9.5 |
| css | 101 | 44.23 | 74.02 | 0.60 | 33.6 | 48.2 |
| fmt | 2 | 0.22 | 0.30 | 0.73 | 0.4 | 0.5 |
| hashmap | 11 | 0.76 | 1.34 | 0.57 | 0.9 | 1.2 |
| nbody | 2 | 0.23 | 0.35 | 0.67 | 0.5 | 0.6 |
| nes | 9 | 0.82 | 1.50 | 0.54 | 1.0 | 1.5 |
| parsing | 5 | 0.95 | 2.30 | 0.41 | 1.1 | 2.2 |
| raytracer | 9 | 0.73 | 0.89 | 0.81 | 2.3 | 2.3 |
| svg | 60 | 17.90 | 40.99 | 0.44 | 7.7 | 12.9 |
| text-search | 13 | 6.73 | 12.60 | 0.53 | 4.0 | 6.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.26× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.07× | 0 | 1 |
| parsing | 1.09× | 0 | 1 |
| raytracer | 0.94× | 0 | 1 |
| svg | 0.93× | 1 | 1 |
| text-search | 1.03× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.71 | 4.00 | 0.93 | unverified |
| arc-rc: arc_alloc_slice | 45.99 | 50.60 | 0.91 | unverified |
| arc-rc: arc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.98 | 2.07 | 0.96 | unverified |
| arc-rc: arc_drop | 4.39 | 4.41 | 1.00 | unverified |
| arc-rc: arc_increment | 1.06 | 1.01 | 1.05 | unverified |
| arc-rc: rc_alloc | 3.59 | 3.98 | 0.90 | unverified |
| arc-rc: rc_alloc_slice | 47.72 | 52.35 | 0.91 | unverified |
| arc-rc: rc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.51 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.13 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.01 | 1.98 | 1.02 | unverified |
| arc-rc: rc_drop | 4.38 | 4.44 | 0.99 | unverified |
| arc-rc: rc_increment | 1.04 | 1.01 | 1.04 | unverified |
| bufreader: bufreader_snappy | 76.26 | 76.36 | 1.00 | verified |
| compression: brotli-compress | 665.79 | 656.17 | 1.01 | verified |
| compression: brotli-decompress | 247.85 | 247.30 | 1.00 | verified |
| css: css-parse-fb | 148.63 | 174.08 | 0.85 | unverified |
| fmt: fmt-debug-derive | 211.80 | 203.58 | 1.04 | verified |
| fmt: fmt-write-str | 391.28 | 350.72 | 1.12 | verified |
| hashmap: hashmap_find_1m | 24.86 | 23.32 | 1.07 | unverified |
| hashmap: hashmap_find_misses_1m | 27.28 | 29.12 | 0.94 | unverified |
| hashmap: hashmap_insert_1m | 12.41 | 11.82 | 1.05 | unverified |
| hashmap: hashmap_iterate_1m | 2.42 | 2.69 | 0.90 | verified |
| hashmap: hashmap_remove_1m | 46.69 | 34.90 | 1.34 | unverified |
| nbody: nbody_5k | 1,040.18 | 1,039.38 | 1.00 | unverified |
| nes: pinky-nes15 | 302.15 | 323.13 | 0.94 | unverified |
| parsing: nom-json | 161.69 | 176.50 | 0.92 | unverified |
| raytracer: raytracer | 756.20 | 711.35 | 1.06 | unverified |
| svg: svg-parse-1 | 562.60 | 551.77 | 1.02 | unverified |
| svg: svg-render-1 | 224.67 | 196.95 | 1.14 | verified |
| text-search: regex-capture-1 | 24.51 | 24.06 | 1.02 | verified |
| text-search: regex-search-1 | 10.82 | 11.61 | 0.93 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
