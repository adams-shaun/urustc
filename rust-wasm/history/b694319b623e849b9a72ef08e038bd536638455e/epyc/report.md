# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.52× |
| Compiling at `-O3` | 1.73× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `67b440b29` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.525× | 1.515× | -0.7% |
| Compiling at `-O3` | 1.692× | 1.732× | +2.4% |
| Generated code at `-O3` | 1.003× | 1.010× | +0.6% |
| Standard library, CPU s | 0.0 | 0.0 | -6.2% |
| `-O0` compile raytracer, CPU s | 0.7 | 0.6 | -11.5% |
| arc-rc arc_increment, CPU ms | 0.5 | 0.6 | +14.0% |
| arc-rc rc_decrement, CPU ms | 0.2 | 0.2 | -26.2% |
| arc-rc rc_increment, CPU ms | 0.5 | 0.5 | +11.7% |
| compression brotli-decompress, CPU ms | 145.0 | 214.0 | +47.6% |
| `-O3` compile css, CPU s | 58.1 | 44.6 | -23.2% |
| hashmap hashmap_find_1m, CPU ms | 48.5 | 43.1 | -11.2% |
| hashmap hashmap_remove_1m, CPU ms | 86.3 | 73.5 | -14.8% |
| raytracer raytracer, CPU ms | 801.1 | 683.8 | -14.6% |
| text-search regex-capture-1, CPU ms | 16.5 | 19.4 | +17.3% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.16 | 0.84 | 0.4 | 0.4 |
| bufreader | 4 | 0.27 | 0.31 | 0.88 | 0.5 | 0.5 |
| compression | 12 | 1.89 | 3.39 | 0.56 | 1.8 | 2.8 |
| css | 101 | 18.48 | 35.56 | 0.52 | 10.0 | 17.6 |
| fmt | 2 | 0.13 | 0.13 | 0.99 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 0.88 | 0.66 | 0.8 | 0.9 |
| nbody | 2 | 0.12 | 0.14 | 0.90 | 0.3 | 0.4 |
| nes | 9 | 0.42 | 0.72 | 0.58 | 0.7 | 0.9 |
| parsing | 5 | 0.46 | 1.03 | 0.44 | 0.6 | 1.1 |
| raytracer | 9 | 0.58 | 0.62 | 0.94 | 1.9 | 1.9 |
| svg | 60 | 6.36 | 14.62 | 0.43 | 4.1 | 5.2 |
| text-search | 13 | 2.13 | 4.19 | 0.51 | 1.8 | 2.6 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.39 | 0.60 | 0.5 | 0.7 |
| bufreader | 4 | 0.42 | 0.58 | 0.72 | 0.6 | 0.8 |
| compression | 12 | 4.87 | 11.00 | 0.44 | 4.0 | 8.6 |
| css | 101 | 44.57 | 75.72 | 0.59 | 32.8 | 49.6 |
| fmt | 2 | 0.22 | 0.30 | 0.75 | 0.5 | 0.5 |
| hashmap | 11 | 0.79 | 1.28 | 0.62 | 0.9 | 1.2 |
| nbody | 2 | 0.22 | 0.33 | 0.66 | 0.4 | 0.6 |
| nes | 9 | 0.76 | 1.44 | 0.53 | 1.0 | 1.4 |
| parsing | 5 | 0.88 | 2.21 | 0.40 | 1.0 | 2.1 |
| raytracer | 9 | 0.78 | 0.88 | 0.90 | 2.1 | 2.2 |
| svg | 60 | 16.93 | 39.87 | 0.42 | 7.4 | 13.0 |
| text-search | 13 | 6.19 | 12.42 | 0.50 | 3.8 | 6.6 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.29× | 0 | 16 |
| bufreader | 0.84× | 1 | 0 |
| compression | 0.86× | 2 | 0 |
| css | 1.18× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.99× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.21× | 0 | 1 |
| raytracer | 0.96× | 0 | 1 |
| svg | 0.97× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.03 | 3.59 | 0.84 | unverified |
| arc-rc: arc_alloc_slice | 27.21 | 26.70 | 1.02 | unverified |
| arc-rc: arc_decrement | 0.17 | 0.22 | 0.75 | unverified |
| arc-rc: arc_deref | 0.01 | 0.03 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.11 | 0.11 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.07 | 1.01 | 1.07 | unverified |
| arc-rc: arc_drop | 4.54 | 4.69 | 0.97 | unverified |
| arc-rc: arc_increment | 0.56 | 0.58 | 0.96 | unverified |
| arc-rc: rc_alloc | 3.02 | 3.49 | 0.87 | unverified |
| arc-rc: rc_alloc_slice | 26.81 | 22.75 | 1.18 | unverified |
| arc-rc: rc_decrement | 0.17 | 0.22 | 0.77 | unverified |
| arc-rc: rc_deref | 0.01 | 0.03 | 0.49 | unverified |
| arc-rc: rc_deref_slice | 0.01 | 0.11 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.97 | 0.86 | 1.12 | unverified |
| arc-rc: rc_drop | 4.60 | 4.75 | 0.97 | unverified |
| arc-rc: rc_increment | 0.55 | 0.59 | 0.93 | unverified |
| bufreader: bufreader_snappy | 56.96 | 48.11 | 1.18 | verified |
| compression: brotli-compress | 559.57 | 536.07 | 1.04 | verified |
| compression: brotli-decompress | 214.00 | 165.26 | 1.29 | verified |
| css: css-parse-fb | 153.65 | 180.93 | 0.85 | unverified |
| fmt: fmt-debug-derive | 196.89 | 179.79 | 1.10 | verified |
| fmt: fmt-write-str | 365.87 | 347.59 | 1.05 | verified |
| hashmap: hashmap_find_1m | 43.12 | 41.33 | 1.04 | unverified |
| hashmap: hashmap_find_misses_1m | 29.48 | 32.28 | 0.91 | unverified |
| hashmap: hashmap_insert_1m | 12.26 | 13.04 | 0.94 | unverified |
| hashmap: hashmap_iterate_1m | 1.64 | 1.67 | 0.98 | verified |
| hashmap: hashmap_remove_1m | 73.51 | 62.68 | 1.17 | unverified |
| nbody: nbody_5k | 964.00 | 962.90 | 1.00 | unverified |
| nes: pinky-nes15 | 283.48 | 298.26 | 0.95 | unverified |
| parsing: nom-json | 142.78 | 172.35 | 0.83 | unverified |
| raytracer: raytracer | 683.77 | 654.14 | 1.05 | unverified |
| svg: svg-parse-1 | 473.22 | 510.16 | 0.93 | unverified |
| svg: svg-render-1 | 207.86 | 181.59 | 1.14 | verified |
| text-search: regex-capture-1 | 19.37 | 17.80 | 1.09 | verified |
| text-search: regex-search-1 | 9.95 | 9.41 | 1.06 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523) · [Results](results.json)
