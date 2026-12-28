//! Casts to raw pointers whose operand's type, or whose own, is decided
//! by the code after them.
use std::ptr::NonNull;

const EMPTY: *const Vec<i32> = &Vec::new() as *const _;
static mut WORDS: *mut [u16] = &mut [] as *mut _;

const fn dangling<T>() -> *const T {
    NonNull::dangling().as_ptr() as _
}

fn null<T>() -> *const T {
    let p: *mut _ = std::ptr::null_mut();
    p as _
}

fn is_same(v: &Vec<u8>) -> bool {
    &Vec::new() as *const _ == v as *const _
}

fn address(p: *const u8) -> usize {
    p as _
}

fn signed(p: *const u8) -> Option<*const i8> {
    Some(p as _)
}

fn slice(p: *const [u8; 2]) -> *const [u8] {
    p as _
}

fn first(p: *const [u8]) -> *const u8 {
    p as _
}

#[cfg(length)]
fn wrong() -> *const [u8] {
    &["a"] as *const _
}
#[cfg(open)]
fn wrong(p: *const u8) {
    let _q = p as _;
}

fn main() {
    println!("{:?}", unsafe { &*EMPTY });
    println!("{:?}", unsafe { &*WORDS });
    println!("{}", dangling::<u64>() as usize);
    println!("{}", null::<String>().is_null());
    println!("{}", is_same(&vec![1]));

    // The pointer decides what the vector holds.
    let mut names = Vec::new();
    let p = &names as *const _;
    let q: *const Vec<&str> = p;
    names.push("ada");
    println!("{}", unsafe { (*q).len() });

    // The cast decides nothing about the vector's elements.
    let numbers = Vec::new();
    let bytes = numbers.as_ptr() as *const u8;
    let _: &Vec<u32> = &numbers;
    println!("{}", bytes as usize);

    let data = [7, 8];
    println!("{}", address(&data[1]) - address(&data[0]));
    println!("{}", unsafe { *signed(&data[0]).unwrap() });
    println!("{}", slice(&data).len());
    println!("{}", unsafe { *first(slice(&data)) });
}
