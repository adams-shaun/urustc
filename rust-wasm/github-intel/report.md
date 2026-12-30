# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.49× |
| Compiling at `-O3` | 1.67× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.21 | 0.23 | 0.90 | 0.6 | 0.6 |
| bufreader | 4 | 0.42 | 0.45 | 0.91 | 0.7 | 0.7 |
| compression | 12 | 2.84 | 4.95 | 0.57 | 2.7 | 4.3 |
| css | 101 | 27.47 | 55.03 | 0.50 | 15.1 | 26.6 |
| fmt | 2 | 0.18 | 0.18 | 1.00 | 0.5 | 0.5 |
| hashmap | 11 | 0.90 | 1.35 | 0.67 | 1.1 | 1.2 |
| nbody | 2 | 0.19 | 0.19 | 0.97 | 0.5 | 0.5 |
| nes | 9 | 0.60 | 1.10 | 0.55 | 0.9 | 1.3 |
| parsing | 5 | 0.73 | 1.61 | 0.45 | 0.9 | 1.7 |
| raytracer | 9 | 0.86 | 0.89 | 0.97 | 2.9 | 2.8 |
| svg | 60 | 9.67 | 22.36 | 0.43 | 5.9 | 7.8 |
| text-search | 13 | 3.27 | 6.38 | 0.51 | 2.6 | 3.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.36 | 0.59 | 0.62 | 0.7 | 1.0 |
| bufreader | 4 | 0.64 | 0.87 | 0.74 | 0.9 | 1.1 |
| compression | 12 | 7.53 | 16.07 | 0.47 | 6.2 | 12.6 |
| css | 101 | 59.69 | 98.34 | 0.61 | 44.2 | 62.1 |
| fmt | 2 | 0.29 | 0.38 | 0.76 | 0.6 | 0.7 |
| hashmap | 11 | 1.08 | 1.79 | 0.60 | 1.2 | 1.6 |
| nbody | 2 | 0.31 | 0.44 | 0.71 | 0.6 | 0.7 |
| nes | 9 | 1.05 | 1.95 | 0.54 | 1.3 | 1.9 |
| parsing | 5 | 1.30 | 2.91 | 0.45 | 1.5 | 2.9 |
| raytracer | 9 | 0.99 | 1.16 | 0.86 | 3.0 | 3.0 |
| svg | 60 | 24.72 | 54.87 | 0.45 | 10.3 | 17.3 |
| text-search | 13 | 8.92 | 17.07 | 0.52 | 5.4 | 8.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.24× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.97× | 2 | 0 |
| css | 1.11× | 0 | 1 |
| fmt | 0.90× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.03× | 0 | 1 |
| parsing | 1.12× | 0 | 1 |
| raytracer | 1.00× | 0 | 1 |
| svg | 0.98× | 1 | 1 |
| text-search | 0.98× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.52 | 6.73 | 0.97 | unverified |
| arc-rc: arc_alloc_slice | 69.58 | 71.35 | 0.98 | unverified |
| arc-rc: arc_decrement | 1.00 | 0.99 | 1.01 | unverified |
| arc-rc: arc_deref | 0.02 | 0.04 | 0.49 | unverified |
| arc-rc: arc_deref_slice | 0.16 | 0.16 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.19 | 2.40 | 0.91 | unverified |
| arc-rc: arc_drop | 6.13 | 6.27 | 0.98 | unverified |
| arc-rc: arc_increment | 1.22 | 1.11 | 1.10 | unverified |
| arc-rc: rc_alloc | 6.28 | 6.42 | 0.98 | unverified |
| arc-rc: rc_alloc_slice | 68.91 | 70.92 | 0.97 | unverified |
| arc-rc: rc_decrement | 1.15 | 1.02 | 1.13 | unverified |
| arc-rc: rc_deref | 0.04 | 0.07 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.16 | 0.12 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.19 | 2.16 | 1.01 | unverified |
| arc-rc: rc_drop | 6.30 | 6.22 | 1.01 | unverified |
| arc-rc: rc_increment | 1.23 | 1.11 | 1.10 | unverified |
| bufreader: bufreader_snappy | 93.13 | 95.41 | 0.98 | verified |
| compression: brotli-compress | 951.80 | 922.74 | 1.03 | verified |
| compression: brotli-decompress | 316.65 | 309.82 | 1.02 | verified |
| css: css-parse-fb | 240.58 | 266.41 | 0.90 | unverified |
| fmt: fmt-debug-derive | 316.69 | 316.41 | 1.00 | verified |
| fmt: fmt-write-str | 705.86 | 572.48 | 1.23 | verified |
| hashmap: hashmap_find_1m | 46.24 | 40.22 | 1.15 | unverified |
| hashmap: hashmap_find_misses_1m | 35.63 | 37.16 | 0.96 | unverified |
| hashmap: hashmap_insert_1m | 21.65 | 24.17 | 0.90 | unverified |
| hashmap: hashmap_iterate_1m | 4.13 | 4.08 | 1.01 | verified |
| hashmap: hashmap_remove_1m | 73.28 | 59.93 | 1.22 | unverified |
| nbody: nbody_5k | 1,183.67 | 1,183.46 | 1.00 | unverified |
| nes: pinky-nes15 | 440.44 | 452.10 | 0.97 | unverified |
| parsing: nom-json | 235.98 | 263.29 | 0.90 | unverified |
| raytracer: raytracer | 1,060.01 | 1,056.74 | 1.00 | unverified |
| svg: svg-parse-1 | 788.91 | 805.84 | 0.98 | unverified |
| svg: svg-render-1 | 307.68 | 291.36 | 1.06 | verified |
| text-search: regex-capture-1 | 25.48 | 24.13 | 1.06 | verified |
| text-search: regex-search-1 | 14.54 | 14.87 | 0.98 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225) · [Results](results.json)
