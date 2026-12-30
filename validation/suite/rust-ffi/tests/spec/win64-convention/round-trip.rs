#[repr(C)]
pub struct Single {
    value: f32,
}

#[repr(C)]
pub struct Triple {
    x: f32,
    y: f32,
    z: f32,
}

#[repr(C)]
pub struct Bytes {
    a: u8,
    b: u8,
    c: u8,
}

#[repr(C)]
pub struct Word {
    low: u16,
    high: u16,
}

#[repr(C)]
pub struct Pair {
    first: u64,
    second: u64,
}

unsafe extern "win64" {
    fn host_scalars(a: i8, b: f64, c: u32, d: f32, e: i64, f: f64, g: u16) -> f64;
    fn host_objects(a: Single, b: Triple, c: Bytes, d: Word, e: Pair, f: Single) -> Triple;
    fn host_small(a: Word) -> Word;
    fn host_sum(count: i32, ...) -> f64;
}

unsafe extern "C" {
    fn report(scalars: f64, objects: Triple, small: Word, sum: f64);
    fn check_exports();
}

#[unsafe(no_mangle)]
pub extern "win64" fn rust_scalars(a: i8, b: f64, c: u32, d: f32, e: i64, f: f64, g: u16) -> f64 {
    a as f64 + b * 2.0 + c as f64 * 3.0 + d as f64 * 4.0 + e as f64 * 5.0 + f * 6.0 + g as f64 * 7.0
}

// An object of three, twelve or sixteen bytes arrives as the address of a
// copy, which the function may change.
#[unsafe(no_mangle)]
pub extern "win64" fn rust_objects(
    a: Single,
    mut b: Triple,
    c: Bytes,
    d: Word,
    mut e: Pair,
    f: Single,
) -> Triple {
    e.first += 1;
    b.x += a.value + c.a as f32 + d.low as f32;
    b.y += c.b as f32 + d.high as f32 + e.first as f32;
    b.z += c.c as f32 + e.second as f32 + f.value;
    b
}

#[unsafe(no_mangle)]
pub extern "win64" fn rust_small(a: Word) -> Word {
    Word { low: a.high, high: a.low }
}

type Callback = extern "win64" fn(u64, Pair, f64) -> u64;

#[unsafe(no_mangle)]
pub extern "win64" fn rust_callback(callback: Callback, a: u64) -> u64 {
    callback(a, Pair { first: 2, second: 3 }, 4.0)
}

fn main() {
    unsafe {
        let scalars = host_scalars(-1, 2.5, 3, 4.5, 5, 6.5, 7);
        let objects = host_objects(
            Single { value: 0.5 },
            Triple { x: 1.0, y: 2.0, z: 3.0 },
            Bytes { a: 1, b: 2, c: 3 },
            Word { low: 10, high: 20 },
            Pair { first: 5, second: 6 },
            Single { value: 1.5 },
        );
        let small = host_small(Word { low: 8, high: 9 });
        // A float among the further arguments is in both registers of its place.
        let sum = host_sum(3, 1i32, 1.5f64, 2i32, 2.5f64, 3i32, 3.5f64);
        report(scalars, objects, small, sum);
        check_exports();
    }
}
