//! Unsafe code in a length: the evaluation has to find the pointer that is
//! used after its referent, at a wrong address or for two places at once.
use std::marker::PhantomData;
use std::mem::{MaybeUninit, offset_of, size_of};
use std::ptr::{self, NonNull};

#[repr(C)]
struct Packet {
    kind: u8,
    size: u32,
    tail: u16,
}

struct Buffer {
    after: [u8; distance()],
    text: [u8; letters(b"four")],
    total: [u8; sum(&[1, 2, 3])],
    middle: [u8; middle(&[3, 4, 5]).len() + middle(&[3, 4, 5])[0] as usize],
}

/// How far `tail` stands from the start, without a value to look at.
const fn distance() -> usize {
    let packet = MaybeUninit::<Packet>::uninit();
    let start = packet.as_ptr();
    unsafe {
        (&raw const (*start).tail)
            .cast::<u8>()
            .offset_from(start.cast::<u8>()) as usize
    }
}

const fn letters(bytes: &[u8]) -> usize {
    unsafe { str::from_utf8_unchecked(bytes) }.len()
}

const fn sum(all: &[u32]) -> usize {
    let start = all.as_ptr();
    let (mut at, mut total) = (0, 0);
    while at < all.len() {
        total += unsafe { *start.add(at) as usize };
        at += 1;
    }
    total
}

const fn middle(all: &[u32]) -> &[u32] {
    unsafe { std::slice::from_raw_parts(all.as_ptr().add(1), all.len() - 2) }
}

/// A list that ends at a node without a next one.
struct Node<'a> {
    value: usize,
    next: Option<NonNull<Node<'a>>>,
    list: PhantomData<&'a Node<'a>>,
}

const fn last(node: &Node<'_>) -> usize {
    let mut at = NonNull::from_ref(node);
    while let Some(next) = unsafe { at.as_ref() }.next {
        at = next;
    }
    unsafe { at.as_ref() }.value
}

const fn listed() -> usize {
    let end = Node {
        value: 5,
        next: None,
        list: PhantomData,
    };
    let start = Node {
        value: 9,
        next: Some(NonNull::from_ref(&end)),
        list: PhantomData,
    };
    last(&start)
}

#[repr(C, align(4))]
struct Aligned([u8; 4]);

const fn halves(bytes: &Aligned) -> usize {
    let start = ptr::from_ref(bytes).cast::<u16>();
    unsafe { start.read() as usize + start.add(1).read() as usize }
}

const fn exchanged() -> usize {
    let mut pair = [3usize, 8];
    let start = pair.as_mut_ptr();
    unsafe { ptr::swap(start, start.add(1)) };
    pair[0]
}

#[cfg(UNION)]
union Address<'a> {
    of: &'a usize,
    kept: &'static usize,
}

#[repr(u8)]
#[derive(Clone, Copy)]
enum Level {
    Low = unsafe { *ptr::from_ref(&3u8) },
    High,
}

#[cfg(any(RETURNED, DISCRIMINANT, GENERIC))]
const fn escaped() -> *const usize {
    let x = 5;
    &x
}

#[cfg(EXPIRED)]
const WRONG: [u8; {
    let kept: *const usize;
    {
        let x = 2usize;
        kept = &x;
    }
    unsafe { *kept }
}] = [0; 2];

#[cfg(RETURNED)]
struct Wrong([u8; unsafe { escaped().read() }]);

#[cfg(LENT)]
const fn lent() -> &'static usize {
    let x = 5;
    unsafe { std::mem::transmute::<&usize, &'static usize>(&x) }
}
#[cfg(LENT)]
struct Wrong([u8; *lent()]);

#[cfg(UNION)]
const fn stored() -> &'static usize {
    let x = 5;
    let address = Address { of: &x };
    unsafe { address.kept }
}
#[cfg(UNION)]
struct Wrong([u8; *stored()]);

#[cfg(DISCRIMINANT)]
#[repr(usize)]
enum Wrong {
    First = unsafe { *escaped() },
}

#[cfg(UNALIGNED)]
const fn wide(bytes: &[u8; 4]) -> usize {
    unsafe { *ptr::from_ref(bytes).cast::<u32>() as usize }
}
#[cfg(UNALIGNED)]
struct Wrong([u8; wide(&[1, 0, 0, 0])]);

#[cfg(BYTES)]
struct Wrong(
    [u8; {
        let packed = [1u16, 2, 3];
        let odd = packed.as_ptr().cast::<u8>().wrapping_add(1).cast::<u16>();
        unsafe { odd.read() as usize }
    }],
);

#[cfg(OVERLAPPING)]
const fn onto_itself() -> usize {
    let mut x = 5;
    let place = &raw mut x;
    unsafe { ptr::copy_nonoverlapping(place, place, 1) };
    x
}
#[cfg(OVERLAPPING)]
struct Wrong([u8; onto_itself()]);

#[cfg(GENERIC)]
const fn through<T: Copy>(make: *const T) -> T {
    unsafe { make.read() }
}
#[cfg(GENERIC)]
struct Wrong([u8; through(escaped())]);

fn main() {
    let buffer = Buffer {
        after: [0; 8],
        text: [1; 4],
        total: [2; 6],
        middle: [3; 5],
    };
    println!("{} {}", buffer.after.len(), offset_of!(Packet, tail));
    println!(
        "{} {} {}",
        buffer.text.len(),
        buffer.total.len(),
        buffer.middle.len()
    );
    println!("{} {}", [0u8; listed()].len(), [0u8; exchanged()].len());
    println!("{}", size_of::<[u8; halves(&Aligned([1, 0, 6, 0]))]>());
    println!("{} {}", Level::Low as u8, Level::High as u8);
}
