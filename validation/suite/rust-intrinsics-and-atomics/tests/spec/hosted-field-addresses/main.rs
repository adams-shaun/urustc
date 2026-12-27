// Addresses inside a value. A field, the payload of a variant and an element
// at a constant index lie in the same allocation as their value. A number of
// bytes that the program adds with `wrapping_byte_add` need not.
use std::hint::black_box;

#[repr(C)]
struct Inner {
    a: u32,
    b: u32,
}

#[repr(C)]
struct Outer {
    first: u64,
    inner: Inner,
    rows: [u32; 4],
}

#[unsafe(no_mangle)]
#[inline(never)]
fn field(value: &Outer) -> u32 {
    value.inner.b
}

#[unsafe(no_mangle)]
#[inline(never)]
fn field_of_pointer(value: *const Outer) -> *const u32 {
    unsafe { &raw const (*value).inner.b }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn third(value: &Outer) -> u32 {
    value.rows[2]
}

#[repr(C)]
enum Shape {
    Empty,
    Square(u32),
    Pair { left: u32, right: u32 },
}

#[unsafe(no_mangle)]
#[inline(never)]
fn right(shape: &mut Shape) -> Option<&mut u32> {
    match shape {
        Shape::Pair { right, .. } => Some(right),
        _ => None,
    }
}

/// The address may lie outside the value.
#[unsafe(no_mangle)]
#[inline(never)]
fn bytes_away(value: *const Outer) -> *const u32 {
    value.wrapping_byte_add(12).cast()
}

fn main() {
    let mut value = black_box(Outer {
        first: 1,
        inner: Inner { a: 2, b: 3 },
        rows: [4, 5, 6, 7],
    });
    value.first += u64::from(value.inner.a);
    println!("{} {} {}", value.first, field(&value), third(&value));
    let inner = field_of_pointer(&value);
    println!("{} {}", unsafe { *inner }, inner == bytes_away(&value));
    let mut pair = black_box(Shape::Pair { left: 8, right: 9 });
    if let Some(right) = right(&mut pair) {
        *right += 1;
    }
    if let Shape::Pair { left, right } = pair {
        println!("{left} {right}");
    }
    for mut other in [Shape::Empty, Shape::Square(black_box(5))] {
        println!("{}", right(&mut other).is_none());
        if let Shape::Square(side) = other {
            println!("{side}");
        }
    }
}
