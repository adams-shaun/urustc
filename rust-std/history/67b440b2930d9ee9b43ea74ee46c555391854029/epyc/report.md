# Building Rust’s standard library

Measured compiler: urustc at `67b440b29`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.47× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `1329681d9` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.94 | 10.33 | 0.77 | 3.77 | 10.22 | 0.37 | 543 | 1,135 | 0.48 | 1,269 | 183 | 6.94 |
| std | 3.27 | 4.85 | 0.67 | 1.16 | 4.82 | 0.24 | 187 | 414 | 0.45 | 703 | 345 | 2.04 |
| test | 1.84 | 3.19 | 0.58 | 0.71 | 3.18 | 0.22 | 126 | 260 | 0.48 | 515 | 322 | 1.60 |
| proc_macro | 1.24 | 2.54 | 0.49 | 0.57 | 2.53 | 0.22 | 114 | 274 | 0.42 | 354 | 197 | 1.80 |
| alloc | 1.32 | 2.15 | 0.61 | 0.57 | 2.13 | 0.27 | 134 | 352 | 0.38 | 132 | 42 | 3.16 |
| libc | 0.47 | 0.50 | 0.95 | 0.27 | 0.49 | 0.55 | 100 | 246 | 0.40 | 152 | 1 | 103.90 |
| rustc_demangle | 0.29 | 0.46 | 0.63 | 0.17 | 0.46 | 0.37 | 62 | 164 | 0.38 | 43 | 33 | 1.31 |
| getopts | 0.24 | 0.38 | 0.63 | 0.14 | 0.37 | 0.38 | 65 | 171 | 0.38 | 54 | 27 | 1.98 |
| hashbrown | 0.15 | 0.37 | 0.39 | 0.14 | 0.37 | 0.38 | 62 | 201 | 0.31 | 12 | 1 | 9.32 |
| std_detect | 0.06 | 0.09 | 0.62 | 0.06 | 0.09 | 0.64 | 57 | 152 | 0.38 | 13 | 3 | 4.46 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.27 | 0.06 | 0.05 | 1.31 | 53 | 144 | 0.37 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.83 | 0.02 | 0.03 | 0.86 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.41 | 0.03 | 0.02 | 1.46 | 50 | 128 | 0.39 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.05 | 0.02 | 0.02 | 1.13 | 47 | 125 | 0.38 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.13 | 0.02 | 0.02 | 1.18 | 42 | 112 | 0.37 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.02 | 0.01 | 0.01 | 1.05 | 36 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.95 | 0.01 | 0.01 | 1.00 | 36 | 113 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 1.07 | 0.01 | 0.01 | 1.12 | 36 | 109 | 0.33 | 0 | 0 | - |
| **All** | 17.00 | 25.03 | 0.68 | 7.74 | 24.83 | 0.31 | 543 | 1,135 | 0.48 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.98 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.67 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994) · [Results](results.json)
