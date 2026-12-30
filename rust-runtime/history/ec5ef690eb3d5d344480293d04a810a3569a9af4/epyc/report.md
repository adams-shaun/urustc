# Compiling and running programs of well-known crates

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.66× |
| Compiling at `-O3` | 1.94× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `ec5ef690e` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.19 | 0.27 | 0.69 | 0.5 | 0.7 |
| bufreader | 4 | 0.38 | 0.50 | 0.75 | 0.6 | 0.7 |
| compression | 12 | 3.01 | 5.20 | 0.58 | 2.8 | 4.4 |
| css | 102 | 29.39 | 61.04 | 0.48 | 17.0 | 28.7 |
| fmt | 2 | 0.15 | 0.19 | 0.79 | 0.4 | 0.4 |
| hashmap | 11 | 0.91 | 1.47 | 0.62 | 1.0 | 1.3 |
| nbody | 2 | 0.16 | 0.24 | 0.65 | 0.4 | 0.5 |
| nes | 9 | 0.74 | 1.17 | 0.63 | 1.0 | 1.3 |
| parsing | 5 | 0.84 | 1.78 | 0.47 | 1.0 | 1.8 |
| raytracer | 9 | 0.89 | 1.34 | 0.67 | 3.7 | 3.7 |
| svg | 63 | 11.72 | 23.88 | 0.49 | 6.4 | 8.5 |
| text-search | 13 | 3.63 | 6.91 | 0.53 | 2.7 | 4.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.36 | 0.72 | 0.50 | 0.7 | 1.1 |
| bufreader | 4 | 0.58 | 0.94 | 0.62 | 0.8 | 1.1 |
| compression | 12 | 7.97 | 19.68 | 0.40 | 6.3 | 14.6 |
| css | 102 | 59.82 | 114.45 | 0.52 | 43.9 | 73.0 |
| fmt | 2 | 0.25 | 0.45 | 0.56 | 0.5 | 0.7 |
| hashmap | 11 | 1.11 | 1.96 | 0.57 | 1.2 | 1.6 |
| nbody | 2 | 0.27 | 0.50 | 0.55 | 0.5 | 0.8 |
| nes | 9 | 1.22 | 2.16 | 0.57 | 1.3 | 2.0 |
| parsing | 5 | 1.48 | 3.29 | 0.45 | 1.4 | 2.9 |
| raytracer | 9 | 1.06 | 1.72 | 0.62 | 3.8 | 4.0 |
| svg | 63 | 28.54 | 65.70 | 0.43 | 11.4 | 20.0 |
| text-search | 13 | 10.13 | 21.65 | 0.47 | 5.6 | 9.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.12× | 0 | 1 |
| fmt | 0.99× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.01× | 0 | 1 |
| parsing | 1.41× | 0 | 1 |
| raytracer | 1.00× | 0 | 1 |
| svg | 0.98× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.76 | 6.91 | 0.98 | unverified |
| arc-rc: arc_alloc_slice | 243.97 | 242.35 | 1.01 | unverified |
| arc-rc: arc_decrement | 1.32 | 1.30 | 1.01 | unverified |
| arc-rc: arc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.23 | 0.15 | 1.50 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.17 | 3.15 | 1.01 | unverified |
| arc-rc: arc_drop | 6.80 | 6.80 | 1.00 | unverified |
| arc-rc: arc_increment | 1.36 | 2.41 | 0.56 | unverified |
| arc-rc: rc_alloc | 6.90 | 6.90 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 244.57 | 241.49 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.25 | 0.24 | 1.01 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.24 | 0.15 | 1.52 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.46 | 1.34 | 1.09 | unverified |
| arc-rc: rc_drop | 7.10 | 6.77 | 1.05 | unverified |
| arc-rc: rc_increment | 0.80 | 0.81 | 0.99 | unverified |
| bufreader: bufreader_snappy | 100.97 | 100.54 | 1.00 | verified |
| compression: brotli-compress | 636.63 | 639.44 | 1.00 | verified |
| compression: brotli-decompress | 334.05 | 328.98 | 1.02 | verified |
| css: css-parse-fb | 213.04 | 238.01 | 0.90 | unverified |
| fmt: fmt-debug-derive | 191.53 | 187.74 | 1.02 | verified |
| fmt: fmt-write-str | 366.97 | 363.66 | 1.01 | verified |
| hashmap: hashmap_find_1m | 25.09 | 24.77 | 1.01 | unverified |
| hashmap: hashmap_find_misses_1m | 6.15 | 5.96 | 1.03 | unverified |
| hashmap: hashmap_insert_1m | 51.83 | 49.78 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 2.60 | 2.37 | 1.10 | verified |
| hashmap: hashmap_remove_1m | 36.46 | 34.19 | 1.07 | unverified |
| nbody: nbody_5k | 1,422.21 | 1,063.08 | 1.34 | unverified |
| nes: pinky-nes15 | 295.35 | 297.58 | 0.99 | unverified |
| parsing: nom-json | 139.85 | 196.68 | 0.71 | unverified |
| raytracer: raytracer | 770.82 | 769.02 | 1.00 | unverified |
| svg: svg-parse-1 | 531.24 | 517.88 | 1.03 | unverified |
| svg: svg-render-1 | 156.47 | 153.51 | 1.02 | verified |
| text-search: regex-capture-1 | 2.33 | 2.05 | 1.14 | verified |
| text-search: regex-search-1 | 5.88 | 5.72 | 1.03 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904) · [Results](results.json)
