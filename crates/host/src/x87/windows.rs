//! MinGW's functions of `long double`, called by the convention of 64-bit
//! Windows: an argument is in memory, by its address, and so is a result, whose
//! address comes first.
use super::{ExtendedFormat, FULL, LongDouble};
use crate::stdio::snprintf;
use std::ffi::{CStr, CString, c_char, c_int};

/// A `long double` in the memory of C, where it has sixteen bytes.
#[repr(C, align(16))]
struct Slot([u8; 16]);

impl Slot {
    const EMPTY: Self = Self([0; 16]);

    fn new(value: LongDouble) -> Self {
        let mut slot = Self::EMPTY;
        slot.0[..10].copy_from_slice(&value.0);
        slot
    }

    fn value(self) -> LongDouble {
        LongDouble(self.0[..10].try_into().unwrap())
    }
}

/// Calls `$function` with the control word [`FULL`] and restores the thread's.
/// The first 32 of the 48 bytes on the stack are those that a callee may use.
macro_rules! call {
    ($function:ident, $($operand:tt)*) => {
        std::arch::asm!(
            "sub rsp, 48", "fnstcw word ptr [rsp + 32]", "mov dword ptr [rsp + 40], {full}",
            "fldcw word ptr [rsp + 40]", "call {function}", "fldcw word ptr [rsp + 32]",
            "add rsp, 48", full = const FULL as i32, function = sym $function, $($operand)*,
            clobber_abi("C"))
    };
}

// SAFETY: these are symbols alone, of MinGW's C library and of libgcc. `call`
// gives them what their C declarations ask for.
unsafe extern "C" {
    fn __mingw_strtold();
    fn truncl();
    fn ldexpl();
    fn floorl();
    fn frexpl();
    fn sinl();
    fn nearbyintl();
    fn copysignl();
    fn fmaxl();
    fn fminl();
    fn __fixunsxfdi();
    fn __floattixf();
}

pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    let mut end = std::ptr::null_mut::<c_char>();
    let mut out = Slot::EMPTY;
    // SAFETY: the text is terminated, and the result and the end are separate
    // slots of this function. None of the three is retained.
    unsafe {
        call!(__mingw_strtold, in("rcx") &mut out, in("rdx") text.as_ptr(), in("r8") &mut end);
    }
    (out.value(), end.addr() - text.as_ptr().addr())
}

fn format(buffer: &mut [u8; 64], format: &CStr, value: LongDouble) -> usize {
    let length: c_int;
    // SAFETY: the function writes at most the buffer's length. The format has
    // one conversion, of a `long double`, which comes by its address.
    unsafe {
        call!(snprintf, in("rcx") buffer.as_mut_ptr(), in("rdx") buffer.len(),
            in("r8") format.as_ptr(), in("r9") &Slot::new(value), lateout("eax") length);
    }
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, kind: ExtendedFormat) -> usize {
    match kind {
        ExtendedFormat::Hex => format(buffer, c"%La", value),
        ExtendedFormat::Decimal20 => format(buffer, c"%.20Lg", value),
        ExtendedFormat::Decimal21 => format(buffer, c"%.21Lg", value),
    }
}

/// What `snprintf` writes for `%.*Lg` with `digits` and `value`.
pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    let text = CString::new(format!("%.{digits}Lg")).unwrap();
    format(buffer, &text, value)
}

/// A function of one `long double`, or of two.
macro_rules! functions {
    ($($name:ident = $function:ident($($other:ident)?);)*) => {
        $(pub fn $name(self $(, $other: Self)?) -> Self {
            let mut out = Slot::EMPTY;
            // SAFETY: the arguments and the result are separate slots, and
            // the function retains none of them.
            unsafe {
                call!($function, in("rcx") &mut out, in("rdx") &Slot::new(self)
                    $(, in("r8") &Slot::new($other))?);
            }
            out.value()
        })*
    };
}

impl LongDouble {
    functions! {
        sin = sinl();
        floor = floorl();
        trunc = truncl();
        nearby_int = nearbyintl();
        copy_sign = copysignl(rhs);
        maximum = fmaxl(rhs);
        minimum = fminl(rhs);
    }

    pub fn frexp(self, exponent: &mut i32) -> Self {
        let mut out = Slot::EMPTY;
        // SAFETY: the value, the result and the exponent are separate slots.
        unsafe {
            call!(frexpl, in("rcx") &mut out, in("rdx") &Slot::new(self), in("r8") exponent);
        }
        out.value()
    }

    pub fn ldexp(self, exponent: i32) -> Self {
        let mut out = Slot::EMPTY;
        // SAFETY: the value and the result are separate slots, and the
        // exponent is a number.
        unsafe {
            call!(ldexpl, in("rcx") &mut out, in("rdx") &Slot::new(self), in("r8d") exponent);
        }
        out.value()
    }

    /// C++ cast on values already checked to be in uint64's representable range.
    pub fn to_unsigned(self) -> u64 {
        let out: u64;
        // SAFETY: libgcc's function reads the value and returns a number.
        unsafe {
            call!(__fixunsxfdi, in("rcx") &Slot::new(self), lateout("rax") out);
        }
        out
    }

    pub fn from_signed128(value: i128) -> Self {
        let mut out = Slot::EMPTY;
        // SAFETY: libgcc's function takes the integer by its address, as this
        // convention passes every value of sixteen bytes.
        unsafe {
            call!(__floattixf, in("rcx") &mut out, in("rdx") &value);
        }
        out.value()
    }
}
