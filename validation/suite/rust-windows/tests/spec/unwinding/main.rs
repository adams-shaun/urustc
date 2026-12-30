//! Panics through frames of every kind: Windows finds the callers' registers
//! by tables that say what each function's first instructions did.
use std::cell::RefCell;
use std::hint::black_box;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any, resume_unwind};

thread_local!(static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

struct Note(&'static str);

impl Drop for Note {
    fn drop(&mut self) {
        LOG.with_borrow_mut(|log| log.push(self.0.to_owned()));
    }
}

/// A frame of more than a page, which has to be touched page by page.
#[inline(never)]
fn large(number: u32) -> u32 {
    let _note = Note("large");
    let mut bytes = [0u8; 70_000];
    bytes[black_box(number as usize)] = 1;
    let sum = black_box(&bytes)
        .iter()
        .map(|&byte| u32::from(byte))
        .sum::<u32>();
    if sum == number {
        panic_any(number);
    }
    sum
}

/// Many registers are in use at the call, and have their values afterwards.
#[inline(never)]
fn busy(seed: u64, scale: f64, act: &dyn Fn()) -> (u64, f64) {
    let whole: [u64; 8] = black_box(std::array::from_fn(|at| seed + at as u64));
    let parts: [f64; 9] = black_box(std::array::from_fn(|at| scale * at as f64));
    let [a, b, c, d, e, f, g, h] = whole;
    let [i, j, k, l, m, n, o, p, q] = parts;
    let caught = catch_unwind(AssertUnwindSafe(act)).is_err();
    let sum = a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h;
    let parts = i - j + 2.0 * k - l + 3.0 * m - n + 4.0 * o - p + 5.0 * q;
    (sum + u64::from(caught), parts)
}

extern "C-unwind" fn foreign(number: u32) {
    let _note = Note("foreign");
    large(number);
}

/// A drop that catches a panic of its own while another one goes through.
struct Nested;

impl Drop for Nested {
    fn drop(&mut self) {
        let inner = catch_unwind(|| {
            let _note = Note("inner");
            panic_any("inner")
        });
        let text = inner.unwrap_err().downcast::<&str>().unwrap();
        LOG.with_borrow_mut(|log| log.push(format!("caught {text}")));
    }
}

#[inline(never)]
fn both_in_one_frame(number: u32) -> Result<u32, u32> {
    let _outer = Note("frame");
    let first = catch_unwind(|| {
        let _first = Note("first");
        let _nested = Nested;
        foreign(number);
        0
    });
    match first {
        Ok(number) => Ok(number),
        Err(why) => {
            let _second = Note("second");
            let again = catch_unwind(AssertUnwindSafe(|| resume_unwind(why)));
            Err(*again.unwrap_err().downcast::<u32>().unwrap())
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    println!("{:?} {:?}", both_in_one_frame(1), both_in_one_frame(2));
    println!("{:?}", LOG.take());
    println!("{:?}", busy(100, 0.5, &|| _ = large(1)));
    println!("{:?}", busy(100, 0.5, &|| _ = large(5)));
    println!("{:?}", LOG.take());
    let thread = std::thread::spawn(|| {
        let _note = Note("thread");
        busy(1, 1.0, &|| foreign(1));
        large(1)
    });
    println!("{:?}", thread.join().unwrap_err().downcast::<u32>());
    // The same loop throws again and again.
    let sum: u32 = (0..500u32)
        .map(|number| {
            catch_unwind(|| {
                if number % 3 == 0 {
                    panic_any(number)
                } else {
                    number
                }
            })
        })
        .map(|result| result.unwrap_or_else(|why| *why.downcast::<u32>().unwrap() * 2))
        .sum();
    println!("{sum}");
}
