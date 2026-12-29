// Constants without an initialized byte, and arrays of them, beside constants
// that have some.
use std::hint::black_box;
use std::mem::MaybeUninit;

type Byte = MaybeUninit<u8>;

#[derive(Clone, Copy)]
union Part {
    low: u8,
    all: u32,
}

const NOTHING: MaybeUninit<(u32, u64)> = MaybeUninit::uninit();
const PART: Part = Part { low: 7 };
const FIVE: MaybeUninit<[u64; 2]> = MaybeUninit::new([5, 6]);
const ZEROS: MaybeUninit<[u64; 2]> = MaybeUninit::zeroed();

/// As the sort of the standard library keeps its buffer on the stack.
struct Buffer<const N: usize> {
    _align: [u64; 0],
    bytes: [Byte; N],
}

impl<const N: usize> Buffer<N> {
    fn new() -> Self {
        Buffer {
            _align: [],
            bytes: [const { MaybeUninit::uninit() }; N],
        }
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn u_fill(to: &mut [Byte], from: &[u8]) -> usize {
    for (to, from) in to.iter_mut().zip(from) {
        to.write(*from);
    }
    from.len().min(to.len())
}

fn sum(bytes: &[Byte]) -> u32 {
    bytes.iter().map(|b| u32::from(unsafe { b.assume_init() })).sum()
}

#[unsafe(no_mangle)]
#[inline(never)]
fn u_array(from: &[u8]) -> u32 {
    let mut bytes = [const { Byte::uninit() }; 512];
    let used = u_fill(&mut bytes, from);
    sum(&bytes[..used])
}

#[unsafe(no_mangle)]
#[inline(never)]
fn u_buffer() -> Buffer<4096> {
    Buffer::new()
}

#[unsafe(no_mangle)]
#[inline(never)]
fn u_rows() -> [[MaybeUninit<(u32, u64)>; 3]; 4] {
    [[NOTHING; 3]; 4]
}

/// What the place held before does not matter any more.
#[unsafe(no_mangle)]
#[inline(never)]
fn u_again(place: &mut MaybeUninit<(u32, u64)>, value: Option<(u32, u64)>) {
    *place = NOTHING;
    if let Some(value) = value {
        place.write(value);
    }
}

// One byte of four, all bytes and zeros are values.
#[unsafe(no_mangle)]
#[inline(never)]
fn u_parts() -> [Part; 6] {
    [PART; 6]
}
#[unsafe(no_mangle)]
#[inline(never)]
fn u_fives() -> [MaybeUninit<[u64; 2]>; 3] {
    [FIVE; 3]
}
#[unsafe(no_mangle)]
#[inline(never)]
fn u_zeros() -> [MaybeUninit<[u64; 2]>; 3] {
    [ZEROS; 3]
}
/// The option says that there is something.
#[unsafe(no_mangle)]
#[inline(never)]
fn u_somes() -> [Option<MaybeUninit<u64>>; 5] {
    [const { Some(MaybeUninit::uninit()) }; 5]
}

fn main() {
    println!("{}", u_array(black_box(b"some bytes")));
    let mut buffer = u_buffer();
    let used = u_fill(&mut buffer.bytes[4000..], &[3; 200]);
    println!("{used} {}", sum(&buffer.bytes[4000..][..used]));
    let mut rows = u_rows();
    for (i, row) in rows.iter_mut().enumerate() {
        row[i % 3].write((i as u32, 10 * i as u64));
    }
    for (i, row) in rows.iter().enumerate() {
        print!("{:?} ", unsafe { row[i % 3].assume_init() });
    }
    println!();
    let mut place = MaybeUninit::new((1, 2));
    u_again(&mut place, black_box(Some((3, 4))));
    println!("{:?}", unsafe { place.assume_init() });
    u_again(&mut place, black_box(None));
    println!("{:?}", place.write((5, 6)));
    let mut parts = black_box(u_parts());
    print!("{} ", parts.iter().map(|p| u32::from(unsafe { p.low })).sum::<u32>());
    parts[2].all = 0x0102_0304;
    println!("{}", parts.iter().map(|p| u32::from(unsafe { p.low })).sum::<u32>());
    let total = |all: [MaybeUninit<[u64; 2]>; 3]| -> u64 {
        all.iter().flat_map(|p| unsafe { p.assume_init() }).sum()
    };
    println!("{} {}", total(black_box(u_fives())), total(black_box(u_zeros())));
    println!("{}", black_box(u_somes()).iter().filter(|s| s.is_some()).count());
}
