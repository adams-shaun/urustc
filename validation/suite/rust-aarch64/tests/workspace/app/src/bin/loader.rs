//! Loads the plugin while other threads run, and calls it from several.
//! Only how a library is opened differs between the systems.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::ffi::{CString, c_void};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
mod system {
    use std::ffi::{CStr, c_char, c_int, c_void};

    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }

    const NOW: c_int = 2;

    pub fn open(name: &CStr) -> *mut c_void {
        let library = unsafe { dlopen(name.as_ptr(), NOW) };
        assert!(!library.is_null(), "{:?}", unsafe {
            CStr::from_ptr(dlerror())
        });
        library
    }

    pub fn find(library: *mut c_void, name: &CStr) -> *mut c_void {
        unsafe { dlsym(library, name.as_ptr()) }
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::{CStr, c_char, c_void};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    pub fn open(name: &CStr) -> *mut c_void {
        let library = unsafe { LoadLibraryA(name.as_ptr()) };
        assert!(!library.is_null(), "{}", std::io::Error::last_os_error());
        library
    }

    pub fn find(library: *mut c_void, name: &CStr) -> *mut c_void {
        unsafe { GetProcAddress(library, name.as_ptr()) }
    }
}

macro_rules! symbol {
    ($library:expr, $name:literal: $type:ty) => {{
        let address = system::find($library, $name);
        assert!(!address.is_null(), "{:?}", $name);
        unsafe { std::mem::transmute::<*mut c_void, $type>(address) }
    }};
}

fn main() {
    let (start, started) = std::sync::mpsc::channel::<extern "C" fn(u64) -> u64>();
    let earlier = std::thread::spawn(move || started.recv().unwrap()(100));

    // Cargo's variable for the loader has the folder of the library.
    let name = CString::new(format!("{DLL_PREFIX}plugin{DLL_SUFFIX}")).unwrap();
    let library = system::open(&name);
    let add = symbol!(library, c"plugin_add": extern "C" fn(u64) -> u64);
    let mix = symbol!(library, c"plugin_mix":
        extern "C" fn(u64, u64, u64, u64, u64, u64, u64, f64) -> f64);
    let name = symbol!(library, c"plugin_name": extern "C" fn(u64) -> usize);
    let many = symbol!(library, c"plugin_many": extern "C" fn(u64) -> u64);
    let threads = symbol!(library, c"plugin_threads": extern "C" fn() -> u64);
    let variables = symbol!(library, c"plugin_variables": extern "C" fn() -> usize);

    start.send(add).unwrap();
    println!("{} {} {}", add(1), add(2), earlier.join().unwrap());
    println!("{}", mix(1, 2, 3, 4, 5, 6, 7, 0.5));
    println!("{} {}", name(10), name(200));
    println!("{:?}", [1, 2, 3, 5, 8].map(|seed| many(seed)));
    println!("{} {}", threads(), add(0));
    println!("{}", variables() == std::env::vars_os().count());

    let limit = symbol!(library, c"GAUGE_LIMIT": &'static AtomicU64);
    let within = symbol!(library, c"gauge_within": extern "C" fn(u64) -> bool);
    let check = symbol!(library, c"plugin_check": extern "C" fn() -> extern "C" fn(u64) -> bool)();
    print!("{} ", check(12));
    limit.store(20, Ordering::Relaxed);
    println!("{} {}", check(12), check as usize == within as usize);
}
