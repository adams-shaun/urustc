//! `#[link]` on a block of Rust functions is checked, but names no library:
//! only code in other languages is in one.

// No such library is on any computer.
#[link(name = "no_such_library")]
unsafe extern "Rust" {
    safe fn stock(of: &str) -> usize;
}

#[link(
    name = "no_such_archive",
    kind = "static",
    modifiers = "+whole-archive"
)]
unsafe extern "Rust" {
    static SHELVES: [usize; 2];
}

mod store {
    #[unsafe(no_mangle)]
    fn stock(of: &str) -> usize {
        of.len()
    }

    #[unsafe(no_mangle)]
    static SHELVES: [usize; 2] = [3, 4];
}

// Windows can find a function by its number in a library. A block without
// `#[link]` doesn't say which library that is.
#[allow(dead_code)]
unsafe extern "C" {
    #[link_ordinal(0xffff)]
    fn last();
}

#[cfg(number)]
#[link(name = "c")]
unsafe extern "C" {
    #[link_ordinal(3)]
    fn getpid() -> i32;
}

#[cfg(two_numbers)]
unsafe extern "C" {
    #[link_ordinal(3, 4)]
    fn getpid() -> i32;
}

#[cfg(large)]
unsafe extern "C" {
    #[link_ordinal(65536)]
    fn getpid() -> i32;
}

#[cfg(typed)]
unsafe extern "C" {
    #[link_ordinal(3u16)]
    fn getpid() -> i32;
}

#[cfg(named)]
unsafe extern "C" {
    #[link_ordinal(3)]
    #[link_name = "getpid"]
    fn process() -> i32;
}

#[cfg(again)]
unsafe extern "C" {
    #[link_ordinal(3)]
    #[link_ordinal(3)]
    fn getpid() -> i32;
}

#[cfg(assigned)]
unsafe extern "C" {
    #[link_ordinal = 3]
    static environ: *const u8;
}

fn main() {
    println!("{} {:?}", stock("nails"), unsafe { SHELVES });
}
