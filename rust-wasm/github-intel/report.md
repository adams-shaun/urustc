# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.47× |
| Compiling at `-O3` | 1.66× |
| Generated code at `-O3` | 0.87× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2b1a413ea` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.23 | 0.93 | 0.6 | 0.6 |
| bufreader | 4 | 0.45 | 0.47 | 0.95 | 0.8 | 0.8 |
| compression | 12 | 2.95 | 5.01 | 0.59 | 2.8 | 4.4 |
| css | 101 | 27.26 | 56.18 | 0.49 | 15.4 | 27.3 |
| fmt | 2 | 0.21 | 0.19 | 1.10 | 0.5 | 0.5 |
| hashmap | 11 | 0.88 | 1.38 | 0.64 | 1.1 | 1.3 |
| nbody | 2 | 0.22 | 0.21 | 1.04 | 0.5 | 0.5 |
| nes | 9 | 0.63 | 1.16 | 0.55 | 1.0 | 1.3 |
| parsing | 5 | 0.77 | 1.70 | 0.45 | 1.0 | 1.8 |
| raytracer | 9 | 0.90 | 0.92 | 0.98 | 3.0 | 2.9 |
| svg | 60 | 9.70 | 22.57 | 0.43 | 6.0 | 7.9 |
| text-search | 13 | 3.40 | 6.46 | 0.53 | 2.7 | 4.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.43 | 0.62 | 0.69 | 0.8 | 1.0 |
| bufreader | 4 | 0.68 | 0.90 | 0.75 | 1.0 | 1.2 |
| compression | 12 | 7.53 | 17.01 | 0.44 | 6.3 | 13.1 |
| css | 101 | 55.51 | 102.48 | 0.54 | 39.9 | 65.7 |
| fmt | 2 | 0.33 | 0.41 | 0.81 | 0.6 | 0.7 |
| hashmap | 11 | 1.09 | 1.86 | 0.59 | 1.3 | 1.7 |
| nbody | 2 | 0.35 | 0.45 | 0.78 | 0.6 | 0.8 |
| nes | 9 | 1.09 | 2.05 | 0.53 | 1.4 | 2.0 |
| parsing | 5 | 1.35 | 3.10 | 0.44 | 1.5 | 3.0 |
| raytracer | 9 | 1.04 | 1.21 | 0.86 | 3.1 | 3.1 |
| svg | 60 | 25.00 | 56.38 | 0.44 | 10.5 | 17.8 |
| text-search | 13 | 9.64 | 17.50 | 0.55 | 5.6 | 9.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.81× | 0 | 16 |
| bufreader | 0.89× | 1 | 0 |
| compression | 0.80× | 2 | 0 |
| css | 0.96× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.81× | 0 | 1 |
| parsing | 0.72× | 0 | 1 |
| raytracer | 0.85× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.96× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 7.59 | 6.89 | 1.10 | unverified |
| arc-rc: arc_alloc_slice | 87.94 | 86.19 | 1.02 | unverified |
| arc-rc: arc_decrement | 1.24 | 1.24 | 1.00 | unverified |
| arc-rc: arc_deref | 0.17 | 0.04 | 3.99 | unverified |
| arc-rc: arc_deref_slice | 0.33 | 0.17 | 2.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.57 | 2.67 | 0.96 | unverified |
| arc-rc: arc_drop | 6.36 | 6.38 | 1.00 | unverified |
| arc-rc: arc_increment | 1.24 | 1.27 | 0.98 | unverified |
| arc-rc: rc_alloc | 6.26 | 6.94 | 0.90 | unverified |
| arc-rc: rc_alloc_slice | 85.67 | 84.69 | 1.01 | unverified |
| arc-rc: rc_decrement | 1.25 | 1.24 | 1.00 | unverified |
| arc-rc: rc_deref | 0.33 | 0.08 | 4.00 | unverified |
| arc-rc: rc_deref_slice | 0.17 | 0.17 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.58 | 2.65 | 0.97 | unverified |
| arc-rc: rc_drop | 6.64 | 6.76 | 0.98 | unverified |
| arc-rc: rc_increment | 1.35 | 1.27 | 1.07 | unverified |
| bufreader: bufreader_snappy | 109.04 | 97.19 | 1.12 | verified |
| compression: brotli-compress | 973.05 | 944.16 | 1.03 | verified |
| compression: brotli-decompress | 469.43 | 312.51 | 1.50 | verified |
| css: css-parse-fb | 266.56 | 256.13 | 1.04 | unverified |
| fmt: fmt-debug-derive | 290.92 | 276.47 | 1.05 | verified |
| fmt: fmt-write-str | 522.03 | 479.59 | 1.09 | verified |
| hashmap: hashmap_find_1m | 48.45 | 43.38 | 1.12 | unverified |
| hashmap: hashmap_find_misses_1m | 40.05 | 40.50 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 16.59 | 17.65 | 0.94 | unverified |
| hashmap: hashmap_iterate_1m | 4.14 | 4.47 | 0.92 | verified |
| hashmap: hashmap_remove_1m | 87.07 | 64.97 | 1.34 | unverified |
| nbody: nbody_5k | 1,346.34 | 1,347.30 | 1.00 | unverified |
| nes: pinky-nes15 | 513.08 | 416.45 | 1.23 | unverified |
| parsing: nom-json | 339.60 | 245.93 | 1.38 | unverified |
| raytracer: raytracer | 1,096.32 | 932.75 | 1.18 | unverified |
| svg: svg-parse-1 | 817.38 | 806.29 | 1.01 | unverified |
| svg: svg-render-1 | 400.26 | 265.96 | 1.50 | verified |
| text-search: regex-capture-1 | 32.67 | 31.16 | 1.05 | verified |
| text-search: regex-search-1 | 16.13 | 15.46 | 1.04 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
