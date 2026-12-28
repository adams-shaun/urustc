//! Array lengths computed through pointers to elements: copies, swaps,
//! subslices and distances.

use std::mem::MaybeUninit;
use std::ptr;

/// A name of up to eight bytes.
#[derive(Clone, Copy)]
struct Name {
    bytes: [u8; 8],
    len: usize,
}

impl Name {
    const fn new(text: &str) -> Name {
        let mut name = Name {
            bytes: [0; 8],
            len: 0,
        };
        name.push(text);
        name
    }

    const fn push(&mut self, text: &str) {
        let end = self.len + text.len();
        let (_, rest) = self.bytes.split_at_mut(self.len);
        let (place, _) = rest.split_at_mut(text.len());
        place.copy_from_slice(text.as_bytes());
        self.len = end;
    }

    const fn sum(&self) -> usize {
        let (mut at, mut sum) = (0, 0);
        while at < self.len {
            sum += self.bytes[at] as usize - 96;
            at += 1;
        }
        sum
    }
}

const NAME: Name = {
    let mut name = Name::new("ab");
    name.push("cd");
    name
};

/// `copy` may move elements onto their neighbours.
const fn moved() -> usize {
    let mut a = [1usize, 2, 3, 4];
    let first = a.as_mut_ptr();
    unsafe {
        ptr::copy(first, first.add(1), 3);
    }
    a[0] * 1000 + a[1] * 100 + a[2] * 10 + a[3]
}

/// Every pointer to an array sees a store through another.
const fn shared() -> usize {
    let mut a = [0u32; 4];
    let all = a.as_mut_ptr();
    let tail = ptr::slice_from_raw_parts_mut(unsafe { all.add(2) }, 2);
    a = [3; 4];
    unsafe {
        (*tail)[1] += 1;
        *all.add(1) = 9;
        (*tail)[0] as usize + a[3] as usize + a[1] as usize
    }
}

const fn swapped() -> usize {
    let mut words = ["one", "three", "fifteen"];
    words.swap(0, 2);
    words.reverse();
    let mut last = [1u8, 2, 3];
    if let Some((_, rest)) = last.split_first_mut() {
        rest[1] = 40;
    }
    words[2].len() * 100 + last[2] as usize
}

/// A string made of a part of an array is as long as that part.
const fn texts() -> usize {
    let mut buffer = [b'a'; 6];
    let encoded = 'é'.encode_utf8(&mut buffer).len();
    let part = &raw mut buffer as *mut u8 as *mut [u8; 3];
    let part: &mut [u8] = unsafe { &mut *part };
    let text = unsafe { std::str::from_utf8_unchecked_mut(part) };
    text.make_ascii_uppercase();
    encoded * 1000 + text.len() * 100 + text.as_bytes()[2] as usize
}

/// Bytes stored into a part of the storage.
const fn bytes() -> usize {
    let mut a = [0u32; 2];
    let bytes = a.as_mut_ptr() as *mut u8;
    let half = [1u8, 1];
    unsafe {
        bytes.add(4).write(5);
        ptr::copy_nonoverlapping(half.as_ptr(), bytes.add(5), 2);
        (bytes.add(2) as *mut u16).write(1);
        a.as_mut_ptr().cast::<u8>().write_bytes(3, 1);
    }
    a[0] as usize + a[1] as usize
}

const fn distance() -> isize {
    let mut a = [0u64; 5];
    let range = a.as_mut_ptr_range();
    unsafe { range.end.offset_from(range.start.add(1)) }
}

const fn initialized() -> usize {
    let mut slots = [const { MaybeUninit::<u16>::uninit() }; 3];
    let first = slots.as_mut_ptr() as *mut u16;
    let mut at = 0;
    while at < 3 {
        unsafe { first.add(at).write(at as u16 + 1) };
        at += 1;
    }
    let slots: [u16; 3] = unsafe { std::mem::transmute(slots) };
    slots[0] as usize * 100 + slots[1] as usize * 10 + slots[2] as usize
}

/// A byte of a letter, and a text of them.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct Letter(u8);

#[repr(transparent)]
struct Letters([Letter]);

impl Letters {
    const fn of(text: &str) -> &Letters {
        let first = text.as_ptr() as *const Letter;
        unsafe { &*(ptr::slice_from_raw_parts(first, text.len()) as *const Letters) }
    }

    const fn last(&self) -> usize {
        let first = self.0.as_ptr() as *const u8;
        unsafe { *first.add(self.0.len() - 1) as usize - 96 }
    }
}

/// A pointer to an element is to the same array as a wrapper's.
const fn wrapped() -> usize {
    let pairs = [[1u8, 2], [3, 4]];
    let first = pairs[1].as_ptr() as *const Letter;
    let letters = Letters::of("abcdefg");
    letters.last() * 100 + letters.0.len() * 10 + unsafe { (*first.add(1)).0 as usize }
}

#[cfg(PAST_COPY)]
const PAST: [u8; unsafe {
    let (a, mut b) = ([1usize; 3], [0usize; 2]);
    ptr::copy_nonoverlapping(a.as_ptr(), b.as_mut_ptr(), 3);
    b[0]
}] = [0; 1];

#[cfg(OVERLAP)]
const PAST: [u8; unsafe {
    let mut a = [1usize; 3];
    let first = a.as_mut_ptr();
    ptr::copy_nonoverlapping(first, first.add(1), 2);
    a[0]
}] = [0; 1];

#[cfg(PAST_END)]
const PAST: [u8; unsafe {
    let mut a = [1usize; 3];
    let past = a.as_mut_ptr().add(4);
    past.is_null() as usize + 1
}] = [0; 1];

#[cfg(UNALIGNED)]
const PAST: [u8; unsafe {
    let mut a = [1u32; 2];
    (a.as_mut_ptr() as *mut u8).add(1).cast::<u16>().write(0);
    1
}] = [0; 1];

#[cfg(UNWRITTEN)]
const PAST: [u8; unsafe {
    let mut a = [MaybeUninit::<usize>::uninit(); 2];
    let first = a.as_mut_ptr() as *mut usize;
    first.write(1);
    ptr::copy(first.add(1), first, 1);
    *first
}] = [0; 1];

/// The barrier has no effect on a constant.
const HINTED: usize = std::hint::black_box(6);

fn main() {
    println!("{} {}", [0u8; NAME.sum()].len(), NAME.len);
    println!("{} {}", [0u8; moved()].len(), [0u8; shared()].len());
    println!(
        "{} {}",
        [0u8; swapped()].len(),
        [0u8; bytes()].len() == 0x10000 + 3 + 0x10105
    );
    println!("{}", [0u8; texts()].len());
    println!(
        "{} {}",
        [0u8; distance() as usize].len(),
        [0u8; initialized()].len()
    );
    println!(
        "{} {} {}",
        [0u8; size_of_val("four")].len(),
        [0u8; align_of_val(&[1u16, 2])].len(),
        [0u8; std::mem::needs_drop::<(u8, String)>() as usize].len()
    );
    println!("{} {}", [0u8; std::hint::black_box(4)].len(), HINTED);
    println!("{}", [0u8; wrapped()].len());
    #[cfg(any(PAST_COPY, OVERLAP, PAST_END, UNALIGNED, UNWRITTEN))]
    println!("{}", PAST.len());
}
