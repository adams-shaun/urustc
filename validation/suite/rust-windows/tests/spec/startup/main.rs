//! Functions that run before `main`, the thread's and the program's, and one
//! that the system calls as a thread ends.
use plug::{ORDER, step};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

extern "C" fn second() {
    step(2);
}

extern "C" fn third() {
    step(3);
}

#[used]
#[unsafe(link_section = ".CRT$XCV")]
static THIRD: extern "C" fn() = third;
#[used]
#[unsafe(link_section = ".CRT$XCU")]
static SECOND: extern "C" fn() = second;

static ENDED: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn notified(_image: *mut c_void, why: u32, _: *mut c_void) {
    const THREAD_DETACH: u32 = 3;
    if why == THREAD_DETACH {
        ENDED.fetch_add(1, Relaxed);
    }
}

/// The system calls these as threads come and go.
#[used]
#[unsafe(link_section = ".CRT$XLC")]
static NOTIFIED: unsafe extern "system" fn(*mut c_void, u32, *mut c_void) = notified;

fn main() {
    println!("{}", ORDER.load(Relaxed));
    for _ in 0..3 {
        std::thread::spawn(|| ()).join().unwrap();
    }
    println!("{}", ENDED.load(Relaxed));
}
