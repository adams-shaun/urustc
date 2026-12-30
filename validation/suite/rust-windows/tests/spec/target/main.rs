//! What a program sees of its target: names, sizes, and the parts of `std` that only Windows has.
use std::env::consts::{ARCH, DLL_PREFIX, DLL_SUFFIX, EXE_SUFFIX, FAMILY, OS};
use std::ffi::{OsString, c_char, c_long, c_ulong};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{MAIN_SEPARATOR, Path};

fn main() {
    println!("{ARCH} {OS} {FAMILY} {}", cfg!(all(windows, not(unix))));
    println!("{DLL_PREFIX}?{DLL_SUFFIX} program{EXE_SUFFIX} {MAIN_SEPARATOR}");
    println!("{} {}", c_char::MIN, c_char::MAX);
    println!("{} {} {}", c_long::BITS, c_ulong::BITS, usize::BITS);
    println!(
        "{}",
        cfg!(all(
            target_env = "gnu",
            target_vendor = "pc",
            panic = "abort"
        ))
    );
    // Text of the system is UTF-16, which need not be well formed.
    let name = OsString::from_wide(&[0x43, 0xd800, 0x3a9]);
    println!("{:?} {:?}", name, name.encode_wide().collect::<Vec<_>>());
    let path = Path::new(r"C:\a\..\b.txt");
    println!("{:?} {:?}", path.components().next(), path.extension());
    let missing = std::fs::metadata(r"C:\no such folder\file");
    println!("{:?}", missing.map(|_| ()).map_err(|error| error.kind()));
}
