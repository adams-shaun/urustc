//! `Box<F>` implements the callable traits when `F` does, for unsized `F`
//! too. So a box of a trait object can become an object of the same trait:
//! its vtable has the calls that forward to the inner one.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn twice(action: &mut dyn FnMut(u8) -> u32) -> u32 {
    action(1) + action(2)
}

fn main() {
    let first: Box<dyn Fn(u32) -> u32> = Box::new(|x| x + 1);
    let second: Box<dyn Fn(u32) -> u32> = Box::new(first);
    let third: &dyn Fn(u32) -> u32 = &second;
    println!("{} {}", second(1), third(2));
    let shared: Rc<dyn Fn(u32) -> u32> = Rc::new(second);
    println!("{}", shared(3));

    let mut total = 0;
    let mut count: Box<dyn FnMut(u8) -> u32> = Box::new(|x| {
        total += u32::from(x);
        total
    });
    println!("{}", twice(&mut count));
    let mut nested: Box<dyn FnMut(u8) -> u32> = Box::new(count);
    println!("{}", twice(&mut nested));

    // The call consumes both boxes and what the closure owns.
    let noisy = Noisy("moved");
    let once: Box<dyn FnOnce(String) -> usize> = Box::new(move |text| {
        let noisy = noisy;
        println!("{} {text}", noisy.0);
        text.len()
    });
    let once: Box<dyn FnOnce(String) -> usize> = Box::new(once);
    println!("{}", once(String::from("four")));
    let noisy = Noisy("never called");
    let unused: Box<dyn FnOnce()> = Box::new(move || println!("{}", { &noisy }.0));
    drop(Box::new(unused) as Box<dyn FnOnce()>);

    // Arguments and results in memory pass through both calls.
    let scale: Box<dyn Fn(u64, [u64; 3]) -> [u64; 3]> = Box::new(|add, v| v.map(|x| x * 3 + add));
    let object: &dyn Fn(u64, [u64; 3]) -> [u64; 3] = &&scale;
    println!("{:?} {:?}", object(1, [1, 2, 3]), object(0, [4, 5, 6]));
    let pointer: Box<fn(u8, u8) -> (u8, u8)> = Box::new(|a, b| (b, a));
    let object: Box<dyn FnOnce(u8, u8) -> (u8, u8)> = Box::new(pointer);
    println!("{:?}", object(1, 2));

    // A panic in the call still drops what the inner closure owns.
    let noisy = Noisy("unwound");
    let fails: Box<dyn FnOnce() -> u8> = Box::new(AssertUnwindSafe(move || {
        let _held = &noisy;
        std::panic::resume_unwind(Box::new(1u8))
    }));
    println!("{}", catch_unwind(AssertUnwindSafe(fails)).is_err());
}
