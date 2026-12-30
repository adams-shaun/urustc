//! A library with more than its programs need. No file has what `measure`
//! calls, which is no matter unless a program calls that.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub mod sensor {
    unsafe extern "C" {
        fn sensor_power(on: bool);
        fn sensor_read(channel: u32) -> u32;
    }

    struct Powered;

    impl Drop for Powered {
        fn drop(&mut self) {
            unsafe { sensor_power(false) }
        }
    }

    pub fn measure(channel: u32) -> u32 {
        let _powered = Powered;
        unsafe { sensor_read(channel) + super::scaled(channel) }
    }
}

/// Both of these use what the library shows to nobody.
static CALLS: AtomicU32 = AtomicU32::new(0);
static NAMES: [&str; 3] = ["one", "two", "three"];

#[inline(never)]
fn scaled(number: u32) -> u32 {
    CALLS.fetch_add(1, Relaxed);
    number * NAMES[number as usize % 3].len() as u32
}

#[inline(never)]
pub fn double(number: u32) -> u32 {
    scaled(number) * 2
}

#[inline(never)]
pub fn name(number: usize) -> (&'static str, u32) {
    CALLS.fetch_add(10, Relaxed);
    (NAMES[number], CALLS.load(Relaxed))
}

thread_local!(static SEEN: std::cell::Cell<u32> = const { std::cell::Cell::new(4) });

#[inline(never)]
pub fn seen() -> u32 {
    SEEN.replace(SEEN.get() + 1)
}

/// A panic here goes through a frame that has something to drop.
pub fn checked(number: usize, log: &AtomicU32) -> usize {
    struct Log<'l>(&'l AtomicU32);
    impl Drop for Log<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(100, Relaxed);
        }
    }
    let _log = Log(log);
    NAMES[number].len()
}
