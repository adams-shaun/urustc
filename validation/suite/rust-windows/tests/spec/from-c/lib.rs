//! A static library for a C program: structures in registers and by address, `...` in both
//! directions, a static of each thread, a panic that ends in this library, and a thread.
use std::cell::Cell;
use std::ffi::{c_char, c_int, c_long};
use std::panic::catch_unwind;

/// Eight bytes, which travel in an integer register although they are floats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    x: f32,
    y: f32,
}

/// Three bytes, of which the callee gets the address of a copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color([u8; 3]);

/// The first four arguments have a register each, of either kind, by their places. The others
/// are above the 32 bytes that the caller leaves for those.
#[unsafe(no_mangle)]
pub extern "C" fn all_of(
    a: u8,
    b: f64,
    mut c: Color,
    d: Point,
    e: i8,
    f: f32,
    g: Color,
    h: Point,
    i: bool,
    j: c_long,
) -> f64 {
    c.0[0] += 1;
    let colors =
        [c, g].map(|Color(parts)| parts.iter().fold(0.0, |all, &p| all * 10.0 + f64::from(p)));
    let points = [d, h].map(|point| f64::from(point.x) * 2.0 + f64::from(point.y));
    let rest = [
        f64::from(a),
        b,
        e.into(),
        f.into(),
        u8::from(i).into(),
        j.into(),
    ];
    (colors.iter().chain(&points).chain(&rest)).fold(0.0, |all, part| all * 3.0 + part)
}

#[repr(C)]
pub struct Report {
    size: u64,
    calls: u64,
    failed: u64,
}

/// Data that a program with the shared library finds in another image.
#[unsafe(no_mangle)]
pub static VERSION: c_int = 24;

thread_local! {
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

fn called() -> u64 {
    CALLS.set(CALLS.get() + 1);
    CALLS.get()
}

type Print = unsafe extern "C" fn(*mut c_char, usize, *const c_char, ...) -> c_int;

/// A function of C that takes `...`, and looks for a float in the integer register.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_point(
    print: Print,
    text: *mut c_char,
    size: usize,
    point: Point,
) -> c_int {
    called();
    let format = c"%.2f and %.2f, %c%d";
    let (x, y) = (f64::from(point.x), f64::from(point.y));
    unsafe { print(text, size, format.as_ptr(), x, y, c_int::from(b'#'), -7) }
}

/// And one of Rust that C calls so.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum_of(count: c_int, mut numbers: ...) -> f64 {
    called();
    (0..count)
        .map(|_| unsafe { f64::from(numbers.next_arg::<c_int>()) * numbers.next_arg::<f64>() })
        .sum()
}

/// The caller says where the three words go. A point comes back in `rax`.
#[unsafe(no_mangle)]
pub extern "C" fn report(size: u64, parts: u64) -> Report {
    let part = catch_unwind(|| size / parts);
    Report {
        size: part.as_ref().map_or(size, |part| *part),
        calls: called(),
        failed: u64::from(part.is_err()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn turned(point: Point) -> Point {
    Point {
        x: -point.y,
        y: point.x,
    }
}

/// The calls that another thread has made: only its own.
#[unsafe(no_mangle)]
pub extern "C" fn calls_elsewhere() -> u64 {
    std::thread::spawn(|| called() * 100).join().unwrap() + CALLS.get()
}
