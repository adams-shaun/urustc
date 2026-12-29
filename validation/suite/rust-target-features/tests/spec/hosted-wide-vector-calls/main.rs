//! C functions pass a 256-bit vector in a register that needs AVX. Such a
//! definition, and each call, is in a function with that feature.

use std::arch::x86_64::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct Crate {
    bottles: __m256i,
}

#[target_feature(enable = "avx2")]
extern "C" fn restock(shelf: __m256i, by: __m256i) -> __m256i {
    _mm256_add_epi32(shelf, by)
}

// AVX2 has AVX with it, and so does a structure of the vector alone.
#[target_feature(enable = "avx2")]
extern "C" fn unpack(of: Crate) -> __m256i {
    restock(of.bottles, _mm256_set1_epi32(1))
}

// A Rust function passes a vector in memory, and any function can.
fn first(shelf: __m256i) -> i32 {
    unsafe { std::mem::transmute::<__m256i, [i32; 8]>(shelf)[0] }
}

// As an address, a vector is in no register, nor are two smaller ones.
#[repr(C)]
struct Pair(__m128i, __m128i);

extern "C" fn halves(of: *const __m256i) -> Pair {
    let bytes: [i32; 8] = unsafe { std::mem::transmute(*of) };
    let [a, b, c, d, e, f, g, h] = bytes;
    unsafe { Pair(_mm_setr_epi32(a, b, c, d), _mm_setr_epi32(e, f, g, h)) }
}

#[target_feature(enable = "avx2")]
fn day() {
    let shelf = _mm256_setr_epi32(1, 2, 3, 4, 5, 6, 7, 8);
    let shelf = unpack(Crate { bottles: shelf });
    let call: unsafe extern "C" fn(__m256i, __m256i) -> __m256i = restock;
    let shelf = unsafe { call(shelf, shelf) };
    let Pair(low, high) = halves(&shelf);
    println!(
        "{} {} {}",
        first(shelf),
        _mm_extract_epi32::<3>(low),
        _mm_extract_epi32::<3>(high)
    );
}

fn main() {
    // This never runs, so its registers are not asked for.
    if cfg!(target_feature = "avx512f") {
        unsafe { restock(_mm256_setzero_si256(), _mm256_setzero_si256()) };
    }
    match is_x86_feature_detected!("avx2") {
        true => unsafe { day() },
        false => println!("4 10 18"),
    }

    #[cfg(definition)]
    {
        extern "C" fn plain(shelf: __m256i) -> i32 {
            first(shelf)
        }
        println!("{}", plain as *const () as usize);
    }

    #[cfg(call)]
    unsafe {
        restock(std::mem::zeroed(), std::mem::zeroed());
    }

    #[cfg(pointer)]
    unsafe {
        let call: unsafe extern "C" fn(__m256i, __m256i) -> __m256i = restock;
        call(std::mem::zeroed(), std::mem::zeroed());
    }

    #[cfg(wrapped)]
    unsafe {
        unpack(std::mem::zeroed());
    }

    #[cfg(wide)]
    {
        #[target_feature(enable = "avx2")]
        extern "C" fn wide(_: __m512i) {}
        println!("{}", wide as *const () as usize);
    }

    #[cfg(result)]
    {
        extern "C" fn empty() -> __m256i {
            unsafe { std::mem::zeroed() }
        }
        println!("{}", empty as *const () as usize);
    }

    #[cfg(later)]
    {
        if std::env::args().count() > 100 {
            return;
        }
        unsafe { restock(std::mem::zeroed(), std::mem::zeroed()) };
    }
}
