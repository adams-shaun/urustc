# Integrating Rust into urustc

The [frontend-rust](../crates/frontend-rust/) crate compiles Rust 1.101.0 for Linux and macOS on x86-64 and Arm64, for `x86_64-pc-windows-gnu` and for WASI Preview 1, and `urustc` takes the options of rustc. It began as a separate project, v1opus. This page records what was imported, where its parts live now, which decisions shape them and how the result is checked. The [course](../assignments/rustgm.md) is the contract. For the other targets the evidence is the lessons [rust-aarch64](../assignments/rust-aarch64/README.md), [rust-wasi](../assignments/rust-wasi/README.md), [rust-macos](../assignments/rust-macos/README.md) and [rust-windows](../assignments/rust-windows/README.md), which also run the programs of all other lessons there. Other targets need their own.

## What was imported

| Source | Brought into urustc | Kept out |
| --- | --- | --- |
| RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` | [Named course map](../assignments/rustgm.md), handouts, dependency records, fixtures, expected results, benchmark inputs, attribution and source locks | Maintainer and starter implementations, grader and build scripts, backend bundles, compiler binaries, history and generated work directories |
| v1opus `d574f350c4` | The Rust frontend, its command and unit tests, and selected regression programs | Course layout, the bridge to a pinned backend, generated workspace, toolchain pins and work directories |

Material and implementation came in separate commits. One source file of v1opus was RustGM's own, the protocol of the procedural macro server. It stayed out. The driver has [its own host](../crates/driver/src/rust/macrohost.rs), written from the contract in the [lesson](../assignments/rust-proc-macro-host/README.md).

Two input digests in the RustGM generic-bounds manifest were stale before the import, those of the two `family-receiver-bound.rs` cases. Their files match the original Git tree. Both entries stay as they are.

## Where the code lives

| Responsibility | Owner |
| --- | --- |
| Lexer, literals, token trees, attributes, parser, macro expansion and names | `crates/frontend-rust/src/{lexer,literal,tree,attr,syntax,macros,expand,names}` |
| Types, traits, bodies, constants, ownership, regions, loans, drops and lints | `types`, `bodies`, `constants`, `ownership`, `regions`, `loans`, `drops` and `lints` in the same crate |
| Generic instances and crate metadata | `monomorphization` and `metadata` |
| Lowering | `lower` finishes procedures in `lowered/convert` using the shared body vectors of `crates/lowir`. `lowered/text` writes explicit listings. |
| Knowledge of the original library sources, such as language items and intrinsics | `sysroot` |
| Command line, files, linking, sysroot installation and the macro host | `crates/driver/src/rust` |
| Allocator of the compiler thread, stack and other host services | `crates/host` |
| Target support linked into Rust programs | `crates/runtime/src/rust` |

The [dependency checker](../tools/boundaries.py) lets the frontend use only `common` and `lowir`. The driver joins it to the optimizer and the code generator. No unsafe code lies outside the three crates that already had it.

## Decisions

* **One program in memory.** The frontend hands its verified LowIR program to the optimizer without writing text. The text remains the public contract, and the [round trip](#rust-lowir-round-trip) proves that it says as much.
* **Identical output.** Objects depend on the sources and options alone. Two builds of the compiler, whatever compiled them, write the same bytes.
* **Allocation.** The compiler thread takes small blocks from [a reserved region](../crates/host/src/thread_arena.rs) without locks. Only the executables install this allocator, so that a library user keeps its own.
* **Two sets of Unicode tables.** Rust 1.101.0 uses Unicode 17.0.0 for identifiers and normalization, the C++ frontend 15.1.0. [Generated tables](../tools/rust_unicode.py) of the Rust frontend are therefore separate. Merging them would change which programs one of the languages accepts.
* **Tables from rustc's sources.** The names of intrinsics, language items, features, attributes, macros and lints are [generated](../tools/rust_tables.py) from the sources of two releases: the one that urustc implements, and Rust 1.98.0, for which the small libraries in the lessons' cases are written.
* **Metadata is read on demand.** A client decodes a library's bodies, implementations and member lists when it first needs them. Metadata is published before optimization starts, so that Cargo can start the dependents.
* **Shared generic instances.** Without optimization a crate uses the instances that the crates it depends on already hold. Libraries keep a copy of each provided function for that purpose.
* **Finished types.** Goals and projections of types without parameters, regions or inference variables are proved once per crate. An answer records how far the proof looked at lifetimes, so that a check which needs more proves it again.

## Course results

The release build passes all 15,817 ordinary cases of the course, and all hosted programs. The expected output of an imported case changed where rustc 1.101.0 does something else than the course's 1.98.0, or where this compiler emits shorter code. [differences.json](../validation/differences.json) has the reason for each. The [runner guide](../assignments/rustgm.md#running-tests) describes the hosted programs, the bootstrap lessons and the self-hosting check that the ordinary cases leave out.

Large workspaces found faults that the course had not. Each fix has a reduced program in the lesson that teaches the feature. `python3 tools/rust_placement.py --hosted` checks that no program needs a feature taught later.

## Rust LowIR round trip

Every optimization of a Rust program must be reproducible from its public LowIR. Writing and reading the text may take longer. It must not cost an optimization or need private state of the frontend.

For a native object, Rust lowering builds the shared LowIR instruction and operand vectors as each procedure finishes. It reuses the private block, call and instruction buffers for the next procedure. Once the unit knows which definitions survived and what names and signatures they have, it binds outstanding references in first-use order and moves the vectors into the shared program. An explicit listing keeps the private records until the text is written. A request for both products uses the same body writer.

The [maintainer check](../validation/suite/rust-course/maintainer/round_trip.py) compares five objects for each accepted LowIR case at every level from `-O0` to `-O3`.

1. Compile directly with observation disabled.
2. Compile again with `URUSTC_LOWIR_PROGRAM=PATH` to save the program passed to the backend.
3. Compile that saved program with `urc -fno-plt -c`.
4. Compile the public `--emit-lowir --object-view` listing with `urc -fno-plt -c`.
5. Rewrite the public listing with `lowiropt -O0` and compile the result with `urc -fno-plt -c`.

Every byte must agree, including relocations, bindings and unwind tables. Each replay runs in a separate process. `-fno-plt` is needed because `urustc`, like `rustc`, calls functions of other objects through the global offset table, which is a choice of the code generator and not a fact of the program. Pass the same level to both Rust invocations and to the native backend because from `-O1` a unit repeats small bodies of the crates it calls. The check also compares the default level with `-O0`, changes a live return value at each level and checks that malformed LowIR produces no object.

~~~sh
cargo build --release --locked -p urc-c-api --bin urustc --bin urc --bin lowiropt
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --jobs 8
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --feature rust-drop --level 3
~~~

Add `--against PATH_TO_PREVIOUS_URUSTC` to compare objects and public listings with a saved compiler. With `--sysroot`, the check also builds Rust archives, a position-independent `cdylib` and an executable. It uses `URUSTC_LOWIR_OBJECT` to capture the object before personality binding, then replays LowIR with the same loading and section settings using the [standalone reader](../crates/driver/examples/rust_lowir_replay.rs). It compares the final files with observation disabled and enabled and when requesting both link and listing outputs. It checks separate sections, verifies the personality binding of the archive member and runs the executable. Use a matching installed sysroot.

~~~sh
cargo build --release --locked -p urc-driver --example rust_lowir_replay
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --sysroot "$SYSROOT" --jobs 8
~~~

## What a change must pass

| Change | Checks |
| --- | --- |
| Any | Unit tests, the course cases, formatting, size, dependency and safety audits |
| Language, metadata or lowering | Hosted programs over the original libraries, the round trip |
| Shared crates | The C++ suite and the optimizer's instruction counts |
| Release | The [self-hosting check](../assignments/rust-frontend-acceptance/README.md#reproducible-builds). The compiler builds itself twice, both results must be equal, and all lessons run again with the result. |

Keep renames separate from changes in behavior so that a regression can be bisected.

## Known limits

* `-C debuginfo` is accepted and writes no debug information for Rust code. Turn it off for both compilers when comparing a build with rustc. The standard library is built without its feature `backtrace`, so a panic prints none.
* `-C codegen-units` and `-C lto` are accepted without effect. [`-C incremental`](incremental-builds.md) reuses whole units, not parts of one. `-C save-temps` keeps the unit's object and what the linker is given; there is no bitcode to keep. `--emit=asm`, coverage and profile-guided optimization are refused: the backend writes objects directly and has no assembly text.
* A constant that a type depends on, such as an array length, cannot write through raw pointers. Other constants can.
* The lint `unused_unsafe` is not reported.
* A module for WASI may contain `v128` instructions whether or not the program enables `simd128`, so the host needs them. `cfg(target_feature = "simd128")` still follows the options, as in rustc. A panic always aborts, and `asm!` takes empty templates only. `-C link-arg` takes `-z stack-size=N` and `--export NAME`.
* The WASI package's `urustc.wasm` links programs for WASI. For Linux it writes libraries, metadata and LowIR only: a WASI command cannot start other programs, so it refuses to link a program, a `cdylib` or a `proc-macro` crate there, and to expand a procedural macro. It can address 4 GB: initialized data beyond that is refused too. See [Compile Rust](wasm.md#compile-rust).
* The C library of macOS has no mathematical functions of `f128`. Those of urustc have the precision of `f64`. A compiler that runs on macOS cannot reach the job server of Cargo, so it uses one thread in a Cargo build. It also cannot tell what a procedural macro reads, so it [does not reuse](incremental-builds.md) a unit that uses one.
* For Windows there is only the target with MinGW, and only for Rust: C and C++ are not compiled for it, and a compiler that runs there is [built without them](releases.md#compile-rust-on-windows). Like the one on macOS, it uses one thread in a Cargo build and does not reuse a unit that uses a procedural macro. Module assembly does not take `.seh_*` directives. `f16` is there, but `cfg(target_has_reliable_f16)` is not set, as in rustc. Functions of MinGW's C library such as `round` and `fma` are less exact than those of Linux. A DLL is linked again even if nothing changed, for its link has two outputs.

Report a missing capability instead of weakening an expectation.

## Benchmarks

| Question | Runner |
| --- | --- |
| How good is the generated code? | [rust-codegen](../validation/suite/benchmarks/rust-codegen/) runs 21 cases against rustc |
| What does a real workspace cost? | [rust-cargo](../validation/suite/benchmarks/rust-cargo/) builds a Cargo workspace with both compilers and compares unit by unit |
| Does compile cost grow with the program? | [frontend_scaling](../validation/suite/benchmarks/frontend_scaling/) doubles generated programs |

Measure with a release build of the compiler. One with many codegen units, as a developer uses for quick builds, needs about a quarter more instructions for the same work.

### Units and threads

urustc compiles a crate as one unit on several threads. rustc splits it into units, 16 in Cargo's default release profile, and has a parallel frontend behind an unstable option. This table compares them on a clean Cargo build of urustc itself, in elapsed seconds (CPU seconds in brackets):

| Compiler | `-O0`, 16 CPUs | `-O3`, 16 CPUs | `-O0`, 8 CPUs | `-O3`, 8 CPUs |
| --- | ---: | ---: | ---: | ---: |
| rustc, 1 unit | 101.1 (175) | 260.4 (481) | | |
| rustc, 16 units | 57.5 (184) | 90.0 (568) | 60.2 (191) | 94.1 (566) |
| rustc, 16 units, one frontend thread per CPU | 36.6 (247) | 70.5 (623) | 43.6 (225) | 79.5 (596) |
| urustc | 16.8 (103) | 25.8 (210) | 20.6 (100) | 31.3 (201) |

Measured on 27 December 2026 with urustc at `68bc9028a` and rustc 1.101.0 (`-Zunstable-options --jobs-frontend=N`) on an otherwise idle virtual machine with AMD processors, Google's `c2d-standard-32`, limited to 8 or 16 CPUs by `taskset`. Each number is the mean of two builds, which differ by less than 7 %. More units and threads cost rustc CPU time and gain elapsed time. urustc is faster in both than any of these settings.
