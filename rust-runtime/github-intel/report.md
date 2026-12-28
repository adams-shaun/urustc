# Compiling and running programs of well-known crates

Measured compiler: urustc at `85cf16510`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.79× |
| Compiling at `-O3` | 2.13× |
| Generated code at `-O3` | 0.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6973P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.19 | 0.65 | 0.4 | 0.4 |
| bufreader | 4 | 0.24 | 0.37 | 0.66 | 0.4 | 0.5 |
| compression | 12 | 2.13 | 3.55 | 0.60 | 2.0 | 3.0 |
| css | 102 | 18.50 | 43.55 | 0.42 | 11.2 | 21.2 |
| fmt | 2 | 0.11 | 0.15 | 0.75 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 1.12 | 0.52 | 0.7 | 1.0 |
| nbody | 2 | 0.11 | 0.17 | 0.65 | 0.3 | 0.3 |
| nes | 9 | 0.49 | 0.84 | 0.58 | 0.7 | 0.9 |
| parsing | 5 | 0.57 | 1.39 | 0.41 | 0.7 | 1.4 |
| raytracer | 9 | 0.57 | 0.90 | 0.63 | 2.6 | 2.6 |
| svg | 63 | 7.49 | 17.09 | 0.44 | 4.4 | 6.0 |
| text-search | 13 | 2.47 | 4.97 | 0.50 | 1.9 | 3.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.24 | 0.57 | 0.42 | 0.5 | 0.8 |
| bufreader | 4 | 0.42 | 0.77 | 0.54 | 0.6 | 0.9 |
| compression | 12 | 5.83 | 15.37 | 0.38 | 4.8 | 11.6 |
| css | 102 | 40.48 | 88.67 | 0.46 | 30.8 | 59.1 |
| fmt | 2 | 0.19 | 0.36 | 0.53 | 0.4 | 0.5 |
| hashmap | 11 | 0.75 | 1.50 | 0.50 | 0.8 | 1.3 |
| nbody | 2 | 0.20 | 0.41 | 0.50 | 0.4 | 0.6 |
| nes | 9 | 0.83 | 1.68 | 0.50 | 0.9 | 1.6 |
| parsing | 5 | 1.11 | 2.61 | 0.42 | 1.1 | 2.3 |
| raytracer | 9 | 0.69 | 1.25 | 0.55 | 2.7 | 2.9 |
| svg | 63 | 19.82 | 47.34 | 0.42 | 8.1 | 14.7 |
| text-search | 13 | 7.10 | 15.80 | 0.45 | 4.0 | 7.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.96× | 0 | 16 |
| bufreader | 0.92× | 1 | 0 |
| compression | 0.94× | 2 | 0 |
| css | 1.03× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
| hashmap | 0.85× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.68× | 0 | 1 |
| parsing | 1.17× | 0 | 1 |
| raytracer | 0.87× | 0 | 1 |
| svg | 0.81× | 1 | 1 |
| text-search | 0.71× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.65 | 5.50 | 0.85 | unverified |
| arc-rc: arc_alloc_slice | 168.11 | 164.43 | 1.02 | unverified |
| arc-rc: arc_decrement | 3.10 | 2.25 | 1.38 | unverified |
| arc-rc: arc_deref | 0.10 | 0.12 | 0.83 | unverified |
| arc-rc: arc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.48 | 8.00 | 1.06 | unverified |
| arc-rc: arc_drop | 9.23 | 9.20 | 1.00 | unverified |
| arc-rc: arc_increment | 3.12 | 3.11 | 1.00 | unverified |
| arc-rc: rc_alloc | 4.56 | 4.54 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 168.57 | 164.60 | 1.02 | unverified |
| arc-rc: rc_decrement | 0.30 | 0.18 | 1.69 | unverified |
| arc-rc: rc_deref | 0.10 | 0.12 | 0.83 | unverified |
| arc-rc: rc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.48 | 1.14 | 1.30 | unverified |
| arc-rc: rc_drop | 4.62 | 4.50 | 1.03 | unverified |
| arc-rc: rc_increment | 0.56 | 0.61 | 0.91 | unverified |
| bufreader: bufreader_snappy | 77.22 | 70.87 | 1.09 | verified |
| compression: brotli-compress | 551.49 | 497.20 | 1.11 | verified |
| compression: brotli-decompress | 259.99 | 253.49 | 1.03 | verified |
| css: css-parse-fb | 154.11 | 157.99 | 0.98 | unverified |
| fmt: fmt-debug-derive | 147.35 | 130.56 | 1.13 | verified |
| fmt: fmt-write-str | 260.38 | 257.82 | 1.01 | verified |
| hashmap: hashmap_find_1m | 14.25 | 12.38 | 1.15 | unverified |
| hashmap: hashmap_find_misses_1m | 5.32 | 4.94 | 1.08 | unverified |
| hashmap: hashmap_insert_1m | 36.86 | 38.36 | 0.96 | unverified |
| hashmap: hashmap_iterate_1m | 2.82 | 1.84 | 1.53 | verified |
| hashmap: hashmap_remove_1m | 25.52 | 20.51 | 1.24 | unverified |
| nbody: nbody_5k | 993.54 | 744.28 | 1.33 | unverified |
| nes: pinky-nes15 | 265.86 | 181.87 | 1.46 | unverified |
| parsing: nom-json | 126.51 | 148.64 | 0.85 | unverified |
| raytracer: raytracer | 541.57 | 472.63 | 1.15 | unverified |
| svg: svg-parse-1 | 449.17 | 400.89 | 1.12 | unverified |
| svg: svg-render-1 | 150.15 | 111.21 | 1.35 | verified |
| text-search: regex-capture-1 | 2.57 | 1.94 | 1.32 | verified |
| text-search: regex-search-1 | 5.74 | 3.82 | 1.50 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449) · [Results](results.json)
