# Building Rust’s standard library

Measured compiler: urustc at `7acb7850c`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.57× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `68bc9028a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.54 | 9.85 | 0.77 | 3.97 | 9.75 | 0.41 | 590 | 1,142 | 0.52 | 1,285 | 183 | 7.02 |
| std | 3.11 | 4.91 | 0.63 | 1.13 | 4.89 | 0.23 | 186 | 414 | 0.45 | 730 | 345 | 2.12 |
| test | 1.67 | 3.32 | 0.50 | 0.65 | 3.31 | 0.20 | 108 | 260 | 0.42 | 523 | 322 | 1.63 |
| proc_macro | 1.13 | 2.70 | 0.42 | 0.53 | 2.69 | 0.20 | 101 | 273 | 0.37 | 361 | 197 | 1.84 |
| alloc | 1.20 | 2.10 | 0.57 | 0.54 | 2.09 | 0.26 | 148 | 352 | 0.42 | 134 | 42 | 3.21 |
| rustc_demangle | 0.27 | 0.47 | 0.56 | 0.15 | 0.47 | 0.32 | 57 | 162 | 0.36 | 44 | 33 | 1.34 |
| libc | 0.37 | 0.45 | 0.82 | 0.23 | 0.44 | 0.51 | 98 | 246 | 0.40 | 150 | 1 | 103.12 |
| getopts | 0.21 | 0.39 | 0.54 | 0.13 | 0.39 | 0.34 | 59 | 171 | 0.34 | 57 | 27 | 2.10 |
| hashbrown | 0.13 | 0.37 | 0.36 | 0.13 | 0.37 | 0.35 | 57 | 201 | 0.28 | 12 | 1 | 9.42 |
| std_detect | 0.05 | 0.08 | 0.61 | 0.05 | 0.08 | 0.62 | 53 | 152 | 0.35 | 13 | 3 | 4.48 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.12 | 0.05 | 0.05 | 1.14 | 48 | 144 | 0.33 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.74 | 0.02 | 0.03 | 0.76 | 46 | 137 | 0.33 | 2 | 1 | 2.30 |
| unwind | 0.02 | 0.02 | 1.12 | 0.02 | 0.02 | 1.16 | 45 | 129 | 0.35 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.99 | 0.02 | 0.02 | 1.03 | 44 | 126 | 0.35 | 0 | 0 | 0.86 |
| cfg_if | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.00 | 38 | 109 | 0.35 | 0 | 0 | - |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.09 | 0.01 | 0.01 | 1.14 | 43 | 112 | 0.39 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.94 | 0.01 | 0.01 | 0.98 | 38 | 109 | 0.35 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 1.04 | 38 | 113 | 0.34 | 0 | 0 | - |
| **All** | 15.82 | 24.80 | 0.64 | 7.67 | 24.64 | 0.31 | 590 | 1,142 | 0.52 | 3,323 | 1,155 | 2.88 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.93 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.27 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166) · [Results](results.json)
