# Building Rust’s standard library

Measured compiler: urustc at `68bc9028a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.71× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.04 | 9.84 | 0.72 | 3.69 | 9.75 | 0.38 | 550 | 1,191 | 0.46 | 1,240 | 186 | 6.66 |
| std | 2.99 | 5.11 | 0.58 | 1.09 | 5.08 | 0.21 | 187 | 446 | 0.42 | 704 | 327 | 2.15 |
| test | 1.67 | 3.65 | 0.46 | 0.65 | 3.64 | 0.18 | 106 | 277 | 0.38 | 537 | 327 | 1.64 |
| proc_macro | 1.11 | 3.01 | 0.37 | 0.52 | 3.00 | 0.17 | 101 | 284 | 0.36 | 366 | 205 | 1.79 |
| alloc | 1.03 | 1.92 | 0.54 | 0.47 | 1.90 | 0.25 | 135 | 347 | 0.39 | 123 | 38 | 3.27 |
| rustc_demangle | 0.27 | 0.50 | 0.53 | 0.15 | 0.50 | 0.30 | 57 | 175 | 0.32 | 43 | 33 | 1.31 |
| libc | 0.32 | 0.43 | 0.75 | 0.20 | 0.42 | 0.48 | 91 | 258 | 0.35 | 154 | 1 | 125.70 |
| getopts | 0.20 | 0.43 | 0.48 | 0.12 | 0.43 | 0.29 | 57 | 185 | 0.31 | 57 | 27 | 2.10 |
| hashbrown | 0.13 | 0.38 | 0.35 | 0.13 | 0.38 | 0.34 | 56 | 211 | 0.26 | 12 | 1 | 9.51 |
| std_detect | 0.05 | 0.08 | 0.56 | 0.05 | 0.08 | 0.57 | 51 | 161 | 0.32 | 13 | 4 | 3.42 |
| rustc_literal_escaper | 0.04 | 0.05 | 0.85 | 0.04 | 0.05 | 0.87 | 46 | 154 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.70 | 0.02 | 0.03 | 0.72 | 44 | 145 | 0.30 | 2 | 1 | 2.02 |
| unwind | 0.02 | 0.02 | 1.00 | 0.02 | 0.02 | 1.04 | 44 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.87 | 0.01 | 0.02 | 0.91 | 43 | 127 | 0.34 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 0.99 | 43 | 114 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.76 | 0.01 | 0.01 | 0.80 | 36 | 116 | 0.31 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.86 | 0.01 | 0.01 | 0.89 | 37 | 111 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.01 | 37 | 111 | 0.33 | 0 | 0 | - |
| **All** | 14.95 | 25.51 | 0.59 | 7.20 | 25.34 | 0.28 | 550 | 1,191 | 0.46 | 3,260 | 1,150 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.01 CPU s), `urustc_allocator` (urustc, 0.01 CPU s), `urustc_proc_macro_server` (urustc, 0.90 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.31 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178) · [Results](results.json)
