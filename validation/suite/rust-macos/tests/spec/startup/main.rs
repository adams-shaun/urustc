//! Functions that run before `main`: `dyld` calls each that a section of this type names. They
//! take the arguments, the environment and what the kernel says.

use std::ffi::{CStr, c_char, c_int};
use std::sync::atomic::{AtomicU32, Ordering};

static CALLED: AtomicU32 = AtomicU32::new(0);

type Start = extern "C" fn(c_int, *const *const c_char, *const *const c_char, *const *const c_char);

extern "C" fn counts(
    count: c_int,
    arguments: *const *const c_char,
    environment: *const *const c_char,
    _: *const *const c_char,
) {
    let named = unsafe { !(*arguments).is_null() && !CStr::from_ptr(*arguments).is_empty() };
    CALLED.fetch_add(
        count as u32 * 100 + u32::from(named) * 10 + u32::from(!environment.is_null()),
        Ordering::Relaxed,
    );
}

#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static COUNTS: Start = counts;

/// Two in one static: the section is a table.
#[used]
#[unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs")]
static TWICE: [extern "C" fn(); 2] = [adds, adds];

extern "C" fn adds() {
    CALLED.fetch_add(1000, Ordering::Relaxed);
}

unsafe extern "C" {
    fn atexit(function: extern "C" fn()) -> c_int;
}

extern "C" fn at_the_end() {
    println!("ends after {}", plug::STARTED.load(Ordering::Relaxed));
}

fn main() {
    println!("{}", CALLED.load(Ordering::Relaxed));
    println!("{}", plug::STARTED.load(Ordering::Relaxed));
    unsafe { atexit(at_the_end) };
}
