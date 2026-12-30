# Cost of compiling a Cargo workspace

[run.py](run.py) builds a Cargo workspace cold with two or more compilers and
compares what each compilation cost, with the linker it starts: its user-mode
instructions, or its CPU time where `perf` has no hardware counters, and its peak
memory. It needs Linux and Cargo. The [hosted suite](#building-urustc-itself)
applies it to urustc's own workspace.

```sh
python3 run.py WORKSPACE bin/urustc rustc
python3 run.py WORKSPACE bin/urustc old/bin/urustc rustc --level 0
python3 run.py WORKSPACE bin/urustc rustc --check --worst 20
python3 run.py WORKSPACE bin/urustc rustc --cargo=-p --cargo=NAME --keep /tmp/builds
```

Name the compiler under test first, with its libraries installed
(`urustc --urustc-build-sysroot`). Fetch the workspace's dependencies before a
run, because the builds are offline. The workspace itself is not changed, and
the builds go to a temporary folder unless `--keep` names one.

The runner selects the LLD bundled with the reference `rustc` for all
compilers. When comparing only urustc versions it uses the `rustc` on PATH.
The same selection applies to the crate, runtime and standard library suites
and the workspace rebuilds. The runner records the linker in `effective.json`
alongside the Cargo profile.

Both the packages and the build scripts use one codegen unit and no debug
information. `--level` sets the packages' optimization level. Build scripts and
procedural macros are built at `-O0`, as Cargo's release profile does.

## Reading a result

The first table lists the largest units and the total over the units that every
compiler finished. The second lists the units with the highest ratios to the last
compiler. Its small units show fixed costs, such as reading metadata, starting the
linker and instantiating library code. A ratio above 1 means that the first
compiler costs more. The headings name the measure: `M instr` for millions of
instructions, `CPU s` for CPU seconds. `--measure` chooses one.

A unit that one compiler cannot build is listed below the tables, with the units
that needed it. A build script may try a compilation and expect it to fail, so a
unit that fails with every compiler is not listed.

Instructions vary little between runs, even on a busy machine. CPU times vary by
several percent and rise with the load, so the second table leaves out units below
50 ms. Compare elapsed time only on an idle machine: the printed seconds are those
of the whole build with `--jobs` compilations at once. Use `--json` to keep every
unit's instructions, cycles, seconds and memory.

## Building urustc itself

The `rust-self-build` suite of the [benchmark queue](../../../../.github/workflows/benchmark-queue.yml)
measures the clean release build of this repository's compiler and stage tools
(`cargo build --release -p urc-c-api --bins`). It has three parts:

* **Compile time.** rustc 1.101.0 and the tested urustc build the workspace in turn
  (ABBA) at `-O0` and `-O3`. The report gives the CPU seconds of all processes, the
  elapsed seconds, and what this folder's `run.py` finds per unit. Building
  urustc's standard library is reported separately.
* **Parallel builds.** This workspace sets one codegen unit. Before and after those
  builds, rustc also builds as it does in parallel, with the two settings of
  [rust_parallel.py](../../scripts/rust_parallel.py): Cargo's default of 16 units for each
  crate, with ThinLTO between them at `-O3`, and the same with a frontend thread for each
  job. That is `--jobs-frontend`, which rustc 1.101 has as an unstable option. urustc has
  one unit and several threads in every build. All get the same `--jobs`. The report gives
  the CPU time and the elapsed time of each. The speeds are against the setting with the
  least elapsed time, which is not the same on every computer and at both levels.
* **Generated code.** urustc built by rustc and urustc built by urustc, both at
  `-O3`, rebuild the workspace in paired ABBA/BAAB blocks after an A/A calibration.
  Every rebuild must produce identical executables and libraries.

To run it, install Rust 1.101.0 with `rust-src`, build the compiler and choose a new
output folder:

```sh
cargo build --release --locked --workspace --bins
python3 tools/rust_benchmarks.py self-build --compiler target/release/urustc \
  --output target/rust-self-build --jobs 4
python3 tools/rust_benchmarks.py report target/rust-self-build
```

The report is `report.md`, beside `results.json`, every observation and the build
logs. Units and the paired compilers are also compared by instructions where `perf`
counts them. To compare a result with the last published one, fetch the branch and
name it:

```sh
git fetch origin benchmark-badges
python3 tools/rust_benchmarks.py report target/rust-self-build --history-ref origin/benchmark-badges
```

The comparison prefers a result from the same processor model. It gives ratios to
rustc for any processor and CPU seconds for the same one. It never fails a run.

### On Arm64

The suite `rust-self-build-arm` is the same on a native Arm64 machine, with the command
`self-build-arm`. rustc builds the tested urustc there, because the archive of tested tools
is for x86-64. Its results have badges of their own.

### For WASI

The suite `rust-self-build-wasm` builds `urustc.wasm`, [the compiler as a WASI
module](../../../../doc/wasm.md), with the script of the release but one codegen unit and
`-O3`. At `-O0`, rustc needs more than 30 GB for the crate `urc-frontend-cpp` as one unit,
so that level is not measured.

* **Compile time.** The native rustc and urustc build it in turn, as above. There are no
  parallel builds by rustc and no table of units.
* **Generated code.** The two modules of the `-O3` builds build `urustc.wasm` again, in
  paired blocks. Cargo starts Wasmtime for each crate. The module was compiled to machine
  code before, so this time is not counted. The native urustc compiles the two build
  scripts, which a module cannot link, and makes the libraries. Every library and the
  module must be those that the native urustc wrote.

It needs Wasmtime on the PATH, a WASI SDK, and rustc's libraries for the target:

```sh
rustup target add wasm32-wasip1
perl validation/suite/scripts/install_wasm_tools.pl --prefix target/wasm-tools
export PATH="$PWD/target/wasm-tools/bin:$PATH" WASI_SDK_PATH="$PWD/target/wasm-tools/wasi-sdk"
python3 tools/rust_benchmarks.py self-build-wasm --compiler target/release/urustc \
  --output target/rust-self-build-wasm --jobs 4
python3 tools/rust_benchmarks.py report target/rust-self-build-wasm
```
