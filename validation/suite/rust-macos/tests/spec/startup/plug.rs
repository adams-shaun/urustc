//! A crate that starts by itself wherever a program uses it.
use std::sync::atomic::{AtomicU32, Ordering};

pub static STARTED: AtomicU32 = AtomicU32::new(0);

#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static START: extern "C" fn() = {
    extern "C" fn start() {
        STARTED.fetch_add(5, Ordering::Relaxed);
    }
    start
};
