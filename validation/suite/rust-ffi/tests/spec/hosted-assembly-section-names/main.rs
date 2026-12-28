//! Section names that are a part of the assembly.

use std::arch::{global_asm, naked_asm};

// The name is a part of the assembly.
#[unsafe(naked)]
#[unsafe(link_section = "\"naked code\"")]
extern "C" fn quoted() -> u32 {
    naked_asm!("mov eax, 5", "ret")
}

#[unsafe(naked)]
#[unsafe(link_section = "naked-code:{x}")]
extern "C" fn written() -> u32 {
    naked_asm!("mov eax, 6", "ret")
}

global_asm!(
    ".pushsection \"read only\",\"a\",@progbits",
    ".globl section_names_byte",
    "section_names_byte: .byte 8",
    ".popsection",
    ".pushsection odd/name={{1}},\"a\",@progbits",
    ".globl section_names_other",
    "section_names_other: .byte 9",
    ".popsection",
);

unsafe extern "C" {
    safe static section_names_byte: u8;
    safe static section_names_other: u8;
}

#[cfg(NAKED_SPACE)]
#[unsafe(naked)]
#[unsafe(link_section = "naked code")]
extern "C" fn spaced() {
    naked_asm!("ret")
}

#[cfg(NAKED_EMPTY)]
#[unsafe(naked)]
#[unsafe(link_section = "")]
extern "C" fn unnamed() {
    naked_asm!("ret")
}

fn main() {
    println!("{} {}", quoted(), written());
    println!("{section_names_byte} {section_names_other}");
    #[cfg(NAKED_SPACE)]
    spaced();
    #[cfg(NAKED_EMPTY)]
    unnamed();
}
