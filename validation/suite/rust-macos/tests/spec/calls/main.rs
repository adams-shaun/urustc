//! Functions with the convention of C. On Apple's Arm64 an argument on the stack takes only
//! its own size there, and those in place of `...` are all on the stack.

use callee::*;
use std::ffi::{c_char, c_int};

unsafe extern "C" {
    fn snprintf(text: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
}

fn formatted(write: impl Fn(*mut c_char, usize) -> c_int) -> String {
    let mut text = [0u8; 96];
    let length = write(text.as_mut_ptr().cast(), text.len());
    String::from_utf8(text[..length as usize].to_vec()).unwrap()
}

fn main() {
    println!(
        "{:?}",
        small(1, 2, 3, 4, 5, 6, 7, 8, -9, 10, true, -11, 12, 13.5, 14,)
    );
    println!(
        "{:?}",
        floats(
            1.0,
            2.0,
            3.0,
            4.0,
            5.0,
            6.0,
            7.0,
            8.0,
            9.5,
            10.25,
            -3,
            Pair(11.0, 12.0),
            13,
        )
    );
    println!(
        "{:?}",
        records(1, 2, 3, 4, 5, 6, 7, Three(8, 9, 10), Three(11, 12, 13), 14,)
    );
    println!("{}", wide(1, 2, 3, 4, 5, 6, 7, 8, 9, 1 << 100, 11,));
    let sum = unsafe {
        variadic(
            3,
            -1i32,
            2.5f64,
            1u64 << 40,
            -7i64,
            0.25f64,
            c"end".as_ptr(),
        )
    };
    println!("{sum}");
    println!(
        "{}",
        formatted(|text, size| unsafe {
            snprintf(
                text,
                size,
                c"%d %s %.3f %c %lld|%5.1f|%x".as_ptr(),
                -5i32,
                c"text".as_ptr(),
                2.0f64 / 3.0,
                i32::from(b'z'),
                i64::MIN,
                9.96f64,
                255u32,
            )
        })
    );
}
