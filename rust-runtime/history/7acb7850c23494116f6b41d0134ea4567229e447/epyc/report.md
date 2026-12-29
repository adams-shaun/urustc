# Compiling and running programs of well-known crates

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.74× |
| Compiling at `-O3` | 2.12× |
| Generated code at `-O3` | 0.88× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.20 | 0.66 | 0.4 | 0.5 |
| bufreader | 4 | 0.26 | 0.39 | 0.67 | 0.5 | 0.6 |
| compression | 12 | 2.31 | 3.89 | 0.59 | 2.2 | 3.3 |
| css | 102 | 20.51 | 47.29 | 0.43 | 12.4 | 22.7 |
| fmt | 2 | 0.12 | 0.16 | 0.73 | 0.3 | 0.4 |
| hashmap | 11 | 0.68 | 1.21 | 0.56 | 0.8 | 1.0 |
| nbody | 2 | 0.13 | 0.18 | 0.75 | 0.3 | 0.4 |
| nes | 9 | 0.53 | 0.92 | 0.58 | 0.8 | 1.0 |
| parsing | 5 | 0.66 | 1.51 | 0.44 | 0.8 | 1.5 |
| raytracer | 9 | 0.67 | 1.08 | 0.62 | 2.9 | 3.0 |
| svg | 63 | 8.57 | 18.37 | 0.47 | 5.0 | 6.5 |
| text-search | 13 | 2.84 | 5.49 | 0.52 | 2.1 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.57 | 0.46 | 0.5 | 0.9 |
| bufreader | 4 | 0.43 | 0.78 | 0.56 | 0.6 | 0.9 |
| compression | 12 | 5.87 | 15.82 | 0.37 | 4.8 | 11.8 |
| css | 102 | 43.64 | 95.58 | 0.46 | 32.2 | 62.2 |
| fmt | 2 | 0.20 | 0.37 | 0.53 | 0.4 | 0.6 |
| hashmap | 11 | 0.83 | 1.62 | 0.51 | 0.9 | 1.3 |
| nbody | 2 | 0.20 | 0.42 | 0.48 | 0.4 | 0.6 |
| nes | 9 | 0.90 | 1.79 | 0.50 | 1.0 | 1.7 |
| parsing | 5 | 1.13 | 2.82 | 0.40 | 1.1 | 2.5 |
| raytracer | 9 | 0.79 | 1.40 | 0.57 | 3.0 | 3.2 |
| svg | 63 | 20.78 | 50.74 | 0.41 | 8.6 | 15.5 |
| text-search | 13 | 7.49 | 16.88 | 0.44 | 4.3 | 8.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.93× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.92× | 2 | 0 |
| css | 0.98× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.87× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 0.86× | 0 | 1 |
| parsing | 1.12× | 0 | 1 |
| raytracer | 0.86× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.63× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.54 | 6.05 | 1.08 | unverified |
| arc-rc: arc_alloc_slice | 222.39 | 218.49 | 1.02 | unverified |
| arc-rc: arc_decrement | 1.12 | 1.13 | 0.99 | unverified |
| arc-rc: arc_deref | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.83 | 2.73 | 1.04 | unverified |
| arc-rc: arc_drop | 6.07 | 5.68 | 1.07 | unverified |
| arc-rc: arc_increment | 1.17 | 1.17 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.25 | 5.76 | 1.08 | unverified |
| arc-rc: rc_alloc_slice | 223.20 | 216.56 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.17 | 2.02 | unverified |
| arc-rc: rc_deref | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: rc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.27 | 1.12 | 1.13 | unverified |
| arc-rc: rc_drop | 5.95 | 5.67 | 1.05 | unverified |
| arc-rc: rc_increment | 0.71 | 0.69 | 1.02 | unverified |
| bufreader: bufreader_snappy | 83.57 | 83.85 | 1.00 | verified |
| compression: brotli-compress | 631.85 | 564.86 | 1.12 | verified |
| compression: brotli-decompress | 275.52 | 262.22 | 1.05 | verified |
| css: css-parse-fb | 200.55 | 197.41 | 1.02 | unverified |
| fmt: fmt-debug-derive | 165.65 | 156.09 | 1.06 | verified |
| fmt: fmt-write-str | 336.10 | 305.34 | 1.10 | verified |
| hashmap: hashmap_find_1m | 27.73 | 28.87 | 0.96 | unverified |
| hashmap: hashmap_find_misses_1m | 5.26 | 4.87 | 1.08 | unverified |
| hashmap: hashmap_insert_1m | 46.46 | 45.37 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 2.81 | 1.55 | 1.81 | verified |
| hashmap: hashmap_remove_1m | 37.50 | 35.34 | 1.06 | unverified |
| nbody: nbody_5k | 1,348.89 | 995.15 | 1.36 | unverified |
| nes: pinky-nes15 | 269.83 | 231.80 | 1.16 | unverified |
| parsing: nom-json | 144.67 | 161.76 | 0.89 | unverified |
| raytracer: raytracer | 711.17 | 613.75 | 1.16 | unverified |
| svg: svg-parse-1 | 467.78 | 409.25 | 1.14 | unverified |
| svg: svg-render-1 | 189.34 | 135.24 | 1.40 | verified |
| text-search: regex-capture-1 | 2.61 | 1.50 | 1.73 | verified |
| text-search: regex-search-1 | 5.95 | 4.09 | 1.45 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
