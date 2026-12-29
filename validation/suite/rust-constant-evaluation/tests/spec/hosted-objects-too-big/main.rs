//! A type of 2^61 bytes or more (2^31 on a 32-bit target) has no layout. Naming
//! it is no error, asking for its size or for storage of it is.
use std::marker::PhantomData;
use std::mem::{needs_drop, size_of};

const BITS: u32 = if usize::BITS == 64 { 61 } else { 31 };
type Largest = [u8; (1 << BITS) - 1];
type TooBig = [u8; 1 << BITS];

#[allow(dead_code)]
struct Pointers<'a> {
    shared: Option<&'a TooBig>,
    raw: *const [TooBig; 4],
    marker: PhantomData<TooBig>,
}

#[allow(dead_code)]
enum Big {
    Bytes([u8; 1 << (BITS - 1)]),
    Words([u64; 1 << (BITS - 4)]),
    None,
}

const NONE: Option<&TooBig> = None;

/// Never reached.
const UNREACHED: usize = {
    if NONE.is_some() {
        let bytes = [1u8; usize::MAX];
        bytes[0] as usize
    } else {
        size_of::<Largest>() >> (BITS - 3)
    }
};

const fn count<T>(values: &[T]) -> usize {
    values.len()
}

#[cfg(ARRAY)]
const WRONG: usize = size_of::<TooBig>();

#[cfg(STRUCT)]
const WRONG: usize = {
    struct Halves([u8; 1 << (BITS - 1)], [u8; 1 << (BITS - 1)]);
    size_of::<Halves>()
};

#[cfg(ENUM)]
const WRONG: usize = size_of::<Option<Largest>>();

#[cfg(TUPLE)]
const WRONG: usize = align_of::<(Largest, u8)>();

/// Its element has no layout.
#[cfg(EMPTY)]
const WRONG: usize = size_of::<[TooBig; 0]>();

#[cfg(ALIGNED)]
const WRONG: usize = {
    #[repr(align(16))]
    struct Aligned(Largest);
    size_of::<Aligned>()
};

#[cfg(LENGTH)]
#[allow(dead_code)]
struct Wrong([u8; size_of::<TooBig>() >> (BITS - 1)]);

#[cfg(DEFAULT)]
#[allow(dead_code)]
struct Wrong<
    T = [(); {
            let _bytes = [0u8; usize::MAX];
            1
        }],
>(T);

#[cfg(LOCAL)]
const WRONG: usize = {
    let bytes = [0u8; usize::MAX];
    bytes.len()
};

#[cfg(UNREAD)]
#[allow(dead_code)]
const UNREAD: () = {
    let _bytes = [0u8; usize::MAX];
};

#[cfg(PROMOTED)]
const WRONG: usize = count::<TooBig>(&[]);

#[cfg(INSTANCE)]
fn sizes<T>() -> usize {
    size_of::<T>()
}

#[cfg(STEP)]
fn second(first: *const TooBig) -> *const TooBig {
    first.wrapping_add(1)
}

#[cfg(EXTERN)]
unsafe extern "C" {
    static WRONG: TooBig;
}

/// Small enough for an object, but not for a compiler.
#[cfg(MEMORY)]
#[allow(dead_code)]
const UNREAD: () = {
    let _bytes = [0u8; (1 << 47) - 1];
};

fn main() {
    let pointer = size_of::<usize>();
    println!(
        "{} {}",
        size_of::<Pointers>() / pointer,
        size_of::<Big>() >> (BITS - 3)
    );
    println!("{} {}", UNREACHED, needs_drop::<(TooBig, u8)>());
    println!("{} {}", NONE.is_none(), count::<u8>(&[1, 2]));
    #[cfg(any(ARRAY, STRUCT, ENUM, TUPLE, EMPTY, ALIGNED, LOCAL, PROMOTED))]
    println!("{WRONG}");
    #[cfg(INSTANCE)]
    println!("{}", sizes::<TooBig>());
    #[cfg(REACHED)]
    if std::env::args().count() > 3 {
        let bytes = [1u8; usize::MAX];
        println!("{}", bytes[UNREACHED]);
    }
    #[cfg(STEP)]
    println!("{:?}", second(std::ptr::null()));
}
