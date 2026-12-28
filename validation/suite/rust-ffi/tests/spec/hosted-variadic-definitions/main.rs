//! A trait can keep its objects when the variadic method asks for `Self:
//! Sized`. Such methods are called on the type itself.
struct Log(u32);

trait Sink {
    fn level(&self) -> u32;

    /// Adds up `count` further arguments.
    unsafe extern "C" fn total(&self, count: i32, mut rest: ...) -> u64
    where
        Self: Sized,
    {
        let mut total = u64::from(self.level());
        for _ in 0..count {
            total += unsafe { rest.next_arg::<u64>() };
        }
        total
    }
}

impl Sink for Log {
    fn level(&self) -> u32 {
        self.0
    }
}

unsafe extern "C-unwind" fn largest(count: i32, mut rest: ...) -> f64 {
    let mut largest = f64::MIN;
    for _ in 0..count {
        largest = largest.max(unsafe { rest.next_arg::<f64>() });
    }
    largest
}

fn main() {
    let log = Log(5);
    let sink: &dyn Sink = &log;
    println!("{}", sink.level());
    unsafe {
        println!("{}", log.total(3, 10u64, 200u64, 3000u64));
        println!("{}", largest(4, 1.5f64, -2.0f64, 8.25f64, 3.0f64));
    }
}
