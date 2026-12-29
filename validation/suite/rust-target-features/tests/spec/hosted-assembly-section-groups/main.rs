//! Sections that `asm!` shares: a trace point records its place in one, and
//! what all records need is defined once.
#![cfg(target_arch = "x86_64")]
#![allow(named_asm_labels)]
use std::arch::{asm, global_asm};

/// Notes its address and argument, as a tracing tool would look them up.
macro_rules! trace_point {
    ($kind:literal, $value:expr) => {
        asm!(
            "990: nop",
            ".ifndef trace_base",
            ".pushsection trace_bases, \"aGR\", \"progbits\", trace_base, comdat",
            ".weak trace_base",
            ".hidden trace_base",
            "trace_base: .quad 0",
            ".popsection",
            ".endif",
            ".pushsection trace_points, \"aR\", @progbits",
            ".balign 8",
            ".quad 990b - ., {kind}",
            ".popsection",
            kind = const $kind,
            in("rdi") $value,
            options(nomem, nostack, preserves_flags),
        )
    };
}

global_asm!(
    ".pushsection trace_bases, \"aGR\", %progbits, only_global, comdat",
    ".quad 0",
    ".popsection",
);

unsafe extern "C" {
    static __start_trace_points: [i64; 2];
    static __stop_trace_points: [i64; 2];
    static __start_trace_bases: u64;
    static __stop_trace_bases: u64;
}

#[inline(never)]
fn first(value: u32) -> u32 {
    unsafe { trace_point!(5, value) };
    value + 1
}

#[inline(never)]
fn second(value: u32) -> u32 {
    unsafe { trace_point!(7, value) };
    unsafe { trace_point!(9, value) };
    value + 2
}

#[cfg(SIGNATURE)]
fn rejected() {
    unsafe { asm!(".pushsection grouped, \"aG\", @progbits", ".popsection") }
}

#[cfg(LINKAGE)]
fn rejected() {
    unsafe {
        asm!(
            ".pushsection grouped, \"aG\", @progbits, name, once",
            ".popsection"
        )
    }
}

#[cfg(TYPE)]
fn rejected() {
    unsafe { asm!(".pushsection typed, \"a\", \"unheard\"", ".popsection") }
}

fn main() {
    println!("{} {}", first(1), second(2));
    let points = unsafe {
        let start = &raw const __start_trace_points;
        let count = (&raw const __stop_trace_points).offset_from(start);
        std::slice::from_raw_parts(start, count as usize)
    };
    let mut kinds: Vec<_> = points.iter().map(|point| point[1]).collect();
    kinds.sort();
    println!("{kinds:?}");
    let nop = |point: &[i64; 2]| unsafe {
        *point.as_ptr().cast::<u8>().offset(point[0] as isize) == 0x90
    };
    println!("{}", points.iter().all(nop));
    let bases =
        unsafe { (&raw const __stop_trace_bases).offset_from(&raw const __start_trace_bases) };
    println!("{bases}");
    #[cfg(any(SIGNATURE, LINKAGE, TYPE))]
    rejected();
}
