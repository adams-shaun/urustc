# urustc downloads

Choose a host package to run the compiler, or either source archive to build it.
The [release workflow](https://github.com/urustc/urustc/actions/workflows/release.yml)
uses the same platform names as cppgm. The eight files are named
`urustc-<tag>-<variant>.tar.gz`. This layout starts with
[v0.14.3](https://github.com/urustc/urustc/releases/tag/v0.14.3).

| Variant | Contents |
| --- | --- |
| `linux-x86_64` | Native tools and libraries for x86-64 Linux, built on Ubuntu 24.04 |
| `linux-aarch64` | Native tools and libraries for 64-bit Arm Linux, built on Ubuntu 24.04 |
| `macos-x86_64` | Native tools and libraries for Intel Macs |
| `macos-arm64` | Native tools and libraries for Apple Silicon |
| `windows-x86_64` | The Rust compiler and `cargo urc` for 64-bit Windows, without C and C++ |
| `wasm32-wasip1` | Ten WASI Preview 1 commands |
| `source` | Rust workspace, lockfile, toolchain selection, runtime, public headers and build instructions |
| `source-with-tests` | The same compiler with Rust integration tests and examples, active compliance suite, benchmarks, assignment exports and review tools |

Each download has a matching `-provenance.json` with the source commit and
archive digest. Download `SHA256SUMS` with your chosen files. From that directory
run `sha256sum -c --ignore-missing SHA256SUMS` on Linux. On macOS, compare
`shasum -a 256 <archive>` with the matching line, and on Windows
`Get-FileHash <archive>`.

## Run a native download

From the unpacked directory, try the compiler with the system C++ toolchain
installed. Hosted programs use its headers and linker. The provenance record
identifies the build host's C++ compiler.

```sh
bin/urc --version
printf 'int main() { return 0; }\n' > hello.cpp
bin/urc -O3 hello.cpp -o hello
./hello
```

`bin/cppgm` is an alias of `bin/urc`. The eight stage tools and
`install-wasm-headers` are alongside them. The LowIR C interface is in
`include/lowir_interface.h`. Link with the static `lib/liburc_c_api.a` or
the shared library (`.so` on Linux, `.dylib` on macOS). For a program next
to the `lib/` directory, pass `-Llib -lurc_c_api` and add
`'-Wl,-rpath,$ORIGIN/lib'` on Linux or `-Wl,-rpath,@loader_path/lib` on macOS.

### Compile Rust

`bin/urustc` takes the options of rustc 1.101.0 and compiles for the computer it
runs on, Linux or macOS on x86-64 or Arm64. On a Mac, install Apple's command line
tools first (`xcode-select --install`). It builds its own `core`, `alloc` and `std` from the
sources of that toolchain. Do this once, in the unpacked directory:

```sh
rustup toolchain install 1.101.0 --profile minimal --component rust-src
mkdir -p lib/rustlib/src
ln -s "$(rustc +1.101.0 --print sysroot)/lib/rustlib/src/rust" lib/rustlib/src/rust
bin/urustc --urustc-build-sysroot
```

Afterwards, `bin/urustc --edition=2024 hello.rs` builds a program.
`bin/urc` starts the same frontend for a `.rs` file or after `-x rust`. The
host's `cc` links the programs.

Each package also compiles for the other processor. Build the libraries for that
target once, and name a linker that knows it:

```sh
bin/urustc --target aarch64-unknown-linux-gnu --urustc-build-sysroot
bin/urustc --target aarch64-unknown-linux-gnu -Clinker=aarch64-linux-gnu-gcc hello.rs
```

On a Mac, `cc` links for both of its targets, `aarch64-apple-darwin` and
`x86_64-apple-darwin`. A Linux computer needs Clang, LLVM's linker and Apple's SDK for them.

A `staticlib` is an archive for a C or C++ program. `--print` writes the
system libraries that it needs to a file, which `cc` can read:

```sh
bin/urustc --crate-type=staticlib --print=native-static-libs=needs shelf.rs
cc main.c libshelf.a @needs
```

For WebAssembly, `urustc` links the module itself. It takes the C library from a
[WASI SDK](https://github.com/WebAssembly/wasi-sdk):

```sh
export WASI_SDK_PATH=/path/to/wasi-sdk
bin/urustc --target wasm32-wasip1 --urustc-build-sysroot
bin/urustc --target wasm32-wasip1 hello.rs
wasmtime hello.wasm
```

For Cargo, add `bin` to `PATH` and run `cargo urc build`. This also
[skips the crates that an edit leaves as they were](incremental-builds.md). Or
set `RUSTC` to the absolute path of `bin/urustc` and run Cargo as usual.

### Compile Rust on Windows

The Windows package compiles for `x86_64-pc-windows-gnu`. It needs MinGW-w64 for
the linker: `x86_64-w64-mingw32-gcc` has to be in `PATH`. Build the libraries
once. In PowerShell, in the unpacked directory:

```powershell
rustup toolchain install 1.101.0 --profile minimal --component rust-src
$sources = "$(rustc +1.101.0 --print sysroot)\lib\rustlib\src\rust"
New-Item -ItemType Junction -Force -Path lib\rustlib\src\rust -Target $sources
bin\urustc --urustc-build-sysroot
bin\urustc --edition=2024 hello.rs
```

With `bin` in `PATH`, `cargo urc build` builds a package. Cargo itself can be
that of any host, for it asks the compiler what it compiles for. A Linux
computer with MinGW-w64 compiles for Windows too, with `--target
x86_64-pc-windows-gnu` for the libraries and for each program. Some versions of
GNU's linker, such as the 2.41.90 of Ubuntu 24.04, write a wrong table of base
relocations, with which a program that uses thread-local storage crashes. urustc
repairs it in the programs and DLLs that it links. If you link one of its static
libraries into a C program with such a linker, add `-Wl,--disable-reloc-section`.
To remove the unpacked directory, first remove the junction `lib\rustlib\src\rust`: some
programs would follow it and delete the toolchain's sources.

### Run the WASI download

The WASI package has `bin/urc.wasm`, `bin/urustc.wasm` and the same eight stage
tools as separate modules. Try `wasmtime --dir . bin/urc.wasm --emit-lowir hello.cpp -o hello.lowir`.
Provide headers under a directory the module can read. See the
[WASI guide](wasm.md) for build and browser instructions, and for
[compiling Rust](wasm.md#compile-rust).

## LowIR library and linker garbage collection

Starting with v0.17.0, the library reports ABI 8. It accepts modules created
for ABI levels 2 through 8 with their existing target restrictions. Clients
that check for exactly 7 need to update that check and their library pin
together.

ABI 8 adds `CPPGM_ELEMENT_F16`, the aggregate element of a 16-bit
floating-point value for AArch64. An object of two bytes, or a record of up to
four, with this element crosses a call in vector registers. An older library
rejects the element. The unary operations `CPPGM_UNARY_FLOOR`, `CPPGM_UNARY_CEIL`,
`CPPGM_UNARY_TRUNCATE` and `CPPGM_UNARY_NEAREST` round an `f32` or `f64` to a whole number,
on AArch64 and WebAssembly only.

ABI 7 came with v0.16.0. It adds fused multiply-add for x86-64: the vector operations
`CPPGM_VECTOR_FMADDPS` and `CPPGM_VECTOR_FMADDPD`, and the scalar operation that
AArch64 already had. Test the processor for FMA3 before the program reaches
one. An older library rejects these instructions, so a client that uses them
checks that `cppgm_lowir_abi_version` returns at least 7.

ABI 6 came with v0.15.0. The original `cppgm_lowir_compile` call still works on
every target. For Linux x86-64 and AArch64, use the new entry point in `lowir_interface.h`
to give the linker separate input sections for functions and globals.

```c
uint32_t flags = CPPGM_COMPILE_FUNCTION_SECTIONS | CPPGM_COMPILE_DATA_SECTIONS;
int ok = cppgm_lowir_compile_with_flags(module, 3, CPPGM_CODE_PIC, flags);
```

Check `ok` before reading the object bytes. On failure, read
`cppgm_lowir_error(module)` and destroy the module. Each flag works on its
own. Passing zero is equivalent to the original call. Unknown bits and
nonzero flags on macOS or Wasm targets are errors. AArch64 already emits
ordinary globals separately.

Link the resulting object with `cc main.o generated.o -Wl,--gc-sections -o app`.
The linker follows references from live code and data. Explicitly grouped
definitions, aliases and COMDAT groups can still share a lifetime. Use a
linker root such as `-Wl,-u,entry_name` for an entry reached only by name.
Section splitting does not skip optimization or code generation.

Starting with v0.15.5, Linux x86-64 object builds with function sections
also associate each ordinary function's exception table with its code.
GNU ld and LLD can discard those tables with unused functions. Extra
section headers can increase the size of intermediate objects. COMDAT
groups retain their existing ownership rules.

## Build from either source archive

Each archive extracts into `urustc-<tag>/`. Use separate directories when
comparing them. Install the Rust toolchain specified in `rust-toolchain.toml`
along with Make and a C++ compiler (`g++` on Linux or `clang++` on macOS) first.
The workspace builds without fetching crates or initializing a submodule.

```sh
cargo build --release --locked --workspace --offline
make library
target/release/urc --version
```

Use `-Icrates/c-api/include` to compile a C client from a source checkout.

An installed `urustc` with [its standard library](#compile-rust) can
build the same tools and libraries in place of rustc. Cargo still comes from the Rust
toolchain:

```sh
export RUSTC=/path/to/urustc-<tag>/bin/urustc
cargo build --release --locked --workspace --bins --offline
make library
```

The tests and all downloads are built in this way, with the release that
[released_compiler.json](../tools/released_compiler.json) names. From a checkout,
[released_compiler.py](../tools/released_compiler.py) downloads that release, compares its digest,
builds its libraries and prints its path:

```sh
export RUSTC=$(python3 tools/released_compiler.py target/released)
```

The releases up to v0.18.3 do not compile Rust for macOS. So
[macos.sh](../tools/macos.sh) compiles the checkout on Linux, first with the release and then
with the result, for both kinds of Mac. A Mac takes that compiler to build its download:

```sh
sh tools/macos.sh FOLDER                          # on Linux, with RUSTC as above
export RUSTC=$(python3 tools/released_compiler.py --compiler FOLDER/aarch64-apple-darwin/urustc \
    target/released)                              # on the Mac
```

Neither do they compile it for Windows. [windows.sh](../tools/windows.sh) does the same there,
with MinGW-w64 on Linux. It writes `FOLDER/urustc.exe`, which `released_compiler.py --compiler`
takes on Windows.

A checkout on Windows has to leave out a lesson for C, for two of its files have a
backslash in their names. Some other lessons contain symbolic links, which need
Windows' developer mode:

```sh
git clone --no-checkout -c core.autocrlf=false -c core.symlinks=true -c core.protectNTFS=false https://github.com/urustc/urustc
cd urustc
git sparse-checkout set --no-cone '/*' '!/validation/suite/c-frontend/'
git checkout
```

rustc remains in two places. Clippy and rustdoc read only rustc's metadata. The Rust
benchmarks and the generated programs compare `urustc` with it. After a release, name it in `released_compiler.json` with the
digests of its two Linux archives, so that the next one is built by the latest.

With `source-with-tests`, try the following on Linux with Python 3.12, Make
and Perl installed. The [validation guide](validation.md) covers extra
dependencies for the full suite. Historical comparisons use the Git history
of a full clone. The active suite runs directly from the unpacked sources.

```sh
cargo test --locked --workspace --offline
make validation BIN_DIR=target/release FEATURES="preprocessing-tokens cpp-syntax"
python3 tools/export_assignment.py utf8-decode student
```

## Rehearse and publish

From a checkout, use `gh workflow run release.yml --ref main` to rehearse a
release. Manual runs and pull requests leave the verified downloads in the
`verified-downloads` Actions artifact. They cannot publish a release.

The workflow checks both source archives against the tracked files. Each
native runner builds the source-only archive, tests the extracted commands,
links and runs a generated program, and exercises the static and shared
libraries. The extracted `urustc` also builds its libraries and programs that
use them. Linux x86-64 also runs a subset of the
packaged suite and exports a lesson outside Git. On Windows, the extracted compiler builds its
libraries, a program and a Cargo package. The WASI job checks every module's format and runs the
compilers and the tokenizer in Wasmtime. Assembly checks all eight provenance
records against one commit and writes the checksums. It then runs
`tools/check_wasm_rust.py` on the x86-64 Linux and WASI downloads, whose Rust
compilers must write the same files.

For a development release, update the workspace version in `Cargo.toml` and
refresh `Cargo.lock`. Rehearse that commit, then push its matching `vX.Y.Z`
tag. Only a matching tag push enables publication. The workflow uploads all
assets to a draft, then publishes it as a GitHub prerelease. It leaves the
latest stable release unchanged.
