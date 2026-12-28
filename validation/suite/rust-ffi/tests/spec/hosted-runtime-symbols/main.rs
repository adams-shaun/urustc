//! The libraries call a few functions of C by name. A definition with such
//! a name replaces C's in the whole program, so its signature must be C's.

use std::ffi::{c_char, c_int, c_void};

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(memory: *mut c_void);
}

/// Another type of the same shape may be right, and may not.
mod shapes {
    #[expect(suspicious_runtime_symbol_definitions)]
    unsafe extern "C" {
        pub fn memset(start: *mut u8, value: i32, size: usize) -> *mut u8;
    }
}

/// Takes the place of C's, for this program and its libraries.
#[unsafe(no_mangle)]
unsafe extern "C" fn strlen(text: *const c_char) -> usize {
    let mut at = text;
    unsafe {
        while at.read_volatile() != 0 {
            at = at.add(1);
        }
        at.offset_from_unsigned(text)
    }
}

/// A method's name is not looked at, and no other name is special.
struct Table;
impl Table {
    fn close(&self) -> &str {
        "closed"
    }
}
#[unsafe(no_mangle)]
fn open_table() -> Table {
    Table
}

fn main() {
    unsafe {
        let memory = malloc(4);
        shapes::memset(memory.cast(), 7, 4);
        println!("{:?}", *memory.cast::<[u8; 4]>());
        free(memory);
        println!("{}", strlen(c"runtime".as_ptr()));
    }
    println!("{} {}", open_table().close(), c_int::BITS);
}

#[cfg(parameters)]
#[unsafe(no_mangle)]
unsafe extern "C" fn read(file: c_int) -> isize {
    file as isize
}
#[cfg(convention)]
#[unsafe(no_mangle)]
unsafe fn close(file: c_int) -> c_int {
    file
}
#[cfg(result)]
unsafe extern "C" {
    fn realloc(memory: *mut c_void, size: usize);
}
// A level counts at the block, whose items share it.
#[cfg(level)]
unsafe extern "C" {
    #[allow(invalid_runtime_symbol_definitions)]
    fn realloc(memory: *mut c_void);
}
#[cfg(variadic)]
unsafe extern "C" {
    fn open(path: *const c_char, flags: c_int) -> c_int;
}
#[cfg(not_a_function)]
#[unsafe(export_name = "write")]
static WRITE: u8 = 0;
