#!/bin/sh
# Compile urustc for Windows on Linux: the compiler that a computer with Windows and no urustc starts from.
# RUSTC names the urustc that compiles this checkout for Linux. The result does the
# rest with MinGW's linker, and writes <folder>/urustc.exe.
set -eu
folder=${1:?usage: sh tools/windows.sh FOLDER}
target=x86_64-pc-windows-gnu
mkdir -p "$folder"
folder=$(cd "$folder" && pwd)
cd "$(dirname "$0")/.."
compiler() {
    cargo build --release --locked --target-dir target/windows-start -p urc-c-api --no-default-features \
        --features rust --bin urustc "$@"
}
compiler
RUSTC=$(python3 tools/released_compiler.py --compiler target/windows-start/release/urustc \
    target/windows-start/linux $target)
export RUSTC
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc compiler --target $target
cp target/windows-start/$target/release/urustc.exe "$folder/urustc.exe"
