# Building Rust’s standard library

Measured compiler: urustc at `dd2aa5ce8`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.66× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.73 | 10.49 | 0.74 | 4.88 | 10.39 | 0.47 | 568 | 1,194 | 0.48 | 1,240 | 186 | 6.66 |
| std | 3.01 | 5.19 | 0.58 | 1.29 | 5.16 | 0.25 | 165 | 446 | 0.37 | 704 | 327 | 2.15 |
| test | 1.67 | 3.57 | 0.47 | 0.71 | 3.56 | 0.20 | 98 | 277 | 0.35 | 537 | 327 | 1.64 |
| proc_macro | 1.15 | 2.97 | 0.39 | 0.57 | 2.96 | 0.19 | 88 | 283 | 0.31 | 366 | 205 | 1.79 |
| alloc | 1.11 | 2.01 | 0.55 | 0.58 | 2.00 | 0.29 | 129 | 347 | 0.37 | 123 | 38 | 3.27 |
| rustc_demangle | 0.26 | 0.49 | 0.53 | 0.15 | 0.49 | 0.31 | 54 | 173 | 0.31 | 43 | 33 | 1.31 |
| libc | 0.35 | 0.47 | 0.74 | 0.23 | 0.46 | 0.50 | 87 | 258 | 0.34 | 154 | 1 | 125.70 |
| getopts | 0.22 | 0.43 | 0.51 | 0.14 | 0.43 | 0.33 | 57 | 185 | 0.31 | 57 | 27 | 2.10 |
| hashbrown | 0.14 | 0.41 | 0.36 | 0.14 | 0.40 | 0.35 | 56 | 213 | 0.26 | 12 | 1 | 9.51 |
| std_detect | 0.05 | 0.09 | 0.54 | 0.05 | 0.09 | 0.56 | 51 | 161 | 0.32 | 13 | 4 | 3.42 |
| rustc_literal_escaper | 0.05 | 0.05 | 0.93 | 0.05 | 0.05 | 0.96 | 46 | 153 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.81 | 0.03 | 0.03 | 0.86 | 43 | 145 | 0.30 | 2 | 1 | 2.02 |
| unwind | 0.02 | 0.02 | 0.86 | 0.06 | 0.02 | 2.98 | 44 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.93 | 0.02 | 0.02 | 1.00 | 43 | 127 | 0.34 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.01 | 1.07 | 0.02 | 0.01 | 1.16 | 42 | 114 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.94 | 0.01 | 0.01 | 1.05 | 37 | 115 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.11 | 0.02 | 0.01 | 1.18 | 37 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.98 | 0.01 | 0.01 | 1.06 | 37 | 112 | 0.33 | 0 | 0 | - |
| **All** | 15.85 | 26.30 | 0.60 | 8.96 | 26.12 | 0.34 | 568 | 1,194 | 0.48 | 3,260 | 1,150 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.01 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.96 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.32 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121) · [Results](results.json)
