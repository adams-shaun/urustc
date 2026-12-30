//! The C library's functions of `long double`, called by the SysV convention:
//! an argument is on the stack in sixteen bytes, and a result is in st(0).
use super::{ExtendedFormat, LongDouble};
use std::ffi::{CStr, c_char, c_int};

// SAFETY: Exact host libc ABIs. strtold is symbol-only because Rust cannot
// express the x87 return type. snprintf's variadic arguments are supplied below.
unsafe extern "C" {
    #[link_name = "strtold"]
    fn strtold_symbol();
    fn snprintf(out: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
}

pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    let mut end = std::ptr::null_mut::<c_char>();
    let mut out = LongDouble([0; 10]);
    // SAFETY: SysV text/end arguments are in rdi/rsi. libc preserves r12
    // addressing ten output bytes; fstp stores/pops its x87 return. Both output
    // slots and the input are disjoint/live. clobber_abi accounts for the call;
    // stack/red-zone effects are declared by omitting nostack. No pointer escapes.
    unsafe {
        std::arch::asm!("call {scanner}", "fstp tbyte ptr [r12]", scanner = sym strtold_symbol,
        in("rdi") text.as_ptr(), in("rsi") &mut end, in("r12") out.0.as_mut_ptr(), clobber_abi("C"));
    }
    (out, end.addr() - text.as_ptr().addr())
}

pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, format: ExtendedFormat) -> usize {
    let format = match format {
        ExtendedFormat::Hex => c"%La",
        ExtendedFormat::Decimal20 => c"%.20Lg",
        ExtendedFormat::Decimal21 => c"%.21Lg",
    };
    let length: c_int;
    // SAFETY: SysV variadic long double is a 16-byte aligned stack argument.
    // Reserve 16 bytes on the already call-aligned stack, copy the initialized
    // ten value bytes and zero padding, then restore rsp exactly. r12 addresses
    // live input across preparation; output is a separate 64-byte array. al=0
    // declares no SSE varargs. snprintf is bounded and retains no pointer;
    // clobber_abi covers caller-saved registers and x87; stack use is declared.
    unsafe {
        std::arch::asm!(
        "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
        "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "xor eax, eax",
        "call {formatter}", "add rsp, 16", formatter = sym snprintf,
        in("rdi") buffer.as_mut_ptr(), in("rsi") buffer.len(), in("rdx") format.as_ptr(),
        in("r12") value.0.as_ptr(), lateout("eax") length, clobber_abi("C"));
    }
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

/// Host snprintf("%.*Lg", digits, value), needed by MIR's precision loop.
pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    let length: c_int;
    // SAFETY: SysV long double is a sixteen-byte stack vararg. The initialized
    // ten-byte input is copied with zero padding into that distinct aligned
    // slot; rsp is restored after the call. rcx supplies the promoted int
    // precision, al=0 declares no SSE varargs. snprintf bounds output to the
    // live 64-byte array and retains no pointer. clobber_abi covers the call;
    // stack/red-zone use is declared by omitting nostack. x87 stays balanced.
    unsafe {
        std::arch::asm!(
            "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
            "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "xor eax, eax",
            "call {formatter}", "add rsp, 16", formatter = sym snprintf,
            in("rdi") buffer.as_mut_ptr(), in("rsi") buffer.len(), in("rdx") c"%.*Lg".as_ptr(),
            in("ecx") digits, in("r12") value.0.as_ptr(), lateout("eax") length, clobber_abi("C"));
    }
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

// SAFETY: Symbol identities only. The exact SysV long-double calling convention
// is supplied below; these are host libm/libgcc operations, not compiler code.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "truncl"]
    fn truncl_symbol();
    #[link_name = "ldexpl"]
    fn ldexpl_symbol();
    #[link_name = "floorl"]
    fn floorl_symbol();
    #[link_name = "frexpl"]
    fn frexpl_symbol();
    #[link_name = "sinl"]
    fn sinl_symbol();
}
// SAFETY: Symbol-only host arithmetic runtime declaration; called with its
// long-double stack argument and u64 register result below.
#[cfg_attr(target_os = "linux", link(name = "gcc_s"))]
unsafe extern "C" {
    #[link_name = "__fixunsxfdi"]
    fn fixunsxfdi_symbol();
}

impl LongDouble {
    pub fn sin(self) -> Self {
        let mut out = Self::ZERO;
        // SAFETY: SysV sinl takes a 16-byte aligned stack argument. Copy the
        // initialized ten bytes and zero the padding. r12/r13 survive the
        // call. Store and pop st(0) into the disjoint output and restore rsp.
        unsafe {
            std::arch::asm!(
                "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
                "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax",
                "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16",
                func = sym sinl_symbol, in("r12") self.0.as_ptr(),
                in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn floor(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV floorl takes one padded, aligned long-double stack
        // argument and returns in st(0). The input and output are disjoint
        // initialized ten-byte records; pop the result and restore rsp.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym floorl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn frexp(self, exponent: &mut i32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV frexpl takes the padded long double on the aligned
        // stack and a disjoint live writable int pointer in rdi, retaining
        // neither. Store/pop the x87 result and restore rsp exactly.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym frexpl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), in("rdi") exponent, clobber_abi("C"));
        }
        out
    }

    pub fn trunc(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV long double occupies a 16-byte aligned stack slot. Copy
        // ten initialized bytes and zero padding, call host truncl, pop its x87
        // return into a separate live ten-byte output, restore rsp exactly.
        // r12/r13 survive the call; clobber_abi covers caller-saved registers.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym truncl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn ldexp(self, exponent: i32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact SysV ldexpl ABI: initialized padded long double on the
        // aligned stack, int in edi, x87 return stored/popped to disjoint output.
        // Restore rsp; callee preserves r12/r13 and retains no pointers.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym ldexpl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), in("edi") exponent, clobber_abi("C"));
        }
        out
    }

    /// C++ cast on values already checked to be in uint64's representable range.
    pub fn to_unsigned(self) -> u64 {
        let out: u64;
        // SAFETY: Initialized padded SysV stack argument to the host conversion
        // runtime; result is u64 in rax. Restore rsp, declare all call clobbers,
        // retain no pointer. Callers check finite uint64 range before conversion.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "add rsp, 16", func=sym fixunsxfdi_symbol, in("r12") self.0.as_ptr(), lateout("rax") out, clobber_abi("C"));
        }
        out
    }
}

// SAFETY: Symbol identity only; the SysV x87 ABI is supplied by nearby_int.
// This is the host libm operation used by the frozen constant interpreter.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "nearbyintl"]
    fn nearbyintl_symbol();
}
impl LongDouble {
    pub fn nearby_int(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Copy the initialized ten-byte argument to a padded aligned
        // SysV stack slot, call host nearbyintl, pop its x87 result into the
        // disjoint output, and restore rsp; r12/r13 survive and C clobbers are
        // declared. No pointer escapes or aliased reference is retained.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym nearbyintl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }
}

// SAFETY: Symbol-only host libm entry points. The two padded x87 arguments and
// returned st(0) value use the SysV ABI supplied by the wrappers below.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "copysignl"]
    fn copysignl_symbol();
    #[link_name = "fmaxl"]
    fn fmaxl_symbol();
    #[link_name = "fminl"]
    fn fminl_symbol();
}
impl LongDouble {
    pub fn copy_sign(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Copy two disjoint initialized ten-byte arguments into padded
        // aligned stack slots, call the host ABI, pop st(0) into separate output
        // and restore rsp. Callee preserves r12-r14; all C clobbers are declared.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym copysignl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
    pub fn maximum(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: The two padded SysV stack arguments copy initialized disjoint
        // inputs; output is separate. Pop the host x87 result and restore rsp,
        // retaining no pointer and declaring caller-saved register clobbers.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym fmaxl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
    pub fn minimum(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact two-long-double SysV argument layout, separate bounded
        // output, balanced x87 stack and restored rsp. Callee preserves r12-r14
        // and no argument pointer survives this synchronous host call.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym fminl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
}

// SAFETY: only a symbol identity is used by the ABI-explicit assembly below.
// This host arithmetic runtime is not compiler implementation code.
#[cfg_attr(target_os = "linux", link(name = "gcc_s"))]
unsafe extern "C" {
    #[link_name = "__floattixf"]
    fn floattixf_symbol();
}
impl LongDouble {
    pub fn from_signed128(value: i128) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV passes the low/high halves of __int128 in rdi/rsi and
        // returns long double in st(0). clobber_abi covers the host call. r12
        // preserves the live, separate ten-byte destination across that call;
        // fstp writes exactly ten bytes and balances x87. No pointer is retained.
        unsafe {
            std::arch::asm!("call {convert}","fstp tbyte ptr [r12]",convert=sym floattixf_symbol,
            in("rdi") value as u64,in("rsi") (value>>64) as i64,in("r12") out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
}
