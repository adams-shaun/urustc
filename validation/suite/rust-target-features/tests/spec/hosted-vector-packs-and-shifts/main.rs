//! Each pack, average, high product and shift by its own count is one
//! instruction. The lanes are checked against the same operation on scalars.
use std::arch::x86_64::*;
use std::hint::black_box;

/// The pseudorandom bytes that `seed` starts.
fn bytes(seed: u64) -> [u8; 64] {
    let mut x = seed;
    std::array::from_fn(|_| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 56) as u8
    })
}

/// Shift counts from zero to past the lane's width.
fn counts<const N: usize>(width: u64) -> [u8; N] {
    let lane = width as usize / 8;
    std::array::from_fn(|at| match at % lane {
        0 => ((at / lane * 13) as u64 % (width + width / 2)) as u8,
        // A count whose high part is set is past the width too.
        last if last == lane - 1 && at / lane % 7 == 6 => 1,
        _ => 0,
    })
}

macro_rules! check {
    ($name:ident, $features:literal, $vector:ty, $lane:ty > $out:ty, $model:expr, $second:expr) => {{
        #[target_feature(enable = $features)]
        fn call(a: $vector, b: $vector) -> $vector {
            $name(a, b)
        }
        const SIZE: usize = size_of::<$vector>();
        const LANES: usize = SIZE / size_of::<$lane>();
        const RESULTS: usize = SIZE / size_of::<$out>();
        for seed in 1..20 {
            let first: [u8; SIZE] = bytes(seed)[..SIZE].try_into().unwrap();
            let second: [u8; SIZE] = $second(seed);
            let found: [$out; RESULTS] = unsafe {
                let (a, b) = black_box((first, second));
                std::mem::transmute(call(std::mem::transmute(a), std::mem::transmute(b)))
            };
            let a: [$lane; LANES] = unsafe { std::mem::transmute(first) };
            let b: [$lane; LANES] = unsafe { std::mem::transmute(second) };
            let expected: [$out; RESULTS] = std::array::from_fn(|at| $model(&a[..], &b[..], at));
            assert_eq!(found, expected, "{} {seed}", stringify!($name));
        }
    }};
}

/// A pack takes each 128-bit part's lanes of the first vector, then the
/// second's, and saturates them.
macro_rules! pack {
    ($name:ident, $features:literal, $vector:ty, $lane:ty > $out:ty) => {
        check!(
            $name, $features, $vector, $lane > $out,
            |a: &[$lane], b: &[$lane], at: usize| {
                let half = 16 / size_of::<$lane>();
                let (part, at) = (at / (2 * half), at % (2 * half));
                let from = if at < half { a } else { b };
                let value = from[part * half + at % half];
                value.clamp(<$out>::MIN as $lane, <$out>::MAX as $lane) as $out
            },
            |seed| bytes(seed + 100)[..size_of::<$vector>()].try_into().unwrap()
        )
    };
}

macro_rules! lanes {
    ($name:ident, $features:literal, $vector:ty, $lane:ty, $model:expr) => {
        check!(
            $name, $features, $vector, $lane > $lane,
            |a: &[$lane], b: &[$lane], at: usize| $model(a[at], b[at]),
            |seed| bytes(seed + 100)[..size_of::<$vector>()].try_into().unwrap()
        )
    };
}

/// A shift by a count past the width leaves zero, or the sign.
macro_rules! shift {
    ($name:ident, $features:literal, $vector:ty, $lane:ty, $model:expr) => {
        check!(
            $name, $features, $vector, $lane > $lane,
            |a: &[$lane], b: &[$lane], at: usize| $model(a[at], b[at]),
            |_| counts(u64::from(<$lane>::BITS))
        )
    };
}

macro_rules! average {
    ($wide:ty) => {
        |a, b| ((a as $wide + b as $wide + 1) >> 1) as _
    };
}

macro_rules! shifts {
    ($signed:ty, $unsigned:ty, $left:ident, $right:ident, $arithmetic:ident, $features:literal, $vector:ty) => {
        shift!($left, $features, $vector, $unsigned, |a: $unsigned, by: $unsigned| {
            if by < <$unsigned>::BITS as $unsigned { a << by } else { 0 }
        });
        shift!($right, $features, $vector, $unsigned, |a: $unsigned, by: $unsigned| {
            if by < <$unsigned>::BITS as $unsigned { a >> by } else { 0 }
        });
        shift!($arithmetic, $features, $vector, $signed, |a: $signed, by: $signed| {
            a >> (by as $unsigned).min(<$unsigned>::BITS as $unsigned - 1)
        });
    };
}

macro_rules! packs_and_products {
    ($features:literal, $dwords:literal, $vector:ty, $names:tt) => {
        packs_and_products!(@ $features, $dwords, $vector, $names);
    };
    (@ $features:literal, $dwords:literal, $vector:ty, [$sb:ident $sw:ident $ub:ident $uw:ident $avgb:ident $avgw:ident $high:ident $highu:ident]) => {
        pack!($sb, $features, $vector, i16 > i8);
        pack!($sw, $features, $vector, i32 > i16);
        pack!($ub, $features, $vector, i16 > u8);
        pack!($uw, $dwords, $vector, i32 > u16);
        lanes!($avgb, $features, $vector, u8, average!(u16));
        lanes!($avgw, $features, $vector, u16, average!(u32));
        lanes!($high, $features, $vector, i16, |a, b| ((a as i32 * b as i32) >> 16) as i16);
        lanes!($highu, $features, $vector, u16, |a, b| ((a as u32 * b as u32) >> 16) as u16);
    };
}

#[cfg(not(avx512))]
fn main() {
    packs_and_products!("sse2", "sse4.1", __m128i, [_mm_packs_epi16 _mm_packs_epi32
        _mm_packus_epi16 _mm_packus_epi32 _mm_avg_epu8 _mm_avg_epu16 _mm_mulhi_epi16 _mm_mulhi_epu16]);
    packs_and_products!("avx2", "avx2", __m256i, [_mm256_packs_epi16 _mm256_packs_epi32
        _mm256_packus_epi16 _mm256_packus_epi32 _mm256_avg_epu8 _mm256_avg_epu16
        _mm256_mulhi_epi16 _mm256_mulhi_epu16]);
    shifts!(i32, u32, _mm_sllv_epi32, _mm_srlv_epi32, _mm_srav_epi32, "avx2", __m128i);
    shifts!(i32, u32, _mm256_sllv_epi32, _mm256_srlv_epi32, _mm256_srav_epi32, "avx2", __m256i);
    let left = |a: u64, by: u64| if by < 64 { a << by } else { 0 };
    let right = |a: u64, by: u64| if by < 64 { a >> by } else { 0 };
    shift!(_mm_sllv_epi64, "avx2", __m128i, u64, left);
    shift!(_mm_srlv_epi64, "avx2", __m128i, u64, right);
    shift!(_mm256_sllv_epi64, "avx2", __m256i, u64, left);
    shift!(_mm256_srlv_epi64, "avx2", __m256i, u64, right);
    println!("26 operations of 128 and 256 bits agree with their scalars");
}

#[cfg(avx512)]
fn main() {
    packs_and_products!("avx512bw", "avx512bw", __m512i, [_mm512_packs_epi16 _mm512_packs_epi32
        _mm512_packus_epi16 _mm512_packus_epi32 _mm512_avg_epu8 _mm512_avg_epu16
        _mm512_mulhi_epi16 _mm512_mulhi_epu16]);
    shifts!(i16, u16, _mm_sllv_epi16, _mm_srlv_epi16, _mm_srav_epi16, "avx512bw,avx512vl", __m128i);
    shifts!(i16, u16, _mm256_sllv_epi16, _mm256_srlv_epi16, _mm256_srav_epi16, "avx512bw,avx512vl", __m256i);
    shifts!(i16, u16, _mm512_sllv_epi16, _mm512_srlv_epi16, _mm512_srav_epi16, "avx512bw", __m512i);
    shifts!(i32, u32, _mm512_sllv_epi32, _mm512_srlv_epi32, _mm512_srav_epi32, "avx512f", __m512i);
    shifts!(i64, u64, _mm512_sllv_epi64, _mm512_srlv_epi64, _mm512_srav_epi64, "avx512f", __m512i);
    let sign = |a: i64, by: i64| a >> (by as u64).min(63);
    shift!(_mm_srav_epi64, "avx512f,avx512vl", __m128i, i64, sign);
    shift!(_mm256_srav_epi64, "avx512f,avx512vl", __m256i, i64, sign);
    println!("25 operations of AVX-512 agree with their scalars");
}
