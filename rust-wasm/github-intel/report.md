# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.54× |
| Compiling at `-O3` | 1.74× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.512× | 1.543× | +2.0% |
| Compiling at `-O3` | 1.651× | 1.739× | +5.4% |
| Generated code at `-O3` | 0.989× | 1.029× | +4.0% |
| Standard library, CPU s | 0.0 | 0.0 | -1.1% |
| `-O3` compile arc-rc, CPU s | 0.3 | 0.3 | -11.5% |
| `-O3` compile css, CPU s | 53.1 | 43.8 | -17.5% |
| css css-parse-fb, CPU ms | 167.9 | 148.7 | -11.5% |
| hashmap hashmap_insert_1m, CPU ms | 13.8 | 12.3 | -10.7% |

55 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.15 | 0.17 | 0.88 | 0.4 | 0.5 |
| bufreader | 4 | 0.31 | 0.34 | 0.92 | 0.5 | 0.5 |
| compression | 12 | 2.02 | 3.55 | 0.57 | 2.0 | 3.1 |
| css | 101 | 18.52 | 39.48 | 0.47 | 10.5 | 19.5 |
| fmt | 2 | 0.13 | 0.13 | 0.96 | 0.3 | 0.4 |
| hashmap | 11 | 0.60 | 0.99 | 0.61 | 0.8 | 0.9 |
| nbody | 2 | 0.14 | 0.15 | 0.96 | 0.4 | 0.4 |
| nes | 9 | 0.44 | 0.83 | 0.53 | 0.7 | 1.0 |
| parsing | 5 | 0.53 | 1.20 | 0.44 | 0.7 | 1.3 |
| raytracer | 9 | 0.61 | 0.65 | 0.93 | 2.2 | 2.1 |
| svg | 60 | 6.66 | 16.02 | 0.42 | 4.2 | 5.6 |
| text-search | 13 | 2.28 | 4.64 | 0.49 | 1.9 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.27 | 0.46 | 0.58 | 0.5 | 0.8 |
| bufreader | 4 | 0.48 | 0.67 | 0.72 | 0.7 | 0.9 |
| compression | 12 | 5.80 | 12.23 | 0.47 | 4.8 | 9.6 |
| css | 101 | 43.83 | 74.40 | 0.59 | 33.4 | 48.4 |
| fmt | 2 | 0.21 | 0.30 | 0.71 | 0.4 | 0.5 |
| hashmap | 11 | 0.74 | 1.31 | 0.56 | 0.9 | 1.2 |
| nbody | 2 | 0.22 | 0.34 | 0.66 | 0.4 | 0.6 |
| nes | 9 | 0.77 | 1.45 | 0.53 | 1.0 | 1.4 |
| parsing | 5 | 0.92 | 2.24 | 0.41 | 1.0 | 2.2 |
| raytracer | 9 | 0.70 | 0.84 | 0.83 | 2.2 | 2.2 |
| svg | 60 | 17.57 | 40.34 | 0.44 | 7.4 | 12.6 |
| text-search | 13 | 6.69 | 12.59 | 0.53 | 4.0 | 6.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.27× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.09× | 0 | 1 |
| parsing | 1.09× | 0 | 1 |
| raytracer | 0.94× | 0 | 1 |
| svg | 0.93× | 1 | 1 |
| text-search | 1.03× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.78 | 4.00 | 0.95 | unverified |
| arc-rc: arc_alloc_slice | 46.03 | 50.33 | 0.91 | unverified |
| arc-rc: arc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.99 | 2.07 | 0.96 | unverified |
| arc-rc: arc_drop | 4.44 | 4.44 | 1.00 | unverified |
| arc-rc: arc_increment | 1.04 | 1.01 | 1.03 | unverified |
| arc-rc: rc_alloc | 3.60 | 3.97 | 0.91 | unverified |
| arc-rc: rc_alloc_slice | 47.08 | 52.37 | 0.90 | unverified |
| arc-rc: rc_decrement | 0.96 | 0.97 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.51 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.13 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.01 | 1.99 | 1.01 | unverified |
| arc-rc: rc_drop | 4.40 | 4.53 | 0.97 | unverified |
| arc-rc: rc_increment | 1.03 | 1.01 | 1.02 | unverified |
| bufreader: bufreader_snappy | 77.34 | 76.50 | 1.01 | verified |
| compression: brotli-compress | 662.96 | 657.69 | 1.01 | verified |
| compression: brotli-decompress | 246.46 | 245.78 | 1.00 | verified |
| css: css-parse-fb | 148.67 | 173.49 | 0.86 | unverified |
| fmt: fmt-debug-derive | 210.90 | 202.33 | 1.04 | verified |
| fmt: fmt-write-str | 390.26 | 349.08 | 1.12 | verified |
| hashmap: hashmap_find_1m | 21.21 | 19.93 | 1.06 | unverified |
| hashmap: hashmap_find_misses_1m | 21.97 | 23.19 | 0.95 | unverified |
| hashmap: hashmap_insert_1m | 12.33 | 11.74 | 1.05 | unverified |
| hashmap: hashmap_iterate_1m | 2.21 | 2.50 | 0.88 | verified |
| hashmap: hashmap_remove_1m | 36.29 | 29.20 | 1.24 | unverified |
| nbody: nbody_5k | 1,035.58 | 1,036.14 | 1.00 | unverified |
| nes: pinky-nes15 | 302.14 | 327.93 | 0.92 | unverified |
| parsing: nom-json | 160.60 | 175.65 | 0.91 | unverified |
| raytracer: raytracer | 754.78 | 708.86 | 1.06 | unverified |
| svg: svg-parse-1 | 562.69 | 555.83 | 1.01 | unverified |
| svg: svg-render-1 | 224.53 | 196.63 | 1.14 | verified |
| text-search: regex-capture-1 | 24.36 | 24.02 | 1.01 | verified |
| text-search: regex-search-1 | 10.78 | 11.66 | 0.92 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
