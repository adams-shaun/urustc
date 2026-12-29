//! A `const` operand of assembly can be a thin pointer. The template has the
//! symbol of what it points to, and the distance from it.
#![feature(asm_const_ptr)]
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, global_asm, naked_asm};
use std::ptr;

static TABLE: [u32; 4] = [10, 11, 12, 13];
static mut COUNT: u32 = 5;

trait Named {
    const ID: u32;
    fn name() -> u32;
}

impl Named for u8 {
    const ID: u32 = 8;
    fn name() -> u32 {
        80
    }
}

impl Named for u16 {
    const ID: u32 = 16;
    fn name() -> u32 {
        160
    }
}

/// Each instance has an object and a function of its own.
#[inline(never)]
fn described<T: Named>() -> (u32, u32) {
    let (id, name);
    unsafe {
        asm!("mov {:e}, dword ptr [rip + {}]", out(reg) id, const &T::ID);
        asm!(
            "call {}",
            const T::name as fn() -> u32,
            out("eax") name,
            clobber_abi("C"),
        );
    }
    (id, name)
}

extern "C" fn triple(x: u32) -> u32 {
    x * 3
}

// A function item and a closure are function pointers here.
#[unsafe(naked)]
extern "C" fn jump(x: u32) -> u32 {
    naked_asm!("jmp {}", const triple)
}

global_asm!(
    ".globl constant_sum",
    "constant_sum:",
    "mov eax, dword ptr [rip + {inside}]",
    "add eax, dword ptr [rip + {own} + 4]",
    "ret",
    inside = const &TABLE[2],
    own = const &[1_u32, 100],
);

unsafe extern "C" {
    fn constant_sum() -> u32;
}

/// A pointer to nothing is a number, and so is one to an object without bytes.
fn numbers() -> [usize; 4] {
    let (null, address, unit, past);
    unsafe {
        asm!(
            "mov {}, {}",
            "mov {}, {}",
            "mov {}, {}",
            "mov {}, {}",
            out(reg) null,
            const ptr::null::<u8>(),
            out(reg) address,
            const ptr::without_provenance::<u8>(0x1234_5678_9abc),
            out(reg) unit,
            const &(),
            out(reg) past,
            const ptr::from_ref(&[0_u64; 0]).cast::<u8>().wrapping_add(3),
        );
    }
    [null, address, unit, past]
}

#[cfg(WIDE)]
fn wide() {
    unsafe { asm!("lea {}, [rip + {}]", out(reg) _, const &TABLE[..]) }
}

#[cfg(FLOAT)]
fn float() {
    unsafe { asm!("mov {}, {}", out(reg) _, const 1.5_f32) }
}

#[cfg(WIDE_REGISTER)]
fn wide_register(object: *const (u8, [u8])) {
    unsafe { asm!("/* {} */", in(reg) object) }
}

#[cfg(UNSIZED)]
fn unsized_register<T: ?Sized>(object: *const T) {
    unsafe { asm!("/* {} */", in(reg) object) }
}

fn main() {
    let (second, before, count);
    unsafe {
        asm!(
            "mov {second:e}, dword ptr [rip + {table}]",
            "add {second:e}, dword ptr [rip + {table} + 8]",
            "mov {before:e}, dword ptr [rip + {past} - 16]",
            "inc dword ptr [rip + {count}]",
            second = out(reg) second,
            before = out(reg) before,
            table = const &TABLE[1],
            past = const (&raw const TABLE).wrapping_add(1),
            count = const &raw mut COUNT,
        );
        count = COUNT;
    }
    let (second, before): (u32, u32) = (second, before);
    println!("{second} {before} {count}");
    println!("{:?} {:?}", described::<u8>(), described::<u16>());
    println!("{} {}", jump(5), unsafe { constant_sum() });
    println!("{:x?}", numbers());
    let seven: fn() -> u32;
    unsafe { asm!("lea {}, [rip + {}]", out(reg) seven, const || 7_u32) }
    println!("{}", seven());
}
