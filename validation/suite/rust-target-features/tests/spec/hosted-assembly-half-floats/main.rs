//! A register of x86 holds the bits of an `f16`. A vector register has them in
//! its lowest lane, and what is above them is not part of the value.
#![feature(f16)]
#![cfg(target_arch = "x86_64")]
use std::arch::asm;

fn through_vector(x: f16) -> f16 {
    let y;
    unsafe { asm!("movaps {}, {}", out(xmm_reg) y, in(xmm_reg) x) }
    y
}

fn doubled_bits(mut x: f16) -> f16 {
    // The other bits of the register are lost.
    unsafe {
        asm!("pcmpeqd xmm7, xmm7", "paddw {}, {0}", "pslldq xmm7, 2", "por {0}, xmm7", inout(xmm_reg) x, out("xmm7") _)
    }
    x
}

fn to_word(x: f16) -> u32 {
    let word: u32;
    unsafe { asm!("movzx {:e}, {:x}", out(reg) word, in(reg) x) }
    word
}

fn from_word(word: u32) -> [f16; 3] {
    let mut parts = [0.0_f16; 3];
    unsafe {
        asm!("mov {:e}, {:e}", "mov eax, {1:e}", out(reg) parts[1], in(reg) word, out("rax") _);
    }
    parts
}

#[cfg(BYTE)]
fn byte(x: f16) {
    unsafe { asm!("/* {} */", in(reg_byte) x) }
}

fn main() {
    println!("{}", through_vector(1.5) as f32);
    println!("{:x}", doubled_bits(0.00001).to_bits());
    println!("{:x}", to_word(-2.0));
    println!("{:?}", from_word(0xffff_4200).map(|x| x as f32));
}
