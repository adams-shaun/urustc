# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.51× |
| Compiling at `-O3` | 1.77× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on Intel(R) Xeon(R) 6973P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.16 | 0.19 | 0.84 | 0.5 | 0.5 |
| bufreader | 4 | 0.36 | 0.39 | 0.93 | 0.6 | 0.6 |
| compression | 12 | 2.51 | 4.16 | 0.60 | 2.3 | 3.6 |
| css | 101 | 21.39 | 45.56 | 0.47 | 12.1 | 22.5 |
| fmt | 2 | 0.15 | 0.15 | 1.03 | 0.4 | 0.4 |
| hashmap | 11 | 0.70 | 1.09 | 0.64 | 0.8 | 1.0 |
| nbody | 2 | 0.15 | 0.18 | 0.87 | 0.4 | 0.4 |
| nes | 9 | 0.52 | 0.93 | 0.56 | 0.8 | 1.1 |
| parsing | 5 | 0.63 | 1.32 | 0.47 | 0.8 | 1.4 |
| raytracer | 9 | 0.74 | 0.73 | 1.01 | 2.2 | 2.1 |
| svg | 60 | 7.30 | 18.06 | 0.40 | 4.6 | 6.2 |
| text-search | 13 | 2.67 | 5.23 | 0.51 | 2.1 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.29 | 0.46 | 0.63 | 0.6 | 0.8 |
| bufreader | 4 | 0.49 | 0.68 | 0.72 | 0.7 | 0.9 |
| compression | 12 | 5.84 | 12.69 | 0.46 | 4.8 | 9.8 |
| css | 101 | 46.39 | 80.66 | 0.58 | 34.9 | 51.9 |
| fmt | 2 | 0.24 | 0.37 | 0.65 | 0.5 | 0.6 |
| hashmap | 11 | 0.83 | 1.48 | 0.56 | 1.0 | 1.3 |
| nbody | 2 | 0.25 | 0.35 | 0.70 | 0.5 | 0.6 |
| nes | 9 | 0.83 | 1.61 | 0.52 | 1.0 | 1.6 |
| parsing | 5 | 0.98 | 2.38 | 0.41 | 1.1 | 2.3 |
| raytracer | 9 | 0.79 | 1.07 | 0.73 | 2.3 | 2.5 |
| svg | 60 | 18.44 | 45.35 | 0.41 | 7.8 | 14.0 |
| text-search | 13 | 7.17 | 13.58 | 0.53 | 4.3 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.24× | 0 | 16 |
| bufreader | 0.98× | 1 | 0 |
| compression | 1.00× | 2 | 0 |
| css | 1.14× | 0 | 1 |
| fmt | 1.02× | 2 | 0 |
| hashmap | 0.93× | 1 | 4 |
| nbody | 1.07× | 0 | 1 |
| nes | 1.09× | 0 | 1 |
| parsing | 1.09× | 0 | 1 |
| raytracer | 0.93× | 0 | 1 |
| svg | 0.94× | 1 | 1 |
| text-search | 1.02× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.67 | 4.04 | 0.91 | unverified |
| arc-rc: arc_alloc_slice | 74.31 | 87.37 | 0.85 | unverified |
| arc-rc: arc_decrement | 1.04 | 0.95 | 1.09 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.54 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.04 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.09 | 1.98 | 1.06 | unverified |
| arc-rc: arc_drop | 4.51 | 4.24 | 1.06 | unverified |
| arc-rc: arc_increment | 1.07 | 0.96 | 1.11 | unverified |
| arc-rc: rc_alloc | 3.77 | 4.60 | 0.82 | unverified |
| arc-rc: rc_alloc_slice | 75.80 | 84.33 | 0.90 | unverified |
| arc-rc: rc_decrement | 1.02 | 0.96 | 1.07 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.52 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.12 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.93 | 2.04 | 0.95 | unverified |
| arc-rc: rc_drop | 4.21 | 4.25 | 0.99 | unverified |
| arc-rc: rc_increment | 0.99 | 0.96 | 1.02 | unverified |
| bufreader: bufreader_snappy | 77.04 | 75.79 | 1.02 | verified |
| compression: brotli-compress | 658.42 | 652.30 | 1.01 | verified |
| compression: brotli-decompress | 242.81 | 243.88 | 1.00 | verified |
| css: css-parse-fb | 166.34 | 189.21 | 0.88 | unverified |
| fmt: fmt-debug-derive | 211.25 | 225.59 | 0.94 | verified |
| fmt: fmt-write-str | 394.84 | 385.28 | 1.02 | verified |
| hashmap: hashmap_find_1m | 30.01 | 34.98 | 0.86 | unverified |
| hashmap: hashmap_find_misses_1m | 40.75 | 37.04 | 1.10 | unverified |
| hashmap: hashmap_insert_1m | 14.61 | 13.56 | 1.08 | unverified |
| hashmap: hashmap_iterate_1m | 3.23 | 3.32 | 0.97 | verified |
| hashmap: hashmap_remove_1m | 71.47 | 50.08 | 1.43 | unverified |
| nbody: nbody_5k | 1,014.57 | 1,081.47 | 0.94 | unverified |
| nes: pinky-nes15 | 288.96 | 314.46 | 0.92 | unverified |
| parsing: nom-json | 165.51 | 180.36 | 0.92 | unverified |
| raytracer: raytracer | 736.65 | 688.69 | 1.07 | unverified |
| svg: svg-parse-1 | 574.89 | 563.78 | 1.02 | unverified |
| svg: svg-render-1 | 219.11 | 198.57 | 1.10 | verified |
| text-search: regex-capture-1 | 23.54 | 22.95 | 1.03 | verified |
| text-search: regex-search-1 | 11.28 | 12.02 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
