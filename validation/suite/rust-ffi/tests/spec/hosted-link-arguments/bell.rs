//! A bell with two names for its clapper.

#![feature(link_arg_attribute)]

// The linker driver reads `-Wl,` and splits the argument itself.
#[link(
    name = "-Wl,--defsym=bell_ring=bell_strike",
    kind = "link-arg",
    modifiers = "+verbatim"
)]
unsafe extern "C" {
    safe fn bell_ring(times: u32) -> u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn bell_strike(times: u32) -> u32 {
    times * 10
}

pub fn strike(times: u32) -> u32 {
    bell_strike(times)
}

pub fn ring(times: u32) -> u32 {
    bell_ring(times) + 1
}
