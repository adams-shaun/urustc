//! A weak definition is for a program without another one of that name.
#![feature(linkage)]

/// It replaces the function of the library, whose own calls get here too.
#[unsafe(no_mangle)]
extern "C" fn hook_added(x: i32) -> i32 {
    unsafe { hook_calls += 1 };
    x * 10
}

#[unsafe(no_mangle)]
static HOOK_LIMITS: [i32; 2] = [70, 80];

unsafe extern "C" {
    static mut hook_calls: i32;
    // The address of the variable above, not its value.
    #[linkage = "weak"]
    #[link_name = "hook_calls"]
    static CALLS: *const i32;
    #[linkage = "extern_weak"]
    #[link_name = "hook_that_nobody_defines"]
    static ABSENT: Option<unsafe extern "C" fn()>;
}

/// Only its name says that a definition may differ.
struct Local;

impl Local {
    #[linkage = "weak_odr"]
    fn same(&self) -> i32 {
        3
    }
}

trait Hooks {
    #[cfg(REQUIRED)]
    #[linkage = "weak"]
    fn required(&self) -> i32;
    #[linkage = "weak"]
    fn provided(&self) -> i32 {
        4
    }
}

impl Hooks for Local {
    #[cfg(REQUIRED)]
    fn required(&self) -> i32 {
        5
    }
}

#[cfg(UNKNOWN)]
#[linkage = "strong"]
fn unknown() {}

#[cfg(CONSTANT)]
#[linkage = "weak"]
const fn constant() {}

#[cfg(TWICE)]
#[linkage = "weak"]
#[linkage = "weak_odr"]
fn twice() {}

unsafe extern "C" {
    #[cfg(TYPE)]
    #[linkage = "extern_weak"]
    static number: i32;
    #[cfg(MUTABLE)]
    #[linkage = "extern_weak"]
    static mut address: *const i32;
}

fn main() {
    println!("{} {}", hooks::sum(), hooks::inlined());
    println!("{:?} {:?}", hooks::limits(), hooks::sizes());
    println!("{}", hooks::own());
    println!("{} {}", Local.same(), Local.provided());
    unsafe {
        println!("{} {}", *CALLS, CALLS == &raw const hook_calls);
        println!("{}", ABSENT.is_none());
    }
}
