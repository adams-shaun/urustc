# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.51× |
| Compiling at `-O3` | 1.65× |
| Generated code at `-O3` | 0.99× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `a39549a7a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.489× | 1.512× | +1.5% |
| Compiling at `-O3` | 1.725× | 1.651× | -4.3% |
| Generated code at `-O3` | 0.996× | 0.989× | -0.7% |
| Standard library, CPU s | 0.0 | 0.0 | -4.5% |
| `-O0` compile fmt, CPU s | 0.2 | 0.1 | -11.1% |
| arc-rc arc_alloc, CPU ms | 4.1 | 3.6 | -12.6% |
| `-O3` compile css, CPU s | 37.8 | 53.1 | +40.5% |

56 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.16 | 0.16 | 1.00 | 0.4 | 0.4 |
| bufreader | 4 | 0.32 | 0.35 | 0.91 | 0.5 | 0.6 |
| compression | 12 | 1.96 | 3.49 | 0.56 | 1.9 | 3.0 |
| css | 101 | 18.26 | 39.50 | 0.46 | 10.6 | 19.7 |
| fmt | 2 | 0.14 | 0.14 | 1.02 | 0.4 | 0.4 |
| hashmap | 11 | 0.62 | 0.98 | 0.63 | 0.8 | 0.9 |
| nbody | 2 | 0.15 | 0.15 | 1.00 | 0.4 | 0.4 |
| nes | 9 | 0.46 | 0.84 | 0.55 | 0.7 | 1.0 |
| parsing | 5 | 0.54 | 1.23 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.63 | 0.65 | 0.97 | 2.2 | 2.1 |
| svg | 60 | 6.66 | 16.33 | 0.41 | 4.2 | 5.6 |
| text-search | 13 | 2.33 | 4.69 | 0.50 | 1.9 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.30 | 0.46 | 0.65 | 0.6 | 0.8 |
| bufreader | 4 | 0.49 | 0.67 | 0.73 | 0.7 | 0.9 |
| compression | 12 | 5.75 | 12.17 | 0.47 | 4.8 | 9.5 |
| css | 101 | 53.12 | 73.95 | 0.72 | 42.6 | 48.2 |
| fmt | 2 | 0.23 | 0.30 | 0.79 | 0.4 | 0.5 |
| hashmap | 11 | 0.74 | 1.27 | 0.58 | 0.9 | 1.2 |
| nbody | 2 | 0.23 | 0.33 | 0.70 | 0.4 | 0.5 |
| nes | 9 | 0.78 | 1.48 | 0.53 | 1.0 | 1.5 |
| parsing | 5 | 0.97 | 2.23 | 0.43 | 1.1 | 2.2 |
| raytracer | 9 | 0.71 | 0.85 | 0.84 | 2.2 | 2.2 |
| svg | 60 | 18.25 | 40.03 | 0.46 | 7.6 | 12.8 |
| text-search | 13 | 6.75 | 12.60 | 0.54 | 4.1 | 6.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.27× | 0 | 16 |
| bufreader | 0.95× | 1 | 0 |
| compression | 1.01× | 2 | 0 |
| css | 1.03× | 0 | 1 |
| fmt | 0.92× | 2 | 0 |
| hashmap | 0.91× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.97× | 0 | 1 |
| parsing | 1.01× | 0 | 1 |
| raytracer | 0.93× | 0 | 1 |
| svg | 0.93× | 1 | 1 |
| text-search | 0.98× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.55 | 4.09 | 0.87 | unverified |
| arc-rc: arc_alloc_slice | 49.63 | 49.79 | 1.00 | unverified |
| arc-rc: arc_decrement | 0.92 | 0.97 | 0.95 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.51 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.01 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.98 | 2.06 | 0.96 | unverified |
| arc-rc: arc_drop | 4.28 | 4.42 | 0.97 | unverified |
| arc-rc: arc_increment | 1.05 | 1.01 | 1.03 | unverified |
| arc-rc: rc_alloc | 3.47 | 3.98 | 0.87 | unverified |
| arc-rc: rc_alloc_slice | 51.92 | 51.47 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.97 | 0.97 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.49 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.13 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.00 | 1.98 | 1.01 | unverified |
| arc-rc: rc_drop | 4.32 | 4.45 | 0.97 | unverified |
| arc-rc: rc_increment | 1.05 | 1.01 | 1.04 | unverified |
| bufreader: bufreader_snappy | 79.95 | 76.06 | 1.05 | verified |
| compression: brotli-compress | 683.22 | 658.47 | 1.04 | verified |
| compression: brotli-decompress | 232.68 | 245.23 | 0.95 | verified |
| css: css-parse-fb | 167.90 | 173.00 | 0.97 | unverified |
| fmt: fmt-debug-derive | 214.54 | 202.75 | 1.06 | verified |
| fmt: fmt-write-str | 392.90 | 349.37 | 1.12 | verified |
| hashmap: hashmap_find_1m | 21.48 | 20.28 | 1.06 | unverified |
| hashmap: hashmap_find_misses_1m | 23.64 | 22.94 | 1.03 | unverified |
| hashmap: hashmap_insert_1m | 13.80 | 11.62 | 1.19 | unverified |
| hashmap: hashmap_iterate_1m | 2.29 | 2.49 | 0.92 | verified |
| hashmap: hashmap_remove_1m | 39.10 | 28.94 | 1.35 | unverified |
| nbody: nbody_5k | 1,037.92 | 1,038.26 | 1.00 | unverified |
| nes: pinky-nes15 | 331.44 | 322.55 | 1.03 | unverified |
| parsing: nom-json | 173.68 | 175.63 | 0.99 | unverified |
| raytracer: raytracer | 766.32 | 709.39 | 1.08 | unverified |
| svg: svg-parse-1 | 540.86 | 545.85 | 0.99 | unverified |
| svg: svg-render-1 | 231.24 | 198.68 | 1.16 | verified |
| text-search: regex-capture-1 | 24.89 | 24.06 | 1.03 | verified |
| text-search: regex-search-1 | 11.53 | 11.57 | 1.00 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
