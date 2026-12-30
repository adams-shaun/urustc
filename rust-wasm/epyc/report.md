# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.53× |
| Compiling at `-O3` | 1.69× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.16 | 0.85 | 0.4 | 0.5 |
| bufreader | 4 | 0.29 | 0.33 | 0.88 | 0.5 | 0.5 |
| compression | 12 | 1.93 | 3.36 | 0.58 | 1.8 | 2.8 |
| css | 101 | 19.37 | 37.63 | 0.51 | 10.5 | 18.6 |
| fmt | 2 | 0.12 | 0.13 | 0.92 | 0.3 | 0.4 |
| hashmap | 11 | 0.62 | 0.92 | 0.67 | 0.8 | 0.9 |
| nbody | 2 | 0.13 | 0.14 | 0.91 | 0.3 | 0.4 |
| nes | 9 | 0.43 | 0.77 | 0.56 | 0.7 | 0.9 |
| parsing | 5 | 0.48 | 1.18 | 0.41 | 0.6 | 1.3 |
| raytracer | 9 | 0.66 | 0.65 | 1.01 | 2.0 | 1.9 |
| svg | 60 | 6.71 | 15.46 | 0.43 | 4.2 | 5.4 |
| text-search | 13 | 2.28 | 4.43 | 0.51 | 1.8 | 2.7 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.41 | 0.59 | 0.5 | 0.7 |
| bufreader | 4 | 0.43 | 0.60 | 0.72 | 0.6 | 0.8 |
| compression | 12 | 4.80 | 10.68 | 0.45 | 4.0 | 8.4 |
| css | 101 | 58.05 | 72.42 | 0.80 | 46.9 | 46.6 |
| fmt | 2 | 0.22 | 0.30 | 0.73 | 0.4 | 0.5 |
| hashmap | 11 | 0.80 | 1.40 | 0.57 | 0.9 | 1.3 |
| nbody | 2 | 0.22 | 0.33 | 0.67 | 0.5 | 0.6 |
| nes | 9 | 0.77 | 1.45 | 0.53 | 1.0 | 1.4 |
| parsing | 5 | 0.91 | 2.18 | 0.42 | 1.0 | 2.2 |
| raytracer | 9 | 0.84 | 0.91 | 0.92 | 2.3 | 2.3 |
| svg | 60 | 17.66 | 40.75 | 0.43 | 7.6 | 13.1 |
| text-search | 13 | 6.19 | 12.51 | 0.49 | 3.7 | 6.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.30× | 0 | 16 |
| bufreader | 0.84× | 1 | 0 |
| compression | 1.04× | 2 | 0 |
| css | 1.10× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 0.99× | 0 | 1 |
| nes | 1.02× | 0 | 1 |
| parsing | 1.20× | 0 | 1 |
| raytracer | 0.82× | 0 | 1 |
| svg | 0.91× | 1 | 1 |
| text-search | 1.01× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.30 | 3.74 | 0.88 | unverified |
| arc-rc: arc_alloc_slice | 28.68 | 28.22 | 1.02 | unverified |
| arc-rc: arc_decrement | 0.18 | 0.23 | 0.78 | unverified |
| arc-rc: arc_deref | 0.01 | 0.03 | 0.52 | unverified |
| arc-rc: arc_deref_slice | 0.12 | 0.11 | 1.06 | unverified |
| arc-rc: arc_downgrade_upgrade | 0.99 | 1.03 | 0.96 | unverified |
| arc-rc: arc_drop | 4.78 | 4.83 | 0.99 | unverified |
| arc-rc: arc_increment | 0.49 | 0.60 | 0.82 | unverified |
| arc-rc: rc_alloc | 3.25 | 3.63 | 0.89 | unverified |
| arc-rc: rc_alloc_slice | 26.76 | 24.31 | 1.10 | unverified |
| arc-rc: rc_decrement | 0.23 | 0.23 | 0.99 | unverified |
| arc-rc: rc_deref | 0.01 | 0.03 | 0.48 | unverified |
| arc-rc: rc_deref_slice | 0.01 | 0.12 | 0.12 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.95 | 0.90 | 1.05 | unverified |
| arc-rc: rc_drop | 4.74 | 4.90 | 0.97 | unverified |
| arc-rc: rc_increment | 0.49 | 0.60 | 0.82 | unverified |
| bufreader: bufreader_snappy | 57.05 | 48.09 | 1.19 | verified |
| compression: brotli-compress | 534.58 | 518.12 | 1.03 | verified |
| compression: brotli-decompress | 145.03 | 160.54 | 0.90 | verified |
| css: css-parse-fb | 156.52 | 172.70 | 0.91 | unverified |
| fmt: fmt-debug-derive | 193.45 | 177.05 | 1.09 | verified |
| fmt: fmt-write-str | 361.19 | 338.45 | 1.07 | verified |
| hashmap: hashmap_find_1m | 48.55 | 46.00 | 1.06 | unverified |
| hashmap: hashmap_find_misses_1m | 32.42 | 34.06 | 0.95 | unverified |
| hashmap: hashmap_insert_1m | 13.39 | 14.69 | 0.91 | unverified |
| hashmap: hashmap_iterate_1m | 1.77 | 1.61 | 1.10 | verified |
| hashmap: hashmap_remove_1m | 86.31 | 75.77 | 1.14 | unverified |
| nbody: nbody_5k | 939.37 | 934.54 | 1.01 | unverified |
| nes: pinky-nes15 | 281.40 | 286.63 | 0.98 | unverified |
| parsing: nom-json | 142.18 | 171.11 | 0.83 | unverified |
| raytracer: raytracer | 801.12 | 654.06 | 1.22 | unverified |
| svg: svg-parse-1 | 492.64 | 483.11 | 1.02 | unverified |
| svg: svg-render-1 | 204.55 | 173.59 | 1.18 | verified |
| text-search: regex-capture-1 | 16.51 | 16.81 | 0.98 | verified |
| text-search: regex-search-1 | 9.18 | 9.27 | 0.99 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
