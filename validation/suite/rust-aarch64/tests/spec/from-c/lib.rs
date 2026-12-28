//! A static library for a C program: records in registers, a static of each
//! thread, a panic that ends in this library, and a thread.
use std::cell::Cell;
use std::panic::catch_unwind;

/// Four floats of one type travel in four vector registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// Three words are too many for registers. The caller says in `x8` where the
/// result goes.
#[repr(C)]
pub struct Report {
    area: u64,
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

#[unsafe(no_mangle)]
pub extern "C" fn frame_grow(frame: Frame, by: f64) -> Frame {
    called();
    Frame {
        left: frame.left - by,
        top: frame.top - by,
        right: frame.right + by,
        bottom: frame.bottom + by,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn frame_report(frame: Frame, parts: u64) -> Report {
    let area = ((frame.right - frame.left) * (frame.bottom - frame.top)) as u64;
    let part = catch_unwind(|| area / parts);
    Report {
        area: part.as_ref().map_or(area, |part| *part),
        calls: called(),
        failed: u64::from(part.is_err()),
    }
}

/// The calls that another thread has made: only its own.
#[unsafe(no_mangle)]
pub extern "C" fn frame_calls_elsewhere() -> u64 {
    std::thread::spawn(|| called() * 100).join().unwrap() + CALLS.get()
}
