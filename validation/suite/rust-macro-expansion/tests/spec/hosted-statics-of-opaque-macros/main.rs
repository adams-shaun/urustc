//! A name that a `macro` item writes itself belongs to its expansion, of items too. So each
//! use has its own static, and no one else can name it.
#![feature(decl_macro)]

macro counter($name:ident, $first:expr) {
    static HELD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new($first);
    fn step() -> u32 {
        HELD.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }
    let $name = step;
}

macro named($name:ident) {
    // This one has the name that the caller wrote.
    static $name: &str = concat!("the caller's ", stringify!($name));
}

macro_rules! plain {
    ($name:ident) => {
        const INSIDE: u32 = 7;
        let $name = INSIDE;
    };
}

fn main() {
    counter!(one, 10);
    counter!(two, 20);
    println!("{} {} {}", one(), one(), two());
    named!(OWN);
    println!("{OWN}");
    // Items of `macro_rules!` are in the caller's scope.
    plain!(seven);
    println!("{seven} {INSIDE}");
    #[cfg(OUTSIDE)]
    println!("{HELD:?}");
}
