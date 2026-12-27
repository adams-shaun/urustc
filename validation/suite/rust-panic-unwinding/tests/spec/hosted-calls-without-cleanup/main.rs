//! What a function's convention and attributes say about calling it: C
//! functions and `#[rustc_nounwind]` functions never unwind, the allocator's
//! functions neither, and the memory they return is new. A panic that would
//! leave a `#[rustc_nounwind]` function aborts the program instead.

#![feature(rustc_attrs)]

use std::alloc::{Layout, alloc, dealloc};
use std::hint::black_box;
use std::os::unix::process::ExitStatusExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::{Command, Stdio};

unsafe extern "C" {
    fn abs(value: i32) -> i32;
}

struct Note<'a>(&'a mut Vec<u32>, u32);

impl Drop for Note<'_> {
    fn drop(&mut self) {
        self.0.push(self.1);
    }
}

#[rustc_nounwind]
#[inline(never)]
fn settled(value: i32) -> i32 {
    black_box(value).wrapping_add(1)
}

/// It promises what its callee does not keep.
#[rustc_nounwind]
#[inline(never)]
fn broken(value: i32) -> i32 {
    unsettled(value) + 1
}

#[inline(never)]
fn unsettled(value: i32) -> i32 {
    if black_box(value) > 3 {
        panic!("step {value}")
    }
    value
}

/// `held` is alive across both calls, but neither can unwind.
#[unsafe(no_mangle)]
fn quiet(log: &mut Vec<u32>, value: i32) -> i32 {
    let _held = Note(log, 1);
    settled(unsafe { abs(value) })
}

/// The same with a function that may.
#[unsafe(no_mangle)]
fn loud(log: &mut Vec<u32>, value: i32) -> i32 {
    let _held = Note(log, 2);
    unsettled(unsafe { abs(value) })
}

/// The allocator's function writes nothing that `count` refers to.
#[unsafe(no_mangle)]
fn counted(count: &mut u64, size: usize) -> u64 {
    let layout = Layout::from_size_align(size, 8).unwrap();
    *count += 1;
    unsafe {
        let memory = alloc(layout);
        memory.write(7);
        *count += u64::from(memory.read());
        dealloc(memory, layout);
    }
    *count
}

struct Told;

impl Drop for Told {
    fn drop(&mut self) {
        println!("cleaned up");
    }
}

/// Runs this program again to have `broken` panic. Whether it aborted, and
/// whether a caller's cleanup ran before.
fn escape() -> (bool, bool) {
    let program = std::env::current_exe().unwrap();
    let run = Command::new(program)
        .arg("escape")
        .stderr(Stdio::null())
        .output()
        .unwrap();
    (run.status.signal().is_some(), !run.stdout.is_empty())
}

fn main() {
    if std::env::args().len() > 1 {
        let _ = catch_unwind(|| {
            let _told = Told;
            broken(black_box(9))
        });
        return;
    }
    let mut log = Vec::with_capacity(4);
    println!("{} {}", quiet(&mut log, -41), loud(&mut log, -2));
    std::panic::set_hook(Box::new(|_| {}));
    let caught = catch_unwind(AssertUnwindSafe(|| loud(&mut log, -5)));
    println!("{} {log:?}", caught.is_err());
    println!("{}", counted(&mut 4, black_box(16)));
    println!("{} {:?}", broken(black_box(1)), escape());
}
