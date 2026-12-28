//! Addresses in assembly whose displacement stands before the brackets, with
//! operands of every kind in either place.

use std::arch::{asm, global_asm, naked_asm};

static TABLE: [u32; 6] = [10, 11, 12, 13, 14, 15];

#[repr(C)]
struct Frame {
    saved: [u64; 3],
    top: u64,
}

#[unsafe(naked)]
extern "C" fn exchange(frame: *mut Frame, value: u64) -> u64 {
    naked_asm!(
        "
        // Below the end of the frame.
        mov rax, -0x8[rdi + {size}]
        mov -0x8[rdi + {size}], rsi     # the new value
        ret
        ",
        size = const size_of::<Frame>(),
    )
}

fn elements(index: usize) -> [u32; 3] {
    let (next, third, first): (u32, u32, u32);
    unsafe {
        asm!(
            "lea {base}, {table}[rip]",
            "mov {next:e}, 4[{base}][{index} * {size}]",
            "mov {third:e}, dword ptr {table} + 2 * {size}[rip]",
            "mov {first:e}, dword ptr {table}[rip + 0]",
            table = sym TABLE,
            size = const size_of::<u32>(),
            index = in(reg) index,
            base = out(reg) _,
            next = out(reg) next,
            third = lateout(reg) third,
            first = lateout(reg) first,
        );
    }
    [next, third, first]
}

extern "C" fn triple(value: u64) -> u64 {
    value * 3
}

/// Calls through the slot of the global offset table.
fn attached(value: u64) -> [u64; 2] {
    let (written, moved);
    unsafe {
        asm!(
            "call {function}@GOTPCREL[rip]",
            function = sym triple,
            in("rdi") value,
            lateout("rax") written,
            clobber_abi("C"),
        );
        asm!(
            "call qword ptr [rip + {function}@GOTPCREL]",
            function = sym triple,
            in("rdi") value + 1,
            lateout("rax") moved,
            clobber_abi("C"),
        );
    }
    [written, moved]
}

/// The thread pointer is the first word it points to.
fn thread_pointer() -> bool {
    let (written, inside): (u64, u64);
    unsafe {
        asm!("mov {}, qword ptr fs:0", out(reg) written);
        asm!("mov {}, fs:[0]", out(reg) inside);
    }
    written == inside && unsafe { *(written as *const u64) } == written
}

global_asm!(
    ".globl advance",
    "advance:",
    "add dword ptr {counter}[rip], edi",
    "mov eax, {counter}[rip]",
    "ret",
    counter = sym COUNTER,
);

static mut COUNTER: u32 = 5;

unsafe extern "C" {
    fn advance(by: u32) -> u32;
}

#[cfg(REGISTER)]
fn rejected(a: u64, b: u64) {
    unsafe { asm!("mov {0}, {1}[{0}]", inout(reg) a => _, in(reg) b) }
}

#[cfg(WIDE)]
fn rejected(a: u64, b: u64) {
    unsafe { asm!("mov {0}, 0x7fffffff[{0} + {1} + 1]", inout(reg) a => _, in(reg) b) }
}

fn main() {
    let mut frame = Frame {
        saved: [1, 2, 3],
        top: 4,
    };
    let old = exchange(&mut frame, 9);
    println!("{old} {} {:?}", frame.top, frame.saved);
    println!("{:?} {:?}", elements(0), elements(4));
    println!("{:?}", attached(5));
    println!("{}", thread_pointer());
    println!("{} {}", unsafe { advance(2) }, unsafe { advance(3) });
    #[cfg(any(REGISTER, WIDE))]
    rejected(1, 2);
}
