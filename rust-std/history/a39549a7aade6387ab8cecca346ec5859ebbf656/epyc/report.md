# Building Rust’s standard library

Measured compiler: urustc at `a39549a7a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.64× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0c4a0141f` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.12 | 9.52 | 0.75 | 3.96 | 9.40 | 0.42 | 573 | 1,153 | 0.50 | 1,276 | 183 | 6.97 |
| std | 2.68 | 4.67 | 0.57 | 1.03 | 4.65 | 0.22 | 184 | 414 | 0.45 | 709 | 345 | 2.05 |
| test | 1.47 | 3.11 | 0.47 | 0.59 | 3.10 | 0.19 | 108 | 260 | 0.42 | 520 | 322 | 1.62 |
| proc_macro | 0.95 | 2.43 | 0.39 | 0.45 | 2.42 | 0.18 | 103 | 274 | 0.38 | 352 | 197 | 1.79 |
| alloc | 1.09 | 2.07 | 0.53 | 0.52 | 2.06 | 0.25 | 152 | 351 | 0.43 | 131 | 42 | 3.13 |
| rustc_demangle | 0.25 | 0.46 | 0.54 | 0.15 | 0.46 | 0.32 | 58 | 164 | 0.35 | 44 | 33 | 1.33 |
| libc | 0.32 | 0.43 | 0.74 | 0.21 | 0.43 | 0.49 | 93 | 247 | 0.38 | 151 | 1 | 103.50 |
| hashbrown | 0.13 | 0.37 | 0.35 | 0.13 | 0.37 | 0.35 | 56 | 201 | 0.28 | 12 | 1 | 9.32 |
| getopts | 0.19 | 0.36 | 0.52 | 0.12 | 0.36 | 0.33 | 59 | 171 | 0.35 | 54 | 27 | 1.99 |
| std_detect | 0.05 | 0.08 | 0.60 | 0.05 | 0.08 | 0.61 | 53 | 154 | 0.35 | 13 | 3 | 4.46 |
| rustc_literal_escaper | 0.05 | 0.05 | 1.16 | 0.05 | 0.04 | 1.20 | 48 | 144 | 0.34 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.76 | 0.03 | 0.03 | 0.95 | 46 | 137 | 0.33 | 2 | 1 | 2.24 |
| unwind | 0.03 | 0.02 | 1.33 | 0.03 | 0.02 | 1.38 | 45 | 129 | 0.35 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.86 | 0.02 | 0.02 | 0.91 | 44 | 125 | 0.35 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.06 | 0.02 | 0.02 | 1.10 | 43 | 112 | 0.39 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.01 | 0.01 | 0.01 | 1.04 | 38 | 109 | 0.35 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.01 | 38 | 113 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.92 | 0.01 | 0.01 | 0.96 | 38 | 109 | 0.35 | 0 | 0 | - |
| **All** | 14.43 | 23.70 | 0.61 | 7.39 | 23.49 | 0.31 | 573 | 1,153 | 0.50 | 3,274 | 1,155 | 2.83 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.05 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.78 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.19 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253) · [Results](results.json)
