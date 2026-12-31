use super::*;
use crate::optimizer_h::{OptimizerOptions, optimize_program};

fn compile_lowir_o3(source: &str, run_opt: bool) -> ObjectFile {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"bitops_bulk.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    if run_opt {
        let mut opts = OptimizerOptions {
            level: 3,
            ..Default::default()
        };
        opts.configure_target(Target::Linux);
        optimize_program(&mut program, &opts, None).unwrap();
    }
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    out
}

fn sym_bytes<'a>(out: &'a ObjectFile, want: &[u8]) -> &'a [u8] {
    let text = out
        .sections
        .iter()
        .find(|s| s.kind == SectionKind::Text)
        .expect(".text missing");
    let sym = out
        .symbols
        .iter()
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == want
        })
        .unwrap_or_else(|| panic!("missing symbol {}", String::from_utf8_lossy(want)));
    &text.bytes[sym.value as usize..(sym.value + sym.size) as usize]
}

fn has_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn popcnt_tzcnt_lzcnt_emit_hardware_opcodes_and_preserve_zero_semantics() {
    let source = r#"
function @pop32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary popcount u32 %x
    return u32 %c
}
function @pop64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary popcount i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @tz32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt u32 %x
    return u32 %c
}
function @tz64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @lz32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt u32 %x
    return u32 %c
}
function @lz64(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @clz64_portable(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary clz i64 %x
    %t = convert trunc u32 i64 %c
    return u32 %t
}
function @tz_zero_const() -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt u32 0
    return u32 %c
}
function @lz_zero_const64() -> i64 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt i64 0
    return i64 %c
}
function @tz64_can_be_64(%x : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt i64 %x
    %eq = cmp eq i64 %c, 64
    return i1 %eq
}
function @lz32_can_be_32(%x : u32) -> i1 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt u32 %x
    %eq = cmp eq u32 %c, 32
    return i1 %eq
}
"#;
    let out = compile_lowir_o3(source, true);

    // 32-bit and 64-bit popcnt: F3 0F B8 /r and F3 48 0F B8 /r
    assert!(has_subslice(sym_bytes(&out, b"pop32"), &[0xf3, 0x0f, 0xb8]));
    assert!(has_subslice(
        sym_bytes(&out, b"pop64"),
        &[0xf3, 0x48, 0x0f, 0xb8]
    ));

    // 32-bit and 64-bit tzcnt: F3 0F BC /r and F3 48 0F BC /r
    assert!(has_subslice(sym_bytes(&out, b"tz32"), &[0xf3, 0x0f, 0xbc]));
    assert!(has_subslice(
        sym_bytes(&out, b"tz64"),
        &[0xf3, 0x48, 0x0f, 0xbc]
    ));

    // 32-bit and 64-bit lzcnt: F3 0F BD /r and F3 48 0F BD /r, WITHOUT xor $31/$63
    let lz32 = sym_bytes(&out, b"lz32");
    assert!(has_subslice(lz32, &[0xf3, 0x0f, 0xbd]), "{lz32:02x?}");
    assert!(!has_subslice(lz32, &[0x83, 0xf0, 0x1f]), "{lz32:02x?}");
    let lz64 = sym_bytes(&out, b"lz64");
    assert!(has_subslice(lz64, &[0xf3, 0x48, 0x0f, 0xbd]), "{lz64:02x?}");
    assert!(!has_subslice(lz64, &[0x83, 0xf0, 0x3f]), "{lz64:02x?}");
    assert!(
        !has_subslice(lz64, &[0x48, 0x83, 0xf0, 0x3f]),
        "{lz64:02x?}"
    );

    // Portable clz still emits BSR (0F BD without F3) + XOR $63.
    let clz_port = sym_bytes(&out, b"clz64_portable");
    assert!(
        has_subslice(clz_port, &[0x48, 0x0f, 0xbd]),
        "{clz_port:02x?}"
    );
    assert!(!has_subslice(clz_port, &[0xf3, 0x48, 0x0f, 0xbd]));

    // Constant folding on 0 returns operand width (32 and 64): `movl $32/$64, %eax; ret`.
    assert_eq!(
        sym_bytes(&out, b"tz_zero_const"),
        &[0xb8, 32, 0, 0, 0, 0xc3]
    );
    assert_eq!(
        sym_bytes(&out, b"lz_zero_const64"),
        &[0xb8, 64, 0, 0, 0, 0xc3]
    );

    // `value_simplify` must know `tzcnt` / `lzcnt` can return 64 / 32 on zero
    // (must NOT fold `tzcnt(x) == 64` or `lzcnt(x) == 32` to `xor %eax, %eax`).
    let eq64 = sym_bytes(&out, b"tz64_can_be_64");
    assert!(has_subslice(eq64, &[0xf3, 0x48, 0x0f, 0xbc]), "{eq64:02x?}");
    let eq32 = sym_bytes(&out, b"lz32_can_be_32");
    assert!(has_subslice(eq32, &[0xf3, 0x0f, 0xbd]), "{eq32:02x?}");
}

#[test]
fn variable_rotates_fold_across_u8_u16_u32_i64_and_negated_counts() {
    let source = r#"
function @rotl8(%x : u8, %s : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %st = convert trunc u8 u32 %s
    %sm = binary and u8 %st, 7
    %sub = binary sub u8 8, %sm
    %rm = binary and u8 %sub, 7
    %l = binary shl u8 %x, %sm
    %r = binary ushr u8 %x, %rm
    %o = binary or u8 %l, %r
    return u8 %o
}
function @rotr16(%x : u16, %s : u32) -> u16 [no_inline=yes] {
  block ^entry:
    %st = convert trunc u16 u32 %s
    %sm = binary and u16 %st, 15
    %sub = binary sub u16 16, %sm
    %rm = binary and u16 %sub, 15
    %r = binary ushr u16 %x, %sm
    %l = binary shl u16 %x, %rm
    %o = binary or u16 %r, %l
    return u16 %o
}
function @rotl32(%x : u32, %s : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %sm = binary and u32 %s, 31
    %sub = binary sub u32 32, %sm
    %rm = binary and u32 %sub, 31
    %l = binary shl u32 %x, %sm
    %r = binary ushr u32 %x, %rm
    %o = binary or u32 %l, %r
    return u32 %o
}
function @rotr64(%x : i64, %s : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %sz = convert zext i64 u32 %s
    %sm = binary and i64 %sz, 63
    %sub = binary sub i64 64, %sm
    %rm = binary and i64 %sub, 63
    %r = binary ushr i64 %x, %sm
    %l = binary shl i64 %x, %rm
    %o = binary or i64 %r, %l
    return i64 %o
}
function @rotl64_neg(%x : i64, %s : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %neg = unary neg i64 %s
    %rm = binary and i64 %neg, 63
    %l = binary shl i64 %x, %s
    %r = binary ushr i64 %x, %rm
    %o = binary or i64 %l, %r
    return i64 %o
}
function @rotr64_mem_u8(%x : i64, %sp : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %s = load u8 %sp
    %sz = convert zext i64 u8 %s
    %sm = binary and i64 %sz, 63
    %sub = binary sub i64 64, %sm
    %rm = binary and i64 %sub, 63
    %r = binary ushr i64 %x, %sm
    %l = binary shl i64 %x, %rm
    %o = binary or i64 %r, %l
    return i64 %o
}
"#;
    for run_opt in [false, true] {
        let out = compile_lowir_o3(source, run_opt);

        // u8 rotate_left: `rolb %cl, %al` (D2 C0)
        let r8 = sym_bytes(&out, b"rotl8");
        assert!(has_subslice(r8, &[0xd2, 0xc0]), "opt={run_opt}: {r8:02x?}");
        assert!(r8.len() <= 14, "opt={run_opt}: {r8:02x?}");

        // u16 rotate_right: `rorw %cl, %ax` (66 D3 C8)
        let r16 = sym_bytes(&out, b"rotr16");
        assert!(
            has_subslice(r16, &[0x66, 0xd3, 0xc8]),
            "opt={run_opt}: {r16:02x?}"
        );
        assert!(r16.len() <= 14, "opt={run_opt}: {r16:02x?}");

        // u32 rotate_left: `roll %cl, %eax` (D3 C0)
        let r32 = sym_bytes(&out, b"rotl32");
        assert!(
            has_subslice(r32, &[0xd3, 0xc0]),
            "opt={run_opt}: {r32:02x?}"
        );
        assert!(r32.len() <= 10, "opt={run_opt}: {r32:02x?}");

        // i64 rotate_right: `rorq %cl, %rax` (48 D3 C8)
        let r64 = sym_bytes(&out, b"rotr64");
        assert!(
            has_subslice(r64, &[0x48, 0xd3, 0xc8]),
            "opt={run_opt}: {r64:02x?}"
        );
        assert!(r64.len() <= 12, "opt={run_opt}: {r64:02x?}");

        // i64 rotate_left with (-s) & 63: `rolq %cl, %rax` (48 D3 C0)
        let r64n = sym_bytes(&out, b"rotl64_neg");
        assert!(
            has_subslice(r64n, &[0x48, 0xd3, 0xc0]),
            "opt={run_opt}: {r64n:02x?}"
        );
        assert!(r64n.len() <= 12, "opt={run_opt}: {r64n:02x?}");

        // Folded narrow `u8` memory shift count must emit a 1-byte `movzbl (%rsi), %ecx`
        // (0F B6 0E), never an 8-byte OOB `movq (%rsi), %rcx` (48 8B 0E).
        let r64m = sym_bytes(&out, b"rotr64_mem_u8");
        assert!(
            has_subslice(r64m, &[0x0f, 0xb6, 0x0e]),
            "opt={run_opt}: {r64m:02x?}"
        );
        assert!(
            !has_subslice(r64m, &[0x48, 0x8b, 0x0e]),
            "opt={run_opt}: {r64m:02x?}"
        );
        assert!(
            has_subslice(r64m, &[0x48, 0xd3, 0xc8]),
            "opt={run_opt}: {r64m:02x?}"
        );
    }
}

#[test]
fn overlapping_tails_and_avx2_ymm_bulk_ops_respect_vzeroupper() {
    let source = r#"
function @copy_25_sse(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 25x1 %src, %dst
    return void
}
function @copy_13_sse(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 13x1 %src, %dst
    return void
}
function @zero_29_sse(%dst : ptr) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 29x1 %dst
    return void
}
function @zero_15_sse(%dst : ptr) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 15x1 %dst
    return void
}
function @copy_24_avx2(%dst : ptr, %src : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 24x8 %src, %dst
    return void
}
function @copy_32_avx2(%dst : ptr, %src : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 32x8 %src, %dst
    return void
}
function @copy_53_avx2(%dst : ptr, %src : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 53x1 %src, %dst
    return void
}
function @copy_41_avx2(%dst : ptr, %src : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 41x1 %src, %dst
    return void
}
function @zero_64_avx2(%dst : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 64x8 %dst
    return void
}
function @merged_zero_32_avx2(%dst : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    store i64 0, %dst
    %p8 = index u8 %dst, 8
    store i64 0, %p8
    %p16 = index u8 %dst, 16
    store i64 0, %p16
    %p24 = index u8 %dst, 24
    store i64 0, %p24
    return void
}
"#;
    let out = compile_lowir_o3(source, false);
    let count_2 = |code: &[u8], pat: [u8; 2]| code.windows(2).filter(|w| *w == pat).count();
    let count_3 = |code: &[u8], pat: [u8; 3]| code.windows(3).filter(|w| *w == pat).count();
    let vzeroupper = [0xc5, 0xf8, 0x77];

    // 25B SSE copy: 2 overlapping 16B `movups` loads (0F 10) + 2 `movups` stores (0F 11)
    // at offsets 0 and 9 (25 - 16 = 9).
    let c25 = sym_bytes(&out, b"copy_25_sse");
    assert_eq!(count_2(c25, [0x0f, 0x10]), 2, "{c25:02x?}");
    assert_eq!(count_2(c25, [0x0f, 0x11]), 2, "{c25:02x?}");
    assert_eq!(c25.iter().filter(|&&b| b == 9).count(), 2, "{c25:02x?}");

    // 13B GPR copy: 2 overlapping 8B `movq` loads + 2 `movq` stores at offsets 0 and 5 + `ret`
    // (total <= 18 bytes, vs 4+4=8 instructions without overlapping tail).
    let c13 = sym_bytes(&out, b"copy_13_sse");
    assert!(c13.len() <= 18, "{c13:02x?}");
    assert!(c13.contains(&5), "{c13:02x?}");

    // 29B SSE zero: `xorps` (0F 57) + 2 overlapping 16B `movups` stores (0F 11) at 0 and 13.
    let z29 = sym_bytes(&out, b"zero_29_sse");
    assert_eq!(count_2(z29, [0x0f, 0x57]), 1, "{z29:02x?}");
    assert_eq!(count_2(z29, [0x0f, 0x11]), 2, "{z29:02x?}");
    assert!(z29.contains(&13) && z29.len() <= 13, "{z29:02x?}");

    // 15B GPR zero: 2 overlapping 8B `movq $0` stores at offsets 0 and 7 + `ret` (16 bytes).
    let z15 = sym_bytes(&out, b"zero_15_sse");
    assert_eq!(count_3(z15, [0x48, 0xc7, 0x07]), 1, "{z15:02x?}");
    assert_eq!(count_3(z15, [0x48, 0xc7, 0x47]), 1, "{z15:02x?}");
    assert_eq!(z15.len(), 16, "{z15:02x?}");

    // 24B AVX2 copy: < 32B uses 2x 16B VEX.128 `vmovups %xmm` (C5 F8 10 / C5 F8 11) and NO vzeroupper!
    let c24_avx = sym_bytes(&out, b"copy_24_avx2");
    assert_eq!(count_3(c24_avx, [0xc5, 0xf8, 0x10]), 2, "{c24_avx:02x?}");
    assert_eq!(count_3(c24_avx, [0xc5, 0xf8, 0x11]), 2, "{c24_avx:02x?}");
    assert_eq!(count_3(c24_avx, vzeroupper), 0, "{c24_avx:02x?}");

    // 32B AVX2 copy: 1x 32B VEX.256 `vmovups %ymm` load (C5 FC 10) + 1x store (C5 FC 11) + vzeroupper!
    let c32_avx = sym_bytes(&out, b"copy_32_avx2");
    assert_eq!(count_3(c32_avx, [0xc5, 0xfc, 0x10]), 1, "{c32_avx:02x?}");
    assert_eq!(count_3(c32_avx, [0xc5, 0xfc, 0x11]), 1, "{c32_avx:02x?}");
    assert_eq!(count_3(c32_avx, vzeroupper), 1, "{c32_avx:02x?}");

    // 53B AVX2 copy: 2 overlapping 32B VEX.256 `vmovups %ymm` moves at 0 and 21 (53 - 32) + vzeroupper!
    let c53_avx = sym_bytes(&out, b"copy_53_avx2");
    assert_eq!(count_3(c53_avx, [0xc5, 0xfc, 0x10]), 2, "{c53_avx:02x?}");
    assert_eq!(count_3(c53_avx, [0xc5, 0xfc, 0x11]), 2, "{c53_avx:02x?}");
    assert_eq!(count_3(c53_avx, vzeroupper), 1, "{c53_avx:02x?}");

    // 41B AVX2 copy: 1x 32B VEX.256 move at 0 + 1x overlapping 16B VEX.128 move at 25 (41 - 16) + vzeroupper!
    let c41_avx = sym_bytes(&out, b"copy_41_avx2");
    assert_eq!(count_3(c41_avx, [0xc5, 0xfc, 0x10]), 1, "{c41_avx:02x?}");
    assert_eq!(count_3(c41_avx, [0xc5, 0xfc, 0x11]), 1, "{c41_avx:02x?}");
    assert_eq!(count_3(c41_avx, [0xc5, 0xf8, 0x10]), 1, "{c41_avx:02x?}");
    assert_eq!(count_3(c41_avx, [0xc5, 0xf8, 0x11]), 1, "{c41_avx:02x?}");
    assert_eq!(count_3(c41_avx, vzeroupper), 1, "{c41_avx:02x?}");

    // 64B AVX2 zero: `vxorps` + 2x 32B VEX.256 `vmovups %ymm` stores + vzeroupper!
    let z64_avx = sym_bytes(&out, b"zero_64_avx2");
    assert_eq!(count_3(z64_avx, [0xc5, 0xfc, 0x11]), 2, "{z64_avx:02x?}");
    assert_eq!(count_3(z64_avx, vzeroupper), 1, "{z64_avx:02x?}");

    // Four merged 8B zero stores -> ZeroBytes(32) after finish_frame -> 1x 32B YMM store + vzeroupper!
    let zm32_avx = sym_bytes(&out, b"merged_zero_32_avx2");
    assert_eq!(count_3(zm32_avx, [0xc5, 0xfc, 0x11]), 1, "{zm32_avx:02x?}");
    assert_eq!(count_3(zm32_avx, vzeroupper), 1, "{zm32_avx:02x?}");
}

#[test]
fn avx2_copy_loop_uses_ymm_steps_and_overlapping_tails_preserve_every_byte() {
    // 1. Verify 496B AVX2 copy_loop uses 2x 32B YMM moves per 64B loop step
    // plus 1x 32B YMM + 1x 16B XMM in the 48B tail and emits vzeroupper.
    let loop_src = r#"
function @copy_496_avx2(%dst : ptr, %src : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 496x8 %src, %dst
    return void
}
"#;
    let out = compile_lowir_o3(loop_src, false);
    let c496 = sym_bytes(&out, b"copy_496_avx2");
    let count_3 = |code: &[u8], pat: [u8; 3]| code.windows(3).filter(|w| *w == pat).count();
    assert_eq!(count_3(c496, [0xc5, 0xfc, 0x10]), 3, "{c496:02x?}");
    assert_eq!(count_3(c496, [0xc5, 0xfc, 0x11]), 3, "{c496:02x?}");
    assert_eq!(count_3(c496, [0xc5, 0xf8, 0x10]), 1, "{c496:02x?}");
    assert_eq!(count_3(c496, [0xc5, 0xf8, 0x11]), 1, "{c496:02x?}");
    assert_eq!(count_3(c496, [0xc5, 0xf8, 0x77]), 1, "{c496:02x?}");

    // 2. Decode and simulate every load/store emitted for direct overlapping-tail
    // copies and zero-fills across all sub-width and multi-vector tail sizes.
    let sizes = [
        3usize, 5, 6, 7, 9, 11, 13, 15, 17, 19, 23, 25, 29, 31, 33, 37, 41, 47, 48, 49, 53, 63, 65,
        95,
    ];
    let mut ir = String::new();
    for &n in &sizes {
        for (tag, attr) in [("sse", "no_inline=yes"), ("avx", "avx2=yes, no_inline=yes")] {
            ir.push_str(&format!(
                "function @cp_{tag}_{n}(%d : ptr, %s : ptr) -> void [{attr}] {{\n  block ^e:\n    copyobj {n}x1 %s, %d\n    return void\n}}\n"
            ));
            ir.push_str(&format!(
                "function @zr_{tag}_{n}(%d : ptr) -> void [{attr}] {{\n  block ^e:\n    zeroinit {n}x1 %d\n    return void\n}}\n"
            ));
        }
    }
    let obj = compile_lowir_o3(&ir, false);
    for &n in &sizes {
        for tag in ["sse", "avx"] {
            let cp = sym_bytes(&obj, format!("cp_{tag}_{n}").as_bytes());
            simulate_copy_code(cp, n);
            let zr = sym_bytes(&obj, format!("zr_{tag}_{n}").as_bytes());
            simulate_zero_code(zr, n);
        }
    }
}

/// Decodes the straight-line x86-64 load/store instructions emitted for
/// `copyobj Nx1 %rsi, %rdi` (`rdi` = dst, `rsi` = src) and verifies exact
/// byte-for-byte copying with guard bytes on both distinct and self-aliased buffers.
fn simulate_copy_code(full_code: &[u8], n: usize) {
    const GUARD: usize = 64;
    let mut src = [0u8; 640];
    for (i, b) in src.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(11);
    }
    let mut dst = [0xa5u8; 640];
    let mut self_buf = src;
    let mut reg_distinct = [0u8; 64];
    let mut reg_self = [0u8; 64];

    let mut code = full_code;
    while !code.is_empty() {
        if code.starts_with(&[0xc5, 0xf8, 0x77]) {
            code = &code[3..];
            continue;
        }
        if code[0] == 0xc3 {
            code = &code[1..];
            break;
        }
        let (kind, width, disp, used) = decode_mem_step(code);
        assert!(
            disp >= 0 && (disp as usize) + width <= n,
            "OOB copy step disp={disp} w={width} n={n}"
        );
        let off = GUARD + disp as usize;
        match kind {
            StepKind::Load => {
                reg_distinct[..width].copy_from_slice(&src[off..off + width]);
                reg_self[..width].copy_from_slice(&self_buf[off..off + width]);
            }
            StepKind::StoreReg => {
                dst[off..off + width].copy_from_slice(&reg_distinct[..width]);
                self_buf[off..off + width].copy_from_slice(&reg_self[..width]);
            }
            StepKind::ZeroReg | StepKind::StoreZeroImm => {
                panic!("unexpected zero op in copy_bytes n={n}")
            }
        }
        code = &code[used..];
    }
    assert!(code.is_empty(), "trailing bytes after ret: {code:02x?}");
    assert!(dst[..GUARD].iter().all(|&b| b == 0xa5), "underflow n={n}");
    assert!(
        dst[GUARD + n..].iter().all(|&b| b == 0xa5),
        "overflow n={n}"
    );
    assert_eq!(
        &dst[GUARD..GUARD + n],
        &src[GUARD..GUARD + n],
        "copy mismatch n={n}"
    );
    assert_eq!(self_buf, src, "self-aliased copy mismatch n={n}");
}

fn simulate_zero_code(full_code: &[u8], n: usize) {
    const GUARD: usize = 64;
    let mut dst = [0xa5u8; 640];
    let mut vec_zeroed = false;

    let mut code = full_code;
    while !code.is_empty() {
        if code.starts_with(&[0xc5, 0xf8, 0x77]) {
            code = &code[3..];
            continue;
        }
        if code[0] == 0xc3 {
            code = &code[1..];
            break;
        }
        let (kind, width, disp, used) = decode_mem_step(code);
        match kind {
            StepKind::ZeroReg => vec_zeroed = true,
            StepKind::StoreReg => {
                assert!(vec_zeroed, "vector store before zeroing register n={n}");
                assert!(
                    disp >= 0 && (disp as usize) + width <= n,
                    "OOB zero store disp={disp} w={width} n={n}"
                );
                let off = GUARD + disp as usize;
                dst[off..off + width].fill(0);
            }
            StepKind::StoreZeroImm => {
                assert!(
                    disp >= 0 && (disp as usize) + width <= n,
                    "OOB imm zero disp={disp} w={width} n={n}"
                );
                let off = GUARD + disp as usize;
                dst[off..off + width].fill(0);
            }
            StepKind::Load => panic!("unexpected load in zero_bytes n={n}"),
        }
        code = &code[used..];
    }
    assert!(code.is_empty(), "trailing bytes after ret: {code:02x?}");
    assert!(dst[..GUARD].iter().all(|&b| b == 0xa5), "underflow n={n}");
    assert!(
        dst[GUARD + n..].iter().all(|&b| b == 0xa5),
        "overflow n={n}"
    );
    assert!(
        dst[GUARD..GUARD + n].iter().all(|&b| b == 0),
        "unzeroed byte n={n}"
    );
}

enum StepKind {
    Load,
    StoreReg,
    ZeroReg,
    StoreZeroImm,
}

fn decode_disp_scaled(code: &[u8], modrm_at: usize, disp8_scale: i32) -> (i32, usize) {
    let modrm = code[modrm_at];
    let mode = modrm >> 6;
    let rm = modrm & 7;
    let sib = usize::from(mode != 3 && rm == 4);
    let at = modrm_at + 1 + sib;
    match mode {
        0 | 3 => (0, at),
        1 => (i32::from(code[at] as i8) * disp8_scale, at + 1),
        2 => (
            i32::from_le_bytes([code[at], code[at + 1], code[at + 2], code[at + 3]]),
            at + 4,
        ),
        _ => unreachable!(),
    }
}

fn decode_disp(code: &[u8], modrm_at: usize) -> (i32, usize) {
    decode_disp_scaled(code, modrm_at, 1)
}

fn decode_mem_step(code: &[u8]) -> (StepKind, usize, i32, usize) {
    if code[0] == 0x62 {
        assert_eq!(code[1] & 7, 1, "expected EVEX 0F map in {code:02x?}");
        let ll = (code[3] >> 5) & 3;
        let width = match ll {
            2 => 64,
            1 => 32,
            0 => 16,
            _ => panic!("invalid EVEX L'L in {code:02x?}"),
        };
        let op = code[4];
        let (disp, end) = decode_disp_scaled(code, 5, width as i32);
        let kind = match op {
            0x6f => {
                assert_eq!(code[2] & 0x83, 0x82, "expected F3.W1 on vmovdqu64 load");
                StepKind::Load
            }
            0x7f => {
                assert_eq!(code[2] & 0x83, 0x82, "expected F3.W1 on vmovdqu64 store");
                StepKind::StoreReg
            }
            0xef => {
                assert_eq!(code[2] & 0x83, 0x01, "expected 66.W0 on vpxord");
                StepKind::ZeroReg
            }
            other => panic!("unexpected EVEX op {other:#x} in {code:02x?}"),
        };
        return (kind, width, disp, end);
    }
    if code[0] == 0xc5 {
        let wide = (code[1] & 4) != 0;
        let width = if wide { 32 } else { 16 };
        let op = code[2];
        let (disp, end) = decode_disp(code, 3);
        let kind = match op {
            0x10 => StepKind::Load,
            0x11 => StepKind::StoreReg,
            0x57 => StepKind::ZeroReg,
            other => panic!("unexpected VEX op {other:#x} in {code:02x?}"),
        };
        return (kind, width, disp, end);
    }
    let mut i = 0;
    let mut p66 = false;
    if code[i] == 0x66 {
        p66 = true;
        i += 1;
    }
    let mut rex_w = false;
    if (0x40..=0x4f).contains(&code[i]) {
        rex_w = (code[i] & 8) != 0;
        i += 1;
    }
    if code[i] == 0x0f {
        let op = code[i + 1];
        let (disp, end) = decode_disp(code, i + 2);
        return match op {
            0x10 => (StepKind::Load, 16, disp, end),
            0x11 => (StepKind::StoreReg, 16, disp, end),
            0x57 => (StepKind::ZeroReg, 16, disp, end),
            0xb6 => (StepKind::Load, 1, disp, end),
            0xb7 => (StepKind::Load, 2, disp, end),
            other => panic!("unexpected 0F {other:#x} in {code:02x?}"),
        };
    }
    let op = code[i];
    let (disp, end) = decode_disp(code, i + 1);
    let gpr_w = if rex_w {
        8
    } else if p66 {
        2
    } else {
        4
    };
    match op {
        0x8a => (StepKind::Load, 1, disp, end),
        0x8b => (StepKind::Load, gpr_w, disp, end),
        0x88 => (StepKind::StoreReg, 1, disp, end),
        0x89 => (StepKind::StoreReg, gpr_w, disp, end),
        0xc6 => {
            assert_eq!(code[end], 0);
            (StepKind::StoreZeroImm, 1, disp, end + 1)
        }
        0xc7 => {
            let imm_len = if p66 && !rex_w { 2 } else { 4 };
            assert!(code[end..end + imm_len].iter().all(|&b| b == 0));
            (StepKind::StoreZeroImm, gpr_w, disp, end + imm_len)
        }
        other => panic!("unexpected x86 opcode {other:#x} in {code:02x?}"),
    }
}

#[test]
fn bmi1_selects_blsr_blsi_and_andn_only_when_enabled() {
    let source = r#"
function @blsr32(%x : u32) -> u32 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %m = binary sub u32 %x, 1
    %r = binary and u32 %x, %m
    return u32 %r
}
function @blsr64(%x : i64) -> i64 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %m = binary sub i64 %x, 1
    %r = binary and i64 %m, %x
    return i64 %r
}
function @blsr64_no_bmi(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %m = binary sub i64 %x, 1
    %r = binary and i64 %x, %m
    return i64 %r
}
function @blsi32(%x : u32) -> u32 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %m = unary neg u32 %x
    %r = binary and u32 %x, %m
    return u32 %r
}
function @blsi64(%x : i64) -> i64 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %m = binary sub i64 0, %x
    %r = binary and i64 %x, %m
    return i64 %r
}
function @andn32(%x : u32, %y : u32) -> u32 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %nx = unary bitnot u32 %x
    %r = binary and u32 %nx, %y
    return u32 %r
}
function @andn64_comm(%x : i64, %y : i64) -> i64 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %ny = unary bitnot i64 %y
    %r = binary and i64 %x, %ny
    return i64 %r
}
function @andn64_mem(%x : i64, %p : ptr) -> i64 [bmi1=yes, no_inline=yes] {
  block ^entry:
    %y = load i64 %p
    %nx = unary bitnot i64 %x
    %r = binary and i64 %nx, %y
    return i64 %r
}
function @andn64_no_bmi(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %nx = unary bitnot i64 %x
    %r = binary and i64 %nx, %y
    return i64 %r
}
"#;
    for run_opt in [false, true] {
        let out = compile_lowir_o3(source, run_opt);

        // `blsrl %edi, %eax; ret` -> C4 E2 78 F3 CF C3
        assert_eq!(
            sym_bytes(&out, b"blsr32"),
            &[0xc4, 0xe2, 0x78, 0xf3, 0xcf, 0xc3],
            "opt={run_opt}"
        );
        // `blsrq %rdi, %rax; ret` -> C4 E2 F8 F3 CF C3
        assert_eq!(
            sym_bytes(&out, b"blsr64"),
            &[0xc4, 0xe2, 0xf8, 0xf3, 0xcf, 0xc3],
            "opt={run_opt}"
        );
        assert!(!has_subslice(
            sym_bytes(&out, b"blsr64_no_bmi"),
            &[0xc4, 0xe2]
        ));

        // `blsil %edi, %eax; ret` -> C4 E2 78 F3 DF C3
        assert_eq!(
            sym_bytes(&out, b"blsi32"),
            &[0xc4, 0xe2, 0x78, 0xf3, 0xdf, 0xc3],
            "opt={run_opt}"
        );
        // `blsiq %rdi, %rax; ret` -> C4 E2 F8 F3 DF C3
        assert_eq!(
            sym_bytes(&out, b"blsi64"),
            &[0xc4, 0xe2, 0xf8, 0xf3, 0xdf, 0xc3],
            "opt={run_opt}"
        );

        // `andnl %esi, %edi, %eax; ret` -> C4 E2 40 F2 C6 C3 (`!%edi & %esi`)
        assert_eq!(
            sym_bytes(&out, b"andn32"),
            &[0xc4, 0xe2, 0x40, 0xf2, 0xc6, 0xc3],
            "opt={run_opt}"
        );
        // `andnq %rdi, %rsi, %rax; ret` -> C4 E2 C8 F2 C7 C3 (`%rdi & !%rsi`)
        assert_eq!(
            sym_bytes(&out, b"andn64_comm"),
            &[0xc4, 0xe2, 0xc8, 0xf2, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `andnq (%rsi), %rdi, %rax; ret` -> C4 E2 C0 F2 06 C3
        assert_eq!(
            sym_bytes(&out, b"andn64_mem"),
            &[0xc4, 0xe2, 0xc0, 0xf2, 0x06, 0xc3],
            "opt={run_opt}"
        );
        assert!(!has_subslice(
            sym_bytes(&out, b"andn64_no_bmi"),
            &[0xc4, 0xe2]
        ));
    }
}

#[test]
fn bmi2_selects_copy_free_shlx_shrx_sarx_without_rcx_clobber() {
    let source = r#"
function @shlx64(%x : i64, %s : i64) -> i64 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %m = binary and i64 %s, 63
    %r = binary shl i64 %x, %m
    return i64 %r
}
function @shrx64(%x : i64, %s : i64) -> i64 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %m = binary and i64 %s, 63
    %r = binary ushr i64 %x, %m
    return i64 %r
}
function @sarx64(%x : i64, %s : i64) -> i64 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %m = binary and i64 %s, 63
    %r = binary shr i64 %x, %m
    return i64 %r
}
function @shlx32(%x : u32, %s : u32) -> u32 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %m = binary and u32 %s, 31
    %r = binary shl u32 %x, %m
    return u32 %r
}
function @shrx32(%x : u32, %s : u32) -> u32 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %m = binary and u32 %s, 31
    %r = binary ushr u32 %x, %m
    return u32 %r
}
function @sarx64_mem(%p : ptr, %s : i64) -> i64 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %r = binary shr i64 %x, %s
    return i64 %r
}
function @keeps_rcx(%x : i64, %s1 : i64, %s2 : i64, %in_rcx : i64) -> i64 [bmi2=yes, no_inline=yes] {
  block ^entry:
    %a = binary shl i64 %x, %s1
    %b = binary ushr i64 %x, %s2
    %s = binary add i64 %a, %b
    %t = binary add i64 %s, %in_rcx
    return i64 %t
}
function @shl64_no_bmi2(%x : i64, %s : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = binary shl i64 %x, %s
    return i64 %r
}
"#;
    for run_opt in [false, true] {
        let out = compile_lowir_o3(source, run_opt);

        // `shlxq %rsi, %rdi, %rax; ret` -> C4 E2 C9 F7 C7 C3
        assert_eq!(
            sym_bytes(&out, b"shlx64"),
            &[0xc4, 0xe2, 0xc9, 0xf7, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `shrxq %rsi, %rdi, %rax; ret` -> C4 E2 CB F7 C7 C3
        assert_eq!(
            sym_bytes(&out, b"shrx64"),
            &[0xc4, 0xe2, 0xcb, 0xf7, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `sarxq %rsi, %rdi, %rax; ret` -> C4 E2 CA F7 C7 C3
        assert_eq!(
            sym_bytes(&out, b"sarx64"),
            &[0xc4, 0xe2, 0xca, 0xf7, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `shlxl %esi, %edi, %eax; ret` -> C4 E2 49 F7 C7 C3
        assert_eq!(
            sym_bytes(&out, b"shlx32"),
            &[0xc4, 0xe2, 0x49, 0xf7, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `shrxl %esi, %edi, %eax; ret` -> C4 E2 4B F7 C7 C3
        assert_eq!(
            sym_bytes(&out, b"shrx32"),
            &[0xc4, 0xe2, 0x4b, 0xf7, 0xc7, 0xc3],
            "opt={run_opt}"
        );
        // `sarxq %rsi, (%rdi), %rax; ret` -> C4 E2 CA F7 07 C3
        assert_eq!(
            sym_bytes(&out, b"sarx64_mem"),
            &[0xc4, 0xe2, 0xca, 0xf7, 0x07, 0xc3],
            "opt={run_opt}"
        );

        // `keeps_rcx` keeps 4th arg `%rcx` live across two variable shifts with
        // zero `mov`s: 2x 5-byte VEX shifts + 2x 3-byte `add`/`lea` + `ret` (<= 18B).
        let rcx_fn = sym_bytes(&out, b"keeps_rcx");
        assert!(
            rcx_fn.len() <= 18,
            "opt={run_opt} len={}: {rcx_fn:02x?}",
            rcx_fn.len()
        );
        assert!(!has_subslice(rcx_fn, &[0x48, 0xd3]), "{rcx_fn:02x?}");

        // Baseline without bmi2 emits legacy `%cl` shift (`48 D3 E0`).
        let base_shl = sym_bytes(&out, b"shl64_no_bmi2");
        assert!(has_subslice(base_shl, &[0x48, 0xd3]), "{base_shl:02x?}");
        assert!(!has_subslice(base_shl, &[0xc4, 0xe2]), "{base_shl:02x?}");
    }
}

#[test]
fn avx512f_zmm_bulk_copies_and_zeroes_verify_evex_bytes_and_execution() {
    let sizes = [24usize, 32, 53, 64, 65, 80, 95, 96, 113, 128, 255, 256, 512];
    let mut ir = String::from(
        r#"
function @copy_624_avx512(%dst : ptr, %src : ptr) -> void [avx512f=yes, no_inline=yes] {
  block ^entry:
    copyobj 624x8 %src, %dst
    return void
}
"#,
    );
    for &n in &sizes {
        ir.push_str(&format!(
            "function @cp512_{n}(%d : ptr, %s : ptr) -> void [avx512f=yes, no_inline=yes] {{\n  block ^e:\n    copyobj {n}x8 %s, %d\n    return void\n}}\n"
        ));
        ir.push_str(&format!(
            "function @zr512_{n}(%d : ptr) -> void [avx512f=yes, no_inline=yes] {{\n  block ^e:\n    zeroinit {n}x8 %d\n    return void\n}}\n"
        ));
    }
    let obj = compile_lowir_o3(&ir, false);
    let vzeroupper = [0xc5, 0xf8, 0x77];
    let count_3 = |code: &[u8], pat: [u8; 3]| code.windows(3).filter(|w| *w == pat).count();
    let count_evex_op = |code: &[u8], op: u8| {
        code.windows(5)
            .filter(|w| w[0] == 0x62 && (w[1] & 7) == 1 && ((w[3] >> 5) & 3) == 2 && w[4] == op)
            .count()
    };

    // Byte-for-byte execution simulation across every requested size (including
    // 64B, 96B, 128B, 255B, 256B, 512B) for both distinct and self-aliased buffers.
    for &n in &sizes {
        let cp = sym_bytes(&obj, format!("cp512_{n}").as_bytes());
        simulate_copy_code(cp, n);
        let zr = sym_bytes(&obj, format!("zr512_{n}").as_bytes());
        simulate_zero_code(zr, n);
    }

    // < 32B (24B): VEX.128 XMM only, NO EVEX, NO vzeroupper.
    let c24 = sym_bytes(&obj, b"cp512_24");
    assert_eq!(count_evex_op(c24, 0x6f), 0, "{c24:02x?}");
    assert_eq!(count_3(c24, vzeroupper), 0, "{c24:02x?}");

    // 32B (< 64B): 1x 32B VEX.256 YMM move + vzeroupper, NO 64B EVEX.
    let c32 = sym_bytes(&obj, b"cp512_32");
    assert_eq!(count_evex_op(c32, 0x6f), 0, "{c32:02x?}");
    assert_eq!(count_3(c32, [0xc5, 0xfc, 0x10]), 1, "{c32:02x?}");
    assert_eq!(count_3(c32, vzeroupper), 1, "{c32:02x?}");

    // 64B, 128B, 255B, 256B, 512B: exact 64B EVEX `vmovdqu64` load/store & `vpxord` counts + vzeroupper.
    for (n, want_zmm) in [(64, 1), (128, 2), (255, 4), (256, 4), (512, 8)] {
        let cp = sym_bytes(&obj, format!("cp512_{n}").as_bytes());
        assert_eq!(count_evex_op(cp, 0x6f), want_zmm, "cp {n}: {cp:02x?}");
        assert_eq!(count_evex_op(cp, 0x7f), want_zmm, "cp {n}: {cp:02x?}");
        assert_eq!(count_3(cp, vzeroupper), 1, "cp {n}: {cp:02x?}");

        let zr = sym_bytes(&obj, format!("zr512_{n}").as_bytes());
        assert_eq!(count_evex_op(zr, 0xef), 1, "zr {n}: {zr:02x?}");
        assert_eq!(count_evex_op(zr, 0x7f), want_zmm, "zr {n}: {zr:02x?}");
        assert_eq!(count_3(zr, vzeroupper), 1, "zr {n}: {zr:02x?}");
    }

    // 96B (64 + 32): 1x 64B EVEX ZMM move + 1x 32B VEX.256 YMM tail + vzeroupper.
    let c96 = sym_bytes(&obj, b"cp512_96");
    assert_eq!(count_evex_op(c96, 0x6f), 1, "{c96:02x?}");
    assert_eq!(count_evex_op(c96, 0x7f), 1, "{c96:02x?}");
    assert_eq!(count_3(c96, [0xc5, 0xfc, 0x10]), 1, "{c96:02x?}");
    assert_eq!(count_3(c96, [0xc5, 0xfc, 0x11]), 1, "{c96:02x?}");
    assert_eq!(count_3(c96, vzeroupper), 1, "{c96:02x?}");
    let z96 = sym_bytes(&obj, b"zr512_96");
    assert_eq!(count_evex_op(z96, 0xef), 1, "{z96:02x?}");
    assert_eq!(count_evex_op(z96, 0x7f), 1, "{z96:02x?}");
    assert_eq!(count_3(z96, [0xc5, 0xfc, 0x11]), 1, "{z96:02x?}");
    assert_eq!(count_3(z96, vzeroupper), 1, "{z96:02x?}");

    // 624B (9 * 64 + 48) copy_loop: 1x 64B EVEX ZMM load/store inside the loop,
    // plus 1x 32B YMM + 1x 16B XMM in the 48B tail, plus vzeroupper.
    let c624 = sym_bytes(&obj, b"copy_624_avx512");
    assert_eq!(count_evex_op(c624, 0x6f), 1, "{c624:02x?}");
    assert_eq!(count_evex_op(c624, 0x7f), 1, "{c624:02x?}");
    assert_eq!(count_3(c624, [0xc5, 0xfc, 0x10]), 1, "{c624:02x?}");
    assert_eq!(count_3(c624, [0xc5, 0xfc, 0x11]), 1, "{c624:02x?}");
    assert_eq!(count_3(c624, [0xc5, 0xf8, 0x10]), 1, "{c624:02x?}");
    assert_eq!(count_3(c624, [0xc5, 0xf8, 0x11]), 1, "{c624:02x?}");
    assert_eq!(count_3(c624, vzeroupper), 1, "{c624:02x?}");
}
