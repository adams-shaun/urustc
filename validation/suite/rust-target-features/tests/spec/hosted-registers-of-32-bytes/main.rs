// A function with the feature `avx2` may keep a `__m256i` in one register.
// What the loops here compute must not depend on whether it does: the halves
// meet in masks, in stores, in bytes that move from one half to the other and
// in values that a loop carries. Plain loops give the expected results.
use std::arch::x86_64::*;
use std::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn find(text: &[u8], needle: u8) -> Option<usize> {
    let wanted = _mm256_set1_epi8(needle as i8);
    let mut at = 0;
    while at + 32 <= text.len() {
        let bytes = unsafe { _mm256_loadu_si256(text.as_ptr().add(at).cast()) };
        let mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(bytes, wanted)) as u32;
        if mask != 0 {
            return Some(at + mask.trailing_zeros() as usize);
        }
        at += 32;
    }
    text[at..].iter().position(|&b| b == needle).map(|i| at + i)
}

// The byte before each one comes from the other half, or from the last round.
#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn doubled(text: &[u8]) -> Option<usize> {
    let mut last = _mm256_setzero_si256();
    for (n, block) in text.chunks_exact(32).enumerate() {
        let bytes = unsafe { _mm256_loadu_si256(block.as_ptr().cast()) };
        let across = _mm256_permute2x128_si256::<0x21>(last, bytes);
        let before = _mm256_alignr_epi8::<15>(bytes, across);
        let mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(bytes, before)) as u32;
        if mask != 0 {
            return Some(n * 32 + mask.trailing_zeros() as usize);
        }
        last = bytes;
    }
    None
}

// Two nibbles of a byte choose from two tables, as a multi-string search does.
#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn classes(text: &[u8], tables: &[[u8; 32]; 2], out: &mut [u8]) {
    let [low, high] = [0, 1].map(|i| unsafe { _mm256_loadu_si256(tables[i].as_ptr().cast()) });
    let nibble = _mm256_set1_epi8(15);
    for (from, to) in text.chunks_exact(32).zip(out.chunks_exact_mut(32)) {
        let bytes = unsafe { _mm256_loadu_si256(from.as_ptr().cast()) };
        let below = _mm256_shuffle_epi8(low, _mm256_and_si256(bytes, nibble));
        let above = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), nibble);
        let class = _mm256_and_si256(below, _mm256_shuffle_epi8(high, above));
        unsafe { _mm256_storeu_si256(to.as_mut_ptr().cast(), class) };
    }
}

// A block without a class is skipped. The first answer needs no mask at all.
#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn first_class(classes: &[u8]) -> (usize, Option<usize>) {
    let mask = |block: &[u8]| {
        let bytes = unsafe { _mm256_loadu_si256(block.as_ptr().cast()) };
        _mm256_movemask_epi8(_mm256_cmpeq_epi8(bytes, _mm256_set1_epi8(0))) as u32
    };
    let blocks = || classes.chunks_exact(32);
    let empty = blocks().take_while(|block| mask(block) == u32::MAX).count();
    let first = blocks().enumerate().find_map(|(n, block)| {
        let zeros = mask(block);
        (zeros != u32::MAX).then(|| n * 32 + zeros.trailing_ones() as usize)
    });
    (empty, first)
}

// The two halves of the sums end in one number.
#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn weigh(numbers: &[i32], weights: &[i32]) -> i32 {
    let mut sums = _mm256_setzero_si256();
    for (a, b) in numbers.chunks_exact(8).zip(weights.chunks_exact(8)) {
        let (a, b) = unsafe {
            (
                _mm256_loadu_si256(a.as_ptr().cast()),
                _mm256_loadu_si256(b.as_ptr().cast()),
            )
        };
        sums = _mm256_add_epi32(sums, _mm256_mullo_epi32(a, b));
    }
    let half = _mm_add_epi32(
        _mm256_castsi256_si128(sums),
        _mm256_extracti128_si256::<1>(sums),
    );
    let pair = _mm_add_epi32(half, _mm_shuffle_epi32::<0b01_00_11_10>(half));
    _mm_cvtsi128_si32(_mm_add_epi32(pair, _mm_shuffle_epi32::<1>(pair)))
}

// Floats, a value that is live over a call, and lanes that change their half.
#[unsafe(no_mangle)]
#[inline(never)]
#[target_feature(enable = "avx2")]
fn smooth(values: &mut [f32], tell: fn(usize)) {
    let mut before = _mm256_setzero_ps();
    let quarter = _mm256_set1_ps(0.25);
    let half = _mm256_set1_ps(0.5);
    for (n, block) in values.chunks_exact_mut(8).enumerate() {
        let now = unsafe { _mm256_loadu_ps(block.as_ptr()) };
        let last = _mm256_permute2f128_ps::<0x21>(before, now);
        let shifted = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
            _mm256_castps_si256(now),
            _mm256_castps_si256(last),
        ));
        tell(n);
        let sum = _mm256_add_ps(_mm256_mul_ps(shifted, quarter), _mm256_mul_ps(now, half));
        let turned = _mm256_permute2f128_ps::<1>(sum, sum);
        unsafe { _mm256_storeu_ps(block.as_mut_ptr(), turned) };
        before = now;
    }
}

// Code for every processor asks first. The loop of `find` stays out of it.
#[unsafe(no_mangle)]
#[inline(never)]
fn find_anywhere(text: &[u8], needle: u8) -> Option<usize> {
    if is_x86_feature_detected!("avx2") {
        unsafe { find(text, needle) }
    } else {
        text.iter().position(|&b| b == needle)
    }
}

fn text(len: usize) -> Vec<u8> {
    let mut state = 7u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 24) as u8 | 1
    };
    let mut text: Vec<u8> = Vec::with_capacity(len);
    while text.len() < len {
        let byte = next();
        if text.last() != Some(&byte) {
            text.push(byte);
        }
    }
    text
}

fn main() {
    assert!(is_x86_feature_detected!("avx2"));
    let plain = text(200);
    for at in 0..plain.len() {
        let mut text = plain.clone();
        text[at] = 0;
        assert_eq!(find_anywhere(black_box(&text), 0), Some(at));
        text[at] = if at == 0 { 9 } else { text[at - 1] };
        let twice = (1..192).find(|&i| text[i] == text[i - 1]);
        assert_eq!(unsafe { doubled(black_box(&text)) }, twice);
    }
    assert_eq!(find_anywhere(black_box(&plain), 0), None);

    let mut tables = [[0u8; 32]; 2];
    for (i, byte) in tables.iter_mut().flatten().enumerate() {
        *byte = (i * 37 + 11) as u8;
    }
    let mut found = [0u8; 192];
    unsafe { classes(black_box(&plain), &tables, &mut found) };
    for (i, class) in found.into_iter().enumerate() {
        let half = i % 32 / 16 * 16;
        let [low, high] = [plain[i] & 15, plain[i] >> 4].map(|n| half + n as usize);
        assert_eq!(class, tables[0][low] & tables[1][high], "byte {i}");
    }

    let mut sparse = [0u8; 160];
    assert_eq!(unsafe { first_class(black_box(&sparse)) }, (5, None));
    for at in (0..160).rev() {
        sparse[at] = 1 << (at % 8);
        let first = unsafe { first_class(black_box(&sparse)) };
        assert_eq!(first, (at / 32, Some(at)));
    }

    let numbers: Vec<i32> = (0..104).map(|i| i * i - 900).collect();
    let weights: Vec<i32> = (0..104).map(|i| 77 - 3 * i).collect();
    let expected: i32 = numbers.iter().zip(&weights).map(|(a, b)| a * b).sum();
    assert_eq!(unsafe { weigh(black_box(&numbers), &weights) }, expected);

    let values: Vec<f32> = (0..40).map(|i| (i * i % 23) as f32).collect();
    let mut smoothed = values.clone();
    unsafe { smooth(black_box(&mut smoothed), |n| assert!(n < 5)) };
    for (i, value) in smoothed.into_iter().enumerate() {
        let from = i ^ 4;
        let before = if from == 0 { 0.0 } else { values[from - 1] };
        assert_eq!(value, before * 0.25 + values[from] * 0.5, "lane {i}");
    }
    println!("seven loops over 32 bytes at a time");
}
