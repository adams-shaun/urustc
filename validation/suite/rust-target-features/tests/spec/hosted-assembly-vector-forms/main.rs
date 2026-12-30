//! Vector instructions and string instructions in assembly: their encodings,
//! and what some of them compute.
#![cfg(target_arch = "x86_64")]
use std::arch::{asm, global_asm};

/// Puts every instruction after its length, to be read as data.
macro_rules! encodings {
    ($($instruction:literal)*) => {
        global_asm!(
            ".globl encoded",
            "encoded:",
            $(".byte 3f - 2f", concat!("2: ", $instruction), "3:",)*
        );
        const INSTRUCTIONS: &[&str] = &[$($instruction),*];
    };
}

encodings! {
    // One operand may be memory, which often has less than a register.
    "ucomisd xmm1, qword ptr [rdi]"
    "cvtps2pd xmm9, qword ptr [rdi]"
    "cvttpd2dq xmm1, xmm9"
    "pmovsxbq xmm1, word ptr [rdi]"
    "phaddd xmm9, xmmword ptr [r9]"
    "pmulld xmm1, xmm2"
    "ptest xmm1, xmm9"
    "blendvps xmm1, xmm2, xmm0"
    "lddqu xmm1, [rdi]"
    // Halves and pairs of registers.
    "movhps xmm9, qword ptr [rdi]"
    "movlpd qword ptr [rdi], xmm1"
    "movhlps xmm1, xmm9"
    "maskmovdqu xmm1, xmm2"
    // Numbers in general registers.
    "cvtsi2sd xmm1, r9"
    "cvtsi2ss xmm9, dword ptr [rdi]"
    "cvttsd2si r9, xmm1"
    "cvtss2si eax, dword ptr [rdi]"
    // Lanes. `pextrw` names a register and memory in different places.
    "pinsrb xmm1, byte ptr [rdi], 7"
    "pinsrw xmm1, eax, 7"
    "pextrw eax, xmm9, 7"
    "pextrw word ptr [rdi], xmm9, 7"
    "extractps rax, xmm1, 2"
    "insertps xmm1, dword ptr [rdi], 16"
    "roundsd xmm1, qword ptr [rdi], 1"
    "shufps xmm1, xmm9, 27"
    "pshufhw xmm1, xmm9, 27"
    "pcmpistri xmm1, xmm2, 12"
    // A comparison is part of the name, or a number.
    "cmpnltsd xmm1, xmm9"
    "cmpsd xmm1, xmm9, 5"
    "vcmpge_oqps ymm1, ymm2, ymm9"
    // With AVX. Some names have a second form for other operands.
    "vmovq xmm1, xmm9"
    "vcvtsi2sd xmm1, xmm2, r9"
    "vcvttss2si rax, xmm9"
    "vcvtpd2ps xmm1, ymmword ptr [rdi]"
    "vcvtps2ph qword ptr [rdi], xmm1, 0"
    "vpmovzxwd ymm1, xmmword ptr [rdi]"
    "vmovddup xmm1, qword ptr [rdi]"
    "vmovlps xmm1, xmm2, qword ptr [rdi]"
    "vpinsrd xmm1, xmm2, dword ptr [rdi], 1"
    "vpextrw eax, xmm9, 1"
    "vpextrw word ptr [rdi], xmm1, 1"
    "vpermilps ymm1, ymm2, 27"
    "vpermilps ymm1, ymm2, ymm9"
    "vpermq ymm1, ymm9, 27"
    "vpsllvq ymm1, ymm2, ymm9"
    "vmaskmovpd ymmword ptr [rdi], ymm1, ymm9"
    "vblendvpd xmm1, xmm2, xmm9, xmm3"
    "vaesenc xmm1, xmm2, xmm9"
    "vroundss xmm1, xmm2, dword ptr [rdi], 3"
    // The operands of a string instruction add nothing but a segment.
    "movsb byte ptr es:[rdi], byte ptr [rsi]"
    "movsq qword ptr es:[rdi], qword ptr gs:[rsi]"
    "cmpsd dword ptr [rsi], dword ptr es:[rdi]"
    "scasw ax, word ptr es:[rdi]"
    "lodsd eax, dword ptr fs:[rsi]"
    "rep stosq qword ptr es:[rdi], rax"
    "insd dword ptr es:[rdi], dx"
}

unsafe extern "C" {
    static encoded: [u8; 1024];
}

/// The other syntax has the operands the other way round, and names their
/// widths by suffixes.
fn dot(a: [f32; 4], b: &[f32; 4], scale: i64) -> (f64, i64) {
    let (sum, rounded);
    unsafe {
        asm!(
            "mulps ({b}), {a}",
            "movhlps {a}, {t}",
            "addps {a}, {t}",
            "movshdup {t}, {a}",
            "addss {a}, {t}",
            "cvtss2sd {t}, {t}",
            "cvtsi2sdq {scale}, {a}",
            "mulsd {a}, {t}",
            "cvttsd2siq {t}, {rounded}",
            a = inout(xmm_reg) std::arch::x86_64::_mm_loadu_ps(a.as_ptr()) => _,
            b = in(reg) &std::arch::x86_64::_mm_loadu_ps(b.as_ptr()),
            t = out(xmm_reg) sum,
            scale = in(reg) scale,
            rounded = out(reg) rounded,
            options(att_syntax, readonly, nostack),
        );
    }
    (sum, rounded)
}

/// The lanes of `a` that are less than those of `b`, a bit for each.
fn less(a: [f32; 4], b: [f32; 4]) -> u32 {
    let mask;
    unsafe {
        asm!(
            "cmpltps {a}, {b}",
            "movmskps {mask:e}, {a}",
            a = inout(xmm_reg) std::arch::x86_64::_mm_loadu_ps(a.as_ptr()) => _,
            b = in(xmm_reg) std::arch::x86_64::_mm_loadu_ps(b.as_ptr()),
            mask = out(reg) mask,
        );
    }
    mask
}

fn position(text: &[u8], byte: u8) -> usize {
    let rest: usize;
    unsafe {
        asm!(
            "repne scasb al, byte ptr es:[rdi]",
            inout("rcx") text.len() => rest,
            inout("rdi") text.as_ptr() => _,
            in("al") byte,
            options(readonly, nostack),
        );
    }
    text.len() - rest - 1
}

#[cfg(NAME)]
fn rejected() {
    // Only AVX has more than eight comparisons.
    unsafe { asm!("cmpeq_uqps xmm0, xmm1", out("xmm0") _) }
}

#[cfg(WIDTH)]
fn rejected() {
    // Without a suffix or a size, nothing tells how much is read.
    unsafe { asm!("cvtsi2sd xmm0, [rsp]", out("xmm0") _) }
}

fn main() {
    let mut rest = unsafe { &encoded[..] };
    for instruction in INSTRUCTIONS {
        let bytes = &rest[1..=usize::from(rest[0])];
        rest = &rest[1 + bytes.len()..];
        println!("{instruction}: {bytes:02x?}");
    }
    println!(
        "{:?}",
        dot([1.0, 2.0, 3.0, 4.0], &[0.5, 0.25, 2.0, 1.5], -3)
    );
    println!(
        "{:04b}",
        less([1.0, f32::NAN, -0.0, 3.0], [2.0, 5.0, 0.0, 4.0])
    );
    println!("{}", position(b"the operands of scasb", b's'));
    #[cfg(any(NAME, WIDTH))]
    rejected();
}
