# Building urustc for WASI with rustc and with urustc

Measured compiler: urustc at `ec5ef690e`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.94× |
| Generated code at `-O3` | 1.05× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `67b440b29` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.873× | 1.938× | +3.4% |
| Generated code at `-O3` | 1.029× | 1.049× | +2.0% |
| Standard library, CPU s | 45.1 | 46.3 | +2.7% |
| Build at `-O3`, CPU s | 355.3 | 273.9 | -22.9% |

The workload is the clean build of `urustc.wasm`, the compiler as a module for WASI (`tools/wasm.sh urustc`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` is not measured: there rustc needs more memory for one crate than the hosts have.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O3` | 530.8 | 273.9 | 1.94× | 321.1 | 80.4 | 3.99× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library for each target once per installation, here for this computer: 46.3 CPU s, 14.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

Both modules of the builds at `-O3`, that of rustc and that of urustc, build `urustc.wasm` again. wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. It compiled them before, and that time is not counted. A module cannot link, so the native urustc compiles the build scripts for both. The libraries and the module of every rebuild must be those that the native urustc made.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 327.732 | 316.053 | 1.04× |
| 2 | 331.499 | 312.241 | 1.06× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.014. A/A variation limits conclusions about small differences.


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823) · [Results](results.json)
