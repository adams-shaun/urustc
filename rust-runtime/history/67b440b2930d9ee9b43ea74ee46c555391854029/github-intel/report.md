# Compiling and running programs of well-known crates

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.72× |
| Compiling at `-O3` | 2.00× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.15 | 0.22 | 0.68 | 0.4 | 0.5 |
| bufreader | 4 | 0.28 | 0.43 | 0.65 | 0.5 | 0.6 |
| compression | 12 | 2.48 | 4.09 | 0.61 | 2.3 | 3.5 |
| css | 102 | 21.58 | 50.17 | 0.43 | 13.0 | 24.3 |
| fmt | 2 | 0.13 | 0.17 | 0.75 | 0.3 | 0.4 |
| hashmap | 11 | 0.71 | 1.24 | 0.57 | 0.8 | 1.1 |
| nbody | 2 | 0.13 | 0.19 | 0.71 | 0.4 | 0.4 |
| nes | 9 | 0.55 | 0.97 | 0.57 | 0.8 | 1.1 |
| parsing | 5 | 0.69 | 1.58 | 0.44 | 0.8 | 1.6 |
| raytracer | 9 | 0.71 | 1.02 | 0.69 | 3.2 | 3.3 |
| svg | 63 | 9.17 | 19.81 | 0.46 | 5.2 | 6.9 |
| text-search | 13 | 3.02 | 5.80 | 0.52 | 2.2 | 3.4 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.31 | 0.69 | 0.45 | 0.6 | 1.0 |
| bufreader | 4 | 0.51 | 0.91 | 0.56 | 0.7 | 1.1 |
| compression | 12 | 7.69 | 18.77 | 0.41 | 6.1 | 14.3 |
| css | 102 | 69.66 | 104.23 | 0.67 | 57.4 | 69.4 |
| fmt | 2 | 0.23 | 0.44 | 0.52 | 0.5 | 0.7 |
| hashmap | 11 | 0.89 | 1.75 | 0.51 | 1.0 | 1.5 |
| nbody | 2 | 0.25 | 0.49 | 0.51 | 0.5 | 0.7 |
| nes | 9 | 1.06 | 1.98 | 0.54 | 1.2 | 1.8 |
| parsing | 5 | 1.28 | 3.16 | 0.41 | 1.2 | 2.7 |
| raytracer | 9 | 0.85 | 1.44 | 0.59 | 3.4 | 3.5 |
| svg | 63 | 25.36 | 58.10 | 0.44 | 9.9 | 17.5 |
| text-search | 13 | 9.28 | 19.87 | 0.47 | 5.0 | 9.2 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.05× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.09× | 0 | 1 |
| fmt | 1.01× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.98× | 0 | 1 |
| parsing | 1.41× | 0 | 1 |
| raytracer | 1.02× | 0 | 1 |
| svg | 0.96× | 1 | 1 |
| text-search | 0.90× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.71 | 5.95 | 0.96 | unverified |
| arc-rc: arc_alloc_slice | 194.75 | 192.48 | 1.01 | unverified |
| arc-rc: arc_decrement | 2.86 | 2.73 | 1.05 | unverified |
| arc-rc: arc_deref | 0.08 | 0.16 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.16 | 0.16 | 0.97 | unverified |
| arc-rc: arc_downgrade_upgrade | 11.49 | 10.90 | 1.05 | unverified |
| arc-rc: arc_drop | 11.89 | 11.91 | 1.00 | unverified |
| arc-rc: arc_increment | 3.91 | 3.98 | 0.98 | unverified |
| arc-rc: rc_alloc | 6.06 | 5.88 | 1.03 | unverified |
| arc-rc: rc_alloc_slice | 194.48 | 191.77 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.29 | 0.23 | 1.27 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.52 | unverified |
| arc-rc: rc_deref_slice | 0.16 | 0.16 | 1.02 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.09 | 1.66 | 1.25 | unverified |
| arc-rc: rc_drop | 5.25 | 5.32 | 0.99 | unverified |
| arc-rc: rc_increment | 0.88 | 0.91 | 0.97 | unverified |
| bufreader: bufreader_snappy | 87.59 | 86.56 | 1.01 | verified |
| compression: brotli-compress | 591.58 | 595.34 | 0.99 | verified |
| compression: brotli-decompress | 313.93 | 303.69 | 1.03 | verified |
| css: css-parse-fb | 185.91 | 202.47 | 0.92 | unverified |
| fmt: fmt-debug-derive | 167.72 | 170.18 | 0.99 | verified |
| fmt: fmt-write-str | 328.48 | 332.79 | 0.99 | verified |
| hashmap: hashmap_find_1m | 14.54 | 12.86 | 1.13 | unverified |
| hashmap: hashmap_find_misses_1m | 5.54 | 5.41 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 33.00 | 31.82 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 1.85 | 1.92 | 0.96 | verified |
| hashmap: hashmap_remove_1m | 22.78 | 20.24 | 1.13 | unverified |
| nbody: nbody_5k | 1,241.83 | 932.32 | 1.33 | unverified |
| nes: pinky-nes15 | 244.70 | 241.02 | 1.02 | unverified |
| parsing: nom-json | 132.13 | 186.73 | 0.71 | unverified |
| raytracer: raytracer | 605.36 | 617.61 | 0.98 | unverified |
| svg: svg-parse-1 | 503.97 | 468.39 | 1.08 | unverified |
| svg: svg-render-1 | 141.02 | 141.24 | 1.00 | verified |
| text-search: regex-capture-1 | 2.06 | 1.90 | 1.08 | verified |
| text-search: regex-search-1 | 5.60 | 4.95 | 1.13 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
