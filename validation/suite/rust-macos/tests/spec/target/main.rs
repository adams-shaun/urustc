//! What a program sees of macOS: the configuration, the names of files, and the types
//! that follow the platform's C compiler.

use std::env::consts;
use std::ffi::{VaList, c_char, c_long, c_uint};

#[cfg(all(
    target_vendor = "apple",
    target_os = "macos",
    target_env = "",
    target_abi = "",
    target_family = "unix"
))]
const SYSTEM: &str = "macOS";

/// What only the other system has needs no meaning here.
#[cfg(target_os = "linux")]
fn only_linux() -> std::os::linux::net::Nothing {}

#[cfg(target_arch = "aarch64")]
fn processor() -> bool {
    // Apple's processors have more than Arm64 asks for. A program needs no check for these.
    cfg!(target_feature = "neon")
        && cfg!(all(target_feature = "aes", target_feature = "sha3"))
        && cfg!(all(target_feature = "lse", target_feature = "dotprod"))
        && std::arch::is_aarch64_feature_detected!("lse")
        && consts::ARCH == "aarch64"
}

#[cfg(target_arch = "x86_64")]
fn processor() -> bool {
    // No Mac has had an older processor than this for a long time.
    cfg!(all(target_feature = "sse3", target_feature = "ssse3"))
        && cfg!(all(
            target_feature = "sse4.1",
            target_feature = "cmpxchg16b"
        ))
        && !cfg!(target_feature = "avx")
        && is_x86_feature_detected!("sse4.1")
        && consts::ARCH == "x86_64"
}

fn main() {
    println!("{SYSTEM} {} {} {}", consts::OS, consts::FAMILY, processor());
    println!("lib?{} program{:?}", consts::DLL_SUFFIX, consts::EXE_SUFFIX);
    // `char` has a sign on both processors, unlike in C on Arm64 Linux.
    println!("{} {}", c_char::MIN, c_char::MAX);
    println!("{} {}", size_of::<c_long>(), size_of::<c_uint>());
    // On Arm64 it is only a pointer into the stack.
    let words = if cfg!(target_arch = "aarch64") { 1 } else { 3 };
    println!("{}", size_of::<VaList>() == 8 * words);
    println!("{}", cfg!(target_has_atomic = "128"));
    println!("{}", cfg!(panic = "abort"));
}
