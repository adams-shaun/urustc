# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.49× |
| Compiling at `-O3` | 1.72× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.17 | 0.17 | 0.98 | 0.4 | 0.5 |
| bufreader | 4 | 0.32 | 0.34 | 0.94 | 0.5 | 0.5 |
| compression | 12 | 2.04 | 3.63 | 0.56 | 2.0 | 3.2 |
| css | 101 | 18.23 | 39.61 | 0.46 | 10.5 | 19.6 |
| fmt | 2 | 0.16 | 0.13 | 1.16 | 0.4 | 0.4 |
| hashmap | 11 | 0.62 | 0.99 | 0.63 | 0.8 | 0.9 |
| nbody | 2 | 0.15 | 0.15 | 1.00 | 0.4 | 0.4 |
| nes | 9 | 0.46 | 0.84 | 0.55 | 0.8 | 1.0 |
| parsing | 5 | 0.53 | 1.21 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 0.61 | 0.65 | 0.95 | 2.1 | 2.1 |
| svg | 60 | 6.58 | 15.85 | 0.42 | 4.3 | 5.6 |
| text-search | 13 | 2.34 | 4.63 | 0.51 | 1.9 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.29 | 0.46 | 0.64 | 0.6 | 0.7 |
| bufreader | 4 | 0.47 | 0.66 | 0.71 | 0.7 | 0.9 |
| compression | 12 | 5.69 | 12.15 | 0.47 | 4.8 | 9.4 |
| css | 101 | 37.82 | 75.86 | 0.50 | 27.6 | 49.3 |
| fmt | 2 | 0.23 | 0.30 | 0.77 | 0.4 | 0.5 |
| hashmap | 11 | 0.77 | 1.30 | 0.59 | 0.9 | 1.2 |
| nbody | 2 | 0.24 | 0.34 | 0.70 | 0.5 | 0.6 |
| nes | 9 | 0.79 | 1.52 | 0.52 | 1.0 | 1.5 |
| parsing | 5 | 0.93 | 2.29 | 0.41 | 1.0 | 2.2 |
| raytracer | 9 | 0.73 | 0.86 | 0.84 | 2.3 | 2.3 |
| svg | 60 | 18.07 | 40.73 | 0.44 | 7.6 | 12.9 |
| text-search | 13 | 6.93 | 12.79 | 0.54 | 4.0 | 6.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.24× | 0 | 16 |
| bufreader | 0.93× | 1 | 0 |
| compression | 1.00× | 2 | 0 |
| css | 1.01× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.94× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.98× | 0 | 1 |
| parsing | 1.09× | 0 | 1 |
| raytracer | 0.93× | 0 | 1 |
| svg | 0.94× | 1 | 1 |
| text-search | 1.01× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.06 | 4.03 | 1.01 | unverified |
| arc-rc: arc_alloc_slice | 50.81 | 50.11 | 1.01 | unverified |
| arc-rc: arc_decrement | 0.96 | 0.97 | 1.00 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.51 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.99 | 2.07 | 0.96 | unverified |
| arc-rc: arc_drop | 4.32 | 4.41 | 0.98 | unverified |
| arc-rc: arc_increment | 1.04 | 1.01 | 1.03 | unverified |
| arc-rc: rc_alloc | 3.71 | 4.00 | 0.93 | unverified |
| arc-rc: rc_alloc_slice | 52.74 | 51.83 | 1.02 | unverified |
| arc-rc: rc_decrement | 0.96 | 0.96 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.13 | 0.12 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.00 | 1.98 | 1.01 | unverified |
| arc-rc: rc_drop | 4.38 | 4.47 | 0.98 | unverified |
| arc-rc: rc_increment | 1.04 | 1.01 | 1.03 | unverified |
| bufreader: bufreader_snappy | 81.81 | 76.05 | 1.08 | verified |
| compression: brotli-compress | 680.34 | 648.99 | 1.05 | verified |
| compression: brotli-decompress | 236.27 | 246.34 | 0.96 | verified |
| css: css-parse-fb | 172.13 | 173.02 | 0.99 | unverified |
| fmt: fmt-debug-derive | 211.11 | 202.85 | 1.04 | verified |
| fmt: fmt-write-str | 389.60 | 349.42 | 1.11 | verified |
| hashmap: hashmap_find_1m | 21.33 | 19.91 | 1.07 | unverified |
| hashmap: hashmap_find_misses_1m | 23.24 | 23.58 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 13.52 | 12.00 | 1.13 | unverified |
| hashmap: hashmap_iterate_1m | 2.23 | 2.51 | 0.89 | verified |
| hashmap: hashmap_remove_1m | 37.85 | 29.70 | 1.27 | unverified |
| nbody: nbody_5k | 1,036.84 | 1,037.14 | 1.00 | unverified |
| nes: pinky-nes15 | 328.96 | 323.02 | 1.02 | unverified |
| parsing: nom-json | 161.62 | 176.92 | 0.91 | unverified |
| raytracer: raytracer | 766.61 | 709.38 | 1.08 | unverified |
| svg: svg-parse-1 | 543.33 | 557.13 | 0.98 | unverified |
| svg: svg-render-1 | 230.83 | 196.84 | 1.17 | verified |
| text-search: regex-capture-1 | 24.18 | 24.08 | 1.00 | verified |
| text-search: regex-search-1 | 11.41 | 11.72 | 0.97 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
