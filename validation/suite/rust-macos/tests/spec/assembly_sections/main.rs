//! Data that assembly defines: sections, zeroed storage and a thread's variable, which has
//! a description of three words.
#![feature(thread_local)]

use std::arch::{asm, global_asm};
use std::cell::Cell;

global_asm!(
    ".section __DATA,__steps",
    ".globl _steps",
    ".p2align 3",
    "_steps: .quad {function}",
    ".quad _steps + 16",
    ".long 7, Lend - _steps",
    "Lend:",
    ".section __DATA,__steps_too,regular,no_dead_strip",
    ".quad 5",
    // By its name alone from here on.
    ".section __DATA,__steps",
    ".long 8",
    ".text",
    ".const",
    ".globl _words",
    ".p2align 2",
    "_words: .long 1, 2, _words_end - _words",
    "_words_end:",
    ".cstring",
    ".globl _name",
    "_name: .asciz \"in cstring\"",
    ".zerofill __DATA,__bss,_zeroed,64,4",
    ".globl _zeroed",
    ".comm _shared,24,3",
    ".lcomm _mine,8,3",
    // The variable of a thread: its first value, its zeros, and what describes it.
    ".tdata",
    ".p2align 2",
    "_count$tlv$init: .long 40",
    ".tbss _more$tlv$init, 8, 3",
    ".section __DATA,__thread_vars,thread_local_variables",
    ".globl _count",
    "_count: .quad __tlv_bootstrap, 0, _count$tlv$init",
    ".globl _more",
    "_more: .quad __tlv_bootstrap, 0, _more$tlv$init",
    ".text",
    ".subsections_via_symbols",
    function = sym seven,
);

extern "C" fn seven() -> u32 {
    7
}

thread_local! {
    /// The compiler describes this one, in the same section.
    static OURS: Cell<u32> = const { Cell::new(3) };
}

#[repr(C)]
struct Steps {
    function: extern "C" fn() -> u32,
    next: *const u32,
    numbers: [u32; 3],
}

unsafe extern "C" {
    static steps: Steps;
    static words: [u32; 3];
    static name: [u8; 11];
    static zeroed: [u64; 8];
    static mut shared: [u64; 3];
    #[thread_local]
    static mut count: u32;
    #[thread_local]
    static mut more: u64;
}

/// A template may leave data in another section and go on in its own.
fn told() -> &'static str {
    let (start, size): (*const u8, usize);
    unsafe {
        #[cfg(target_arch = "aarch64")]
        asm!(
            ".pushsection __TEXT,__told",
            "2: .ascii \"told by a template\"",
            "3: .byte 0",
            ".popsection",
            "adrp {0}, 2b@PAGE",
            "add {0}, {0}, 2b@PAGEOFF",
            "adrp {1}, 3b@PAGE",
            "add {1}, {1}, 3b@PAGEOFF",
            "sub {1}, {1}, {0}",
            out(reg) start, out(reg) size,
        );
        #[cfg(target_arch = "x86_64")]
        asm!(
            ".pushsection __TEXT,__told",
            "2: .ascii \"told by a template\"",
            "3: .byte 0",
            ".popsection",
            "lea {0}, [rip + 2b]",
            "lea {1}, [rip + 3b]",
            "sub {1}, {0}",
            out(reg) start, out(reg) size,
        );
        std::str::from_utf8(std::slice::from_raw_parts(start, size)).unwrap()
    }
}

fn main() {
    unsafe {
        println!(
            "{} {}",
            (steps.function)(),
            steps.next == &raw const steps.numbers[0]
        );
        println!("{:?} {:?}", steps.numbers, words);
        println!("{}", std::str::from_utf8(&name[..10]).unwrap());
        shared[2] = 9;
        println!(
            "{:?} {:?}",
            zeroed.iter().sum::<u64>(),
            (&raw const shared).read()
        );
        println!("{}", (&raw const zeroed).addr() % 16);
        let add = |by: u32| {
            count += by;
            more += u64::from(by);
            OURS.set(OURS.get() + by);
            (count, more, OURS.get())
        };
        println!("{:?} {:?}", add(1), add(1));
        println!("{:?}", std::thread::spawn(move || add(5)).join().unwrap());
    }
    println!("{}", told());
}
