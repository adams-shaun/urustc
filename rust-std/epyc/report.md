# Building Rust’s standard library

Measured compiler: urustc at `1329681d9`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.43× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `42e8d622e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 10.16 | 12.82 | 0.79 | 5.39 | 12.71 | 0.42 | 569 | 1,096 | 0.52 | 1,276 | 183 | 6.97 |
| std | 4.20 | 5.92 | 0.71 | 1.51 | 5.89 | 0.26 | 186 | 412 | 0.45 | 709 | 345 | 2.05 |
| test | 2.29 | 3.99 | 0.57 | 0.89 | 3.97 | 0.22 | 116 | 260 | 0.45 | 520 | 322 | 1.62 |
| proc_macro | 1.52 | 3.18 | 0.48 | 0.70 | 3.17 | 0.22 | 106 | 271 | 0.39 | 353 | 197 | 1.79 |
| alloc | 1.72 | 2.66 | 0.64 | 0.73 | 2.64 | 0.28 | 150 | 350 | 0.43 | 131 | 42 | 3.13 |
| libc | 0.54 | 0.63 | 0.85 | 0.32 | 0.62 | 0.52 | 101 | 246 | 0.41 | 151 | 1 | 103.49 |
| rustc_demangle | 0.37 | 0.57 | 0.65 | 0.21 | 0.57 | 0.37 | 61 | 164 | 0.37 | 44 | 33 | 1.33 |
| getopts | 0.30 | 0.47 | 0.64 | 0.18 | 0.47 | 0.38 | 63 | 171 | 0.37 | 54 | 27 | 1.99 |
| hashbrown | 0.20 | 0.47 | 0.42 | 0.19 | 0.46 | 0.41 | 61 | 201 | 0.31 | 12 | 1 | 9.32 |
| std_detect | 0.08 | 0.11 | 0.71 | 0.08 | 0.11 | 0.73 | 57 | 152 | 0.38 | 13 | 3 | 4.46 |
| rustc_literal_escaper | 0.07 | 0.06 | 1.23 | 0.07 | 0.06 | 1.27 | 52 | 144 | 0.36 | 8 | 0 | - |
| panic_unwind | 0.04 | 0.03 | 1.02 | 0.04 | 0.03 | 1.04 | 50 | 137 | 0.36 | 2 | 1 | 2.24 |
| unwind | 0.03 | 0.02 | 1.54 | 0.04 | 0.02 | 1.59 | 50 | 128 | 0.39 | 1 | 0 | - |
| panic_abort | 0.03 | 0.02 | 1.22 | 0.03 | 0.02 | 1.31 | 47 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.03 | 0.02 | 1.38 | 0.03 | 0.02 | 1.42 | 41 | 112 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.32 | 0.02 | 0.02 | 1.37 | 36 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.18 | 0.02 | 0.02 | 1.24 | 36 | 109 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.31 | 0.02 | 0.02 | 1.35 | 36 | 109 | 0.33 | 0 | 0 | - |
| **All** | 21.61 | 31.02 | 0.70 | 10.45 | 30.81 | 0.34 | 569 | 1,096 | 0.52 | 3,273 | 1,155 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.06 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.23 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 3.39 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917) · [Results](results.json)
