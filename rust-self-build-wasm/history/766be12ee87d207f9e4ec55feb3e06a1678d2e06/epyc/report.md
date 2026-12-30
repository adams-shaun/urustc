# Building urustc for WASI with rustc and with urustc

Measured compiler: urustc at `766be12ee`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 2.13× |
| Generated code at `-O3` | 1.05× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `766be12ee` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean build of `urustc.wasm`, the compiler as a module for WASI (`tools/wasm.sh urustc`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` is not measured: there rustc needs more memory for one crate than the hosts have.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O3` | 377.7 | 177.6 | 2.13× | 237.7 | 52.5 | 4.53× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library for each target once per installation, here for this computer: 30.8 CPU s, 9.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

Both modules of the builds at `-O3`, that of rustc and that of urustc, build `urustc.wasm` again. wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. It compiled them before, and that time is not counted. A module cannot link, so the native urustc compiles the build scripts for both. The libraries and the module of every rebuild must be those that the native urustc made.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 197.560 | 189.170 | 1.04× |
| 2 | 198.456 | 189.113 | 1.05× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.008. A/A variation limits conclusions about small differences.


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501) · [Results](results.json)
