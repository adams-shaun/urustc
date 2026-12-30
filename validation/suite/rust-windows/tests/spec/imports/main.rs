//! Libraries of which no file is at hand: the program says what they have,
//! and by a name or by a number.
use std::ffi::{CStr, c_char, c_int, c_void};

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetCurrentProcessId() -> u32;
    #[link_name = "lstrlenA"]
    fn length(text: *const c_char) -> c_int;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(image: *mut c_void, name: *const c_char) -> *mut c_void;
}

// The numbers of this library are a part of its interface.
#[link(name = "ws2_32", kind = "raw-dylib")]
unsafe extern "system" {
    #[link_ordinal(9)]
    fn swapped(number: u16) -> u16;
    #[link_ordinal(8)]
    fn swapped_long(number: u32) -> u32;
}

#[link(name = "msvcrt.dll", kind = "raw-dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn strtol(text: *const c_char, end: *mut *mut c_char, base: c_int) -> i32;
    fn sprintf(to: *mut c_char, format: *const c_char, ...) -> c_int;
    // Data, which another image has.
    static _sys_nerr: c_int;
}

#[cfg(large_number)]
#[link(name = "ws2_32", kind = "raw-dylib")]
unsafe extern "system" {
    #[link_ordinal(65536)]
    fn beyond();
}

#[cfg(two_names)]
#[link(name = "ws2_32", kind = "raw-dylib")]
unsafe extern "system" {
    #[link_ordinal(8)]
    #[link_name = "htonl"]
    fn named_twice(number: u32) -> u32;
}

#[cfg(known_library)]
#[link(name = "ws2_32")]
unsafe extern "system" {
    #[link_ordinal(8)]
    fn of_a_file(number: u32) -> u32;
}

fn main() {
    println!("{}", unsafe { GetCurrentProcessId() } == std::process::id());
    println!("{}", unsafe { length(c"twelve bytes".as_ptr()) });
    println!("{:#x} {:#x}", unsafe { swapped(0x1234) }, unsafe {
        swapped_long(0x1234_5678)
    });
    println!("{}", unsafe {
        strtol(c"-7b".as_ptr(), std::ptr::null_mut(), 16)
    });
    let mut text = [0; 40];
    let count = unsafe {
        sprintf(
            text.as_mut_ptr(),
            c"%s %d %.3f".as_ptr(),
            c"of".as_ptr(),
            -3,
            0.5,
        )
    };
    println!("{count} {:?}", unsafe { CStr::from_ptr(text.as_ptr()) });
    println!("{}", unsafe { _sys_nerr } > 20);
    // The address is the one that the library itself says.
    let name: Vec<u16> = "kernel32\0".encode_utf16().collect();
    let own = unsafe { GetProcAddress(GetModuleHandleW(name.as_ptr()), c"lstrlenA".as_ptr()) };
    let pointer: unsafe extern "system" fn(*const c_char) -> c_int = length;
    println!(
        "{}",
        unsafe { pointer(c"abc".as_ptr()) } == 3 && !own.is_null()
    );
}
