#!/bin/sh
# Compile urustc for macOS on Linux: the compiler that a Mac without one starts from.
# RUSTC names the urustc that compiles this checkout for Linux. The result does the
# rest, and writes <folder>/x86_64-apple-darwin/urustc and <folder>/aarch64-apple-darwin/urustc.
set -eu
folder=${1:?usage: sh tools/macos.sh FOLDER}
targets='x86_64-apple-darwin aarch64-apple-darwin'
mkdir -p "$folder"
folder=$(cd "$folder" && pwd)
cd "$(dirname "$0")/.."
# Clang calls LLVM's linker. Its library names what the C library of macOS has.
flags="-Clink-arg=-mlinker-version=907 -Clink-arg=-fuse-ld=lld -Clink-arg=-isysroot"
flags="$flags -Clink-arg=$PWD/validation/suite/rust-course/macos"
cargo build --release --locked -p urc-c-api --bin urustc
# shellcheck disable=SC2086
RUSTC=$(python3 tools/released_compiler.py --compiler target/release/urustc target/macos/linux $targets)
export RUSTC
for target in $targets; do
    name=CARGO_TARGET_$(echo "$target" | tr a-z- A-Z_)
    env "${name}_LINKER=clang" "${name}_RUSTFLAGS=-Clink-arg=--target=$target $flags" \
        cargo build --release --locked --target "$target" --target-dir target/macos -p urc-c-api --bin urustc
    mkdir -p "$folder/$target"
    cp "target/macos/$target/release/urustc" "$folder/$target/urustc"
done
