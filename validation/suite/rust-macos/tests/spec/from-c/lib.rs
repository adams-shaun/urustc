//! A static library for a C program: arguments on the stack, `...` in both directions, a static
//! of each thread, a panic that ends in this library, and a thread.
use std::cell::Cell;
use std::ffi::{c_char, c_int};
use std::panic::catch_unwind;

/// On Arm64 the last six are on the stack, each in no more than its size.
#[unsafe(no_mangle)]
pub extern "C" fn all_of(
    a: u8,
    b: u16,
    c: u32,
    d: u64,
    e: i8,
    f: i16,
    g: i32,
    h: i64,
    i: u8,
    j: i8,
    k: u16,
    l: bool,
    m: c_char,
    n: u64,
) -> i64 {
    let first = [
        a.into(),
        b.into(),
        c.into(),
        d as i64,
        e.into(),
        f.into(),
        g.into(),
        h,
    ];
    let rest = [i.into(), j.into(), k.into(), l.into(), m.into(), n as i64];
    first
        .iter()
        .chain(&rest)
        .fold(0, |all, &part| all * 3 + part)
}

/// Two floats of one type travel in two vector registers, three words in memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    x: f32,
    y: f32,
}

#[repr(C)]
pub struct Report {
    size: u64,
    calls: u64,
    failed: u64,
}

thread_local! {
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

fn called() -> u64 {
    CALLS.set(CALLS.get() + 1);
    CALLS.get()
}

type Print = unsafe extern "C" fn(*mut c_char, usize, *const c_char, ...) -> c_int;

/// A function of C that takes `...`: on Arm64 all of these are on the stack, a word for each.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_point(
    print: Print,
    text: *mut c_char,
    size: usize,
    point: Point,
) -> c_int {
    called();
    let format = c"%s at %.2f and %.2f, %c%d";
    let (x, y) = (f64::from(point.x), f64::from(point.y));
    unsafe {
        print(
            text,
            size,
            format.as_ptr(),
            c"point".as_ptr(),
            x,
            y,
            c_int::from(b'#'),
            -7,
        )
    }
}

/// And one of Rust that C calls so.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum_of(count: c_int, mut numbers: ...) -> f64 {
    called();
    (0..count)
        .map(|_| unsafe { f64::from(numbers.next_arg::<c_int>()) * numbers.next_arg::<f64>() })
        .sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn report(size: u64, parts: u64) -> Report {
    let part = catch_unwind(|| size / parts);
    Report {
        size: part.as_ref().map_or(size, |part| *part),
        calls: called(),
        failed: u64::from(part.is_err()),
    }
}

/// The calls that another thread has made: only its own.
#[unsafe(no_mangle)]
pub extern "C" fn calls_elsewhere() -> u64 {
    std::thread::spawn(|| called() * 100).join().unwrap() + CALLS.get()
}
