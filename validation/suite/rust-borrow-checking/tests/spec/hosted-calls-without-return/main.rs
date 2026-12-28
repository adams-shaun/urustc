//! A call whose result type has no values does not return. The paths after
//! it need no initialized variables and keep no loans.

#![allow(unreachable_code)]

use std::panic;

enum Stop {}

#[allow(dead_code)]
struct Report(u32, Stop);

fn stop(code: u32) -> Stop {
    panic::panic_any(code)
}

fn report(code: u32) -> Report {
    panic::panic_any(code + 100)
}

fn make<T>(code: u32) -> T {
    panic::panic_any(code + 200)
}

struct Meter(u32);

impl Meter {
    fn halt(&self) -> Stop {
        stop(self.0)
    }
}

/// `level` needs no value on the path that stops.
fn level(reading: Option<u32>) -> u32 {
    let level;
    match reading {
        Some(value) => level = value,
        None => {
            let _never = stop(1);
        }
    }
    level
}

/// Nothing after the call assigns `count` a second time.
fn once(ready: bool) -> u32 {
    let count = 7;
    if !ready {
        report(2);
        count = 8;
    }
    count
}

/// The loan of `log` is not in use once the call has not returned.
fn last(log: &mut Vec<u32>, stops: bool) -> u32 {
    let first = &mut log[0];
    if stops {
        Meter(3).halt();
        log.clear();
    }
    *first += 1;
    *first
}

fn generic(ready: bool) -> String {
    let text: String;
    if ready {
        text = String::from("ready");
    } else {
        make::<(u8, Stop)>(4);
    }
    text
}

fn code<R>(run: impl FnOnce() -> R + panic::UnwindSafe) -> u32 {
    match panic::catch_unwind(run) {
        Ok(_) => 0,
        Err(payload) => *payload.downcast::<u32>().unwrap(),
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    println!("{} {}", level(Some(5)), code(|| level(None)));
    println!("{} {}", once(true), code(|| once(false)));
    println!(
        "{} {}",
        last(&mut vec![1, 2], false),
        code(|| last(&mut vec![1, 2], true))
    );
    println!("{} {}", generic(true), code(|| generic(false)));
}
