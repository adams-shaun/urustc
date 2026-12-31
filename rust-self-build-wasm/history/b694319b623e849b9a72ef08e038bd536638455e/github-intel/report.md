# Building urustc for WASI with rustc and with urustc

Measured compiler: urustc at `b694319b6`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.93× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean build of `urustc.wasm`, the compiler as a module for WASI (`tools/wasm.sh urustc`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` is not measured: there rustc needs more memory for one crate than the hosts have.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O3` | 512.4 | 265.4 | 1.93× | 316.5 | 77.9 | 4.07× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library for each target once per installation, here for this computer: 42.6 CPU s, 13.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

Both modules of the builds at `-O3`, that of rustc and that of urustc, build `urustc.wasm` again. wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. It compiled them before, and that time is not counted. A module cannot link, so the native urustc compiles the build scripts for both. The libraries and the module of every rebuild must be those that the native urustc made.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 304.897 | 298.281 | 1.02× |
| 2 | 303.406 | 295.343 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.995. A/A variation limits conclusions about small differences.


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475) · [Results](results.json)
