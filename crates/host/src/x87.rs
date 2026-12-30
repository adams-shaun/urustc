//! Frozen x86-64 long double representation and host-library operations.
//! Rust has no x87 scalar/ABI. Ten initialized bytes hold the value; padding is
//! never observed. Every assembly operation balances its x87 stack. No compiler
//! implementation is linked; only the original libc scanners/formatter are used.
use std::ffi::CStr;

#[cfg_attr(windows, path = "x87/windows.rs")]
#[cfg_attr(not(windows), path = "x87/sysv.rs")]
mod library;
pub use library::*;

/// Instructions whose result is rounded to the 64 bits of a `long double`,
/// then their operands. Unix starts every thread with that precision.
#[cfg(not(windows))]
macro_rules! extended {
    ($($line:literal),*; $($operand:tt)*) => {
        std::arch::asm!($($line,)* $($operand)*)
    };
}
/// The same on Windows, which starts a thread with a precision of 53 bits.
/// The control word is as it was after the last instruction.
#[cfg(windows)]
macro_rules! extended {
    ($($line:literal),*; $($operand:tt)*) => {
        std::arch::asm!(
            "fnstcw word ptr [{kept}]", "fldcw word ptr [{full}]", $($line,)*
            "fldcw word ptr [{kept}]", kept = in(reg) &mut 0u16, full = in(reg) &FULL,
            $($operand)*)
    };
}
/// The control word with 64 bits of precision, rounding to the nearest even
/// value and no exceptions.
#[cfg(windows)]
const FULL: u16 = 0x37f;

#[derive(Clone, Copy, Debug)]
pub struct LongDouble(pub [u8; 10]);

impl LongDouble {
    pub const PRECISION: u32 = 64;
    pub const ZERO: Self = Self([0; 10]);
    pub const MIN_POSITIVE: Self = Self([0, 0, 0, 0, 0, 0, 0, 128, 1, 0]);
    pub const TWO_TO_64: Self = Self([0, 0, 0, 0, 0, 0, 0, 128, 63, 64]);

    pub fn from_raw_words(low: u64, high: u64) -> Self {
        Self::from_words(low, high as u16)
    }

    pub fn raw_words(self) -> (u64, u64) {
        let (low, high) = self.words();
        (low, u64::from(high))
    }

    pub fn is_sign_negative(self) -> bool {
        self.words().1 >> 15 != 0
    }

    pub fn infinity(negative: bool) -> Self {
        Self::from_words(1 << 63, 0x7fff | (u16::from(negative) << 15))
    }

    pub fn from_words(low: u64, high: u16) -> Self {
        let mut bytes = [0; 10];
        bytes[..8].copy_from_slice(&low.to_le_bytes());
        bytes[8..].copy_from_slice(&high.to_le_bytes());
        Self(bytes)
    }

    pub fn words(self) -> (u64, u16) {
        (
            u64::from_le_bytes(self.0[..8].try_into().unwrap()),
            u16::from_le_bytes(self.0[8..].try_into().unwrap()),
        )
    }

    pub fn from_float(value: f32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Disjoint live scalar input and ten-byte output; fld/fstp
        // perform the source widening and balance st(0); no pointers escape.
        unsafe {
            std::arch::asm!("fld dword ptr [{input}]", "fstp tbyte ptr [{out}]", input = in(reg) &value, out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn from_double(value: f64) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Live eight-byte input and separate ten-byte output, exactly
        // bounded accesses, balanced x87 stack and no retained pointers.
        unsafe {
            std::arch::asm!("fld qword ptr [{input}]", "fstp tbyte ptr [{out}]", input = in(reg) &value, out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn to_float(self) -> f32 {
        let mut out = 0f32;
        // SAFETY: Live ten-byte input and separate four-byte output. x87
        // narrowing uses the current host rounding mode, as the source cast.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fstp dword ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn to_double(self) -> f64 {
        let mut out = 0f64;
        // SAFETY: Live ten-byte input and separate eight-byte output; balanced
        // x87 stack. The returned Rust scalar has the pinned IEEE representation.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fstp qword ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn from_unsigned(value: u64) -> Self {
        let signed = value as i64;
        let correction = Self::from_words(1 << 63, 16383 + 64); // 2^64
        let mut out = Self([0; 10]);
        // SAFETY: fild reads a live i64, conditionally adds exact 2^64 for the
        // unsigned conversion, and writes ten distinct output bytes. Both
        // branches leave x87 empty; labels are local and no pointer escapes.
        unsafe {
            extended!(
            "fild qword ptr [{input}]", "test {value}, {value}", "jns 2f",
            "fld tbyte ptr [{correction}]", "faddp st(1), st(0)", "2:",
            "fstp tbyte ptr [{out}]"; input = in(reg) &signed, value = in(reg) value,
            correction = in(reg) correction.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(),
            out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn mul_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Each input is ten initialized live bytes, output is disjoint;
        // two pushes and two pops implement one x87 multiply without contraction.
        unsafe {
            extended!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fmulp st(1), st(0)", "fstp tbyte ptr [{out}]"; left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn add_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Disjoint bounded input/output byte arrays; two x87 pushes
        // and pops implement the original addition at extended precision.
        unsafe {
            extended!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "faddp st(1), st(0)", "fstp tbyte ptr [{out}]"; left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn negated(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: fld/fchs/fstp balance st(0), operate on initialized bounded
        // arrays and retain no pointer. This is the source unary minus.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fchs", "fstp tbyte ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn abs(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact live ten-byte input/output and balanced x87 stack;
        // fabs preserves all source magnitude bits without a Rust float cast.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fabs", "fstp tbyte ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    /// None for unordered, otherwise the same x87 relation as C++ comparisons.
    pub fn compare(self, rhs: Self) -> Option<std::cmp::Ordering> {
        let (unordered, below, equal): (u8, u8, u8);
        // SAFETY: Both ten-byte inputs remain live. Compare left against right,
        // pop both registers, and capture flags before any flag-changing op.
        // Byte outputs cannot alias inputs until all reads finish (lateout).
        unsafe {
            std::arch::asm!(
            "fld tbyte ptr [{right}]", "fld tbyte ptr [{left}]", "fucomip st(0), st(1)", "fstp st(0)",
            "setp {unordered}", "setb {below}", "sete {equal}",
            left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(),
            unordered = lateout(reg_byte) unordered, below = lateout(reg_byte) below, equal = lateout(reg_byte) equal,
            out("st(0)") _, out("st(1)") _, options(nostack));
        }
        if unordered != 0 {
            None
        } else if equal != 0 {
            Some(std::cmp::Ordering::Equal)
        } else if below != 0 {
            Some(std::cmp::Ordering::Less)
        } else {
            Some(std::cmp::Ordering::Greater)
        }
    }

    pub fn is_infinite(self) -> bool {
        let (low, high) = self.words();
        high & 0x7fff == 0x7fff && low == 1 << 63
    }
}

pub fn scan_float(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_float_value(text);
    (LongDouble::from_float(value), end)
}

pub fn scan_float_value(text: &CStr) -> (f32, usize) {
    crate::host_float::scan_float_with_end(text)
}

pub fn scan_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_double_value(text);
    (LongDouble::from_double(value), end)
}

pub fn scan_double_value(text: &CStr) -> (f64, usize) {
    crate::host_float::scan_double_with_end(text)
}

#[derive(Clone, Copy)]
pub enum ExtendedFormat {
    Hex,
    Decimal20,
    Decimal21,
}

pub fn format_double_hex(buffer: &mut [u8; 64], value: f64) -> usize {
    crate::host_float::format_double(buffer, value, crate::host_float::DoubleFormat::Hex)
}

pub fn format_payload(buffer: &mut [u8; 24], value: u64) -> usize {
    crate::host_float::format_payload(buffer, value)
}

impl LongDouble {
    pub fn from_signed(value: i64) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: fild reads exactly one initialized live i64; fstp writes ten
        // disjoint local bytes and pops its result. The source int64 cast is
        // exact in x87 extended precision; no pointer or reference escapes.
        unsafe {
            std::arch::asm!("fild qword ptr [{input}]", "fstp tbyte ptr [{out}]", input=in(reg) &value, out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn sub_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Two initialized ten-byte inputs and disjoint ten-byte output;
        // two pushes/two pops balance x87. No reference or pointer escapes.
        unsafe {
            extended!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fsubp st(1), st(0)", "fstp tbyte ptr [{out}]"; left=in(reg) self.0.as_ptr(), right=in(reg) rhs.0.as_ptr(), out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn div_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Live bounded input/output byte arrays, no overlap or retained
        // pointers. The two loads and stores/pops leave the x87 stack balanced.
        unsafe {
            extended!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fdivp st(1), st(0)", "fstp tbyte ptr [{out}]"; left=in(reg) self.0.as_ptr(), right=in(reg) rhs.0.as_ptr(), out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    /// C++ cast on values already checked to be in int64's representable range.
    pub fn to_signed(self) -> i64 {
        let mut out = 0i64;
        // SAFETY: Bounded live ten-byte input and distinct eight-byte output;
        // fisttp truncates independently of rounding mode, balances x87. The
        // pinned host supports SSE3; callers check finite int64 range first.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fisttp qword ptr [{out}]", input=in(reg) self.0.as_ptr(), out=in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    fn number(text: &CStr) -> LongDouble {
        scan_long_double(text).0
    }

    fn same(found: LongDouble, low: u64, high: u16) {
        assert_eq!(found.words(), (low, high), "{low:#x} {high:#x}");
    }

    /// Results that need all 64 bits, and each function of the C library.
    fn arithmetic() {
        let (one, three) = (LongDouble::from_signed(1), LongDouble::from_signed(3));
        let third = one.div_extended(three);
        same(third, 0xaaaa_aaaa_aaaa_aaab, 0x3ffd);
        same(LongDouble::from_unsigned(u64::MAX), u64::MAX, 0x403e);
        let large = LongDouble::from_unsigned(1 << 63);
        same(large.add_extended(one), 1 << 63 | 1, 0x403e);
        same(LongDouble::TWO_TO_64.sub_extended(one), u64::MAX, 0x403e);
        let fifth = LongDouble::from_unsigned(u64::MAX / 3);
        same(fifth.mul_extended(three), u64::MAX, 0x403e);
        same(
            LongDouble::from_signed128(-i128::from(u64::MAX)),
            u64::MAX,
            0xc03e,
        );
        assert_eq!(large.add_extended(one).to_unsigned(), 1 << 63 | 1);

        let (tenth, length) = scan_long_double(c"0.1 and more");
        same(tenth, 0xcccc_cccc_cccc_cccd, 0x3ffb);
        assert_eq!(length, 3);
        let mut text = [0; 64];
        let length = format_extended(&mut text, third, ExtendedFormat::Decimal21);
        assert_eq!(&text[..length], b"0.333333333333333333342");
        let length = format_extended_precision(&mut text, third, 5);
        assert_eq!(&text[..length], b"0.33333");

        let half = number(c"-2.5");
        for (found, expected) in [
            (half.trunc(), c"-2"),
            (half.floor(), c"-3"),
            (half.nearby_int(), c"-2"),
            (half.negated().copy_sign(half), c"-2.5"),
            (half.maximum(one), c"1"),
            (half.minimum(one), c"-2.5"),
            (half.ldexp(70), c"-2951479051793528258560"),
            (LongDouble::ZERO.sin(), c"0"),
        ] {
            assert_eq!(found.compare(number(expected)), Some(Ordering::Equal));
        }
        let mut exponent = 0;
        assert_eq!(half.frexp(&mut exponent).to_double(), -0.625);
        assert_eq!(exponent, 2);
    }

    #[test]
    fn a_new_thread_computes_with_the_same_precision() {
        arithmetic();
        std::thread::spawn(arithmetic).join().unwrap();
    }
}
