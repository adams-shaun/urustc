//! Every convention of C takes variadic arguments: `"system"` and `"C-unwind"`
//! pass them as `"C"` does and stay types of their own.
use std::any::{TypeId, type_name};
use std::ffi::{CStr, c_char, c_int};

mod c {
    use super::*;
    unsafe extern "C" {
        pub fn snprintf(to: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
    }
}

mod system {
    use super::*;
    #[allow(clashing_extern_declarations)]
    unsafe extern "system" {
        pub fn snprintf(to: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
    }
}

mod unwinding {
    use super::*;
    #[allow(clashing_extern_declarations)]
    unsafe extern "C-unwind" {
        pub fn snprintf(to: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
    }
}

type OfC = unsafe extern "C" fn(*mut c_char, usize, *const c_char, ...) -> c_int;
type OfSystem = unsafe extern "system" fn(*mut c_char, usize, *const c_char, ...) -> c_int;
type OfUnwinding = unsafe extern "C-unwind" fn(*mut c_char, usize, *const c_char, ...) -> c_int;

trait Convention {
    const NAME: &str;
}

impl Convention for OfC {
    const NAME: &str = "C";
}

impl Convention for OfSystem {
    const NAME: &str = "system";
}

impl Convention for OfUnwinding {
    const NAME: &str = "C-unwind";
}

fn name<F: Convention>(_: F) -> &'static str {
    F::NAME
}

fn text(write: impl Fn(*mut c_char, usize) -> c_int) -> String {
    let mut buffer = [0u8; 64];
    let written = write(buffer.as_mut_ptr().cast(), buffer.len());
    let text = CStr::from_bytes_until_nul(&buffer).unwrap();
    assert_eq!(text.count_bytes(), written as usize);
    text.to_str().unwrap().to_owned()
}

fn main() {
    let format = c"%s: %d of %.2f, %c".as_ptr();
    let word = c"tide".as_ptr();
    let (c, system, unwinding): (OfC, OfSystem, OfUnwinding) =
        (c::snprintf, system::snprintf, unwinding::snprintf);
    unsafe {
        println!(
            "{}",
            text(|to, size| c(to, size, format, word, 3, 4.25f64, b'c' as c_int))
        );
        println!(
            "{}",
            text(|to, size| system(to, size, format, word, -3, 0.5f64, b's' as c_int))
        );
        println!(
            "{}",
            text(|to, size| unwinding(to, size, format, word, 9, 1e3f64, b'd' as c_int))
        );
        println!(
            "{}",
            text(|to, size| system::snprintf(to, size, c"%d-%d".as_ptr(), 1, 2))
        );
    }
    println!("{} {} {}", name(c), name(system), name(unwinding));
    println!(
        "{}",
        type_name::<unsafe extern "system" fn(u8, ...) -> i32>()
    );
    println!("{}", TypeId::of::<OfC>() == TypeId::of::<OfSystem>());
}
