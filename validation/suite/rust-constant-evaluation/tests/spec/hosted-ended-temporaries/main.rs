//! A temporary's storage in a constant ends with its scope as in a run, unless
//! the borrow is promoted or the constant's value keeps the temporary.
#[cfg(any(VALUE, FIELD, STATIC, COPIED))]
use std::cell::Cell;
use std::cell::UnsafeCell;

struct Shared<T>(T);
unsafe impl<T> Sync for Shared<T> {}

struct Pair(u8, u8);

impl Pair {
    const fn new(x: u8) -> Pair {
        Pair(x, x + 1)
    }
    const fn second(&self) -> *const u8 {
        &self.1
    }
    const fn first_mut(&mut self) -> *mut u8 {
        &mut self.0
    }
}

/// Promoted: a constant function's call in a constant is one more constant.
const PROMOTED: *const u8 = Pair::new(3).second();
/// Kept by the value.
static mut KEPT: (&mut u8, &mut [u8]) = (&mut Pair::new(4).1, &mut [6, 7]);
/// The storage of another static.
static HELD: Shared<UnsafeCell<[u8; 2]>> = Shared(UnsafeCell::new([7, 8]));
static ADDRESS: Shared<*mut u8> = Shared(HELD.0.get().cast());

struct Table<const N: u8>;

impl<const N: u8> Table<N> {
    /// `pair` lives as long as its block, the array as long as the value.
    const ROW: &'static [u8] = {
        let pair = &Pair::new(N);
        &[pair.0, unsafe { *pair.second() }]
    };
}

/// Each temporary is read before its statement ends.
const fn sum(count: u8) -> u8 {
    let (mut at, mut sum) = (0, 0);
    while at < count {
        sum += unsafe { *Pair::new(at).second() };
        match &Pair::new(at) {
            pair if pair.0 > 1 => sum += unsafe { *pair.second() },
            _ => {}
        }
        let kept = &mut Pair::new(at);
        unsafe { *kept.first_mut() += 1 };
        sum += kept.0;
        at += 1;
    }
    sum
}

struct Sums([u8; sum(3) as usize]);

#[cfg(VALUE)]
const WRONG: *mut u32 = Cell::new(42).as_ptr();

#[cfg(FIELD)]
const WRONG: (u8, Option<*mut u32>) = (1, Some(Cell::new(42).as_ptr()));

#[cfg(STATIC)]
static WRONG: Shared<*mut u32> = Shared(Cell::new(42).as_ptr());

#[cfg(COPIED)]
const CELL: Shared<Cell<u32>> = Shared(Cell::new(42));
/// Of a copy of `CELL`.
#[cfg(COPIED)]
const WRONG: Shared<*mut u32> = Shared(CELL.0.as_ptr());

#[cfg(RETURNED)]
const fn returned() -> *const u8 {
    Pair::new(3).second()
}
#[cfg(RETURNED)]
const WRONG: *const u8 = returned();

#[cfg(any(STATEMENT, LENGTH))]
const fn wrong(x: u8) -> u8 {
    let second = Pair::new(x).second();
    unsafe { *second }
}
#[cfg(STATEMENT)]
const WRONG: u8 = wrong(3);

#[cfg(LENGTH)]
struct Wrong([u8; wrong(3) as usize]);

/// Since edition 2024 a tail's temporaries end before its block's.
#[cfg(TAIL)]
const fn tail(x: u8) -> u8 {
    unsafe { *{ Pair::new(x).second() } }
}
#[cfg(TAIL)]
const WRONG: u8 = tail(3);

#[cfg(BRANCH)]
const fn branch(x: u8) -> u8 {
    let second = if x > 2 {
        Pair::new(x).second()
    } else {
        Pair::new(9).second()
    };
    unsafe { *second }
}
#[cfg(BRANCH)]
const WRONG: u8 = branch(3);

#[cfg(EXCLUSIVE)]
const WRONG: u8 = {
    let first = Pair::new(3).first_mut();
    unsafe { *first }
};

#[cfg(INSTANCE)]
const fn copied<T: Copy>(x: T) -> T {
    let kept = std::ptr::from_ref(&[x; 2]);
    let copy = std::ptr::from_ref(&if true { [x; 2] } else { [x; 2] });
    unsafe {
        if (*kept).len() == 2 {
            (*copy)[1]
        } else {
            (*kept)[0]
        }
    }
}
#[cfg(INSTANCE)]
const WRONG: u8 = copied(3);

fn main() {
    unsafe {
        *KEPT.0 += 1;
        KEPT.1[1] += 1;
        println!("{} {} {}", *PROMOTED, *KEPT.0, KEPT.1[0] + KEPT.1[1]);
    }
    unsafe { *ADDRESS.0 += 1 };
    println!("{:?} {:?}", unsafe { *HELD.0.get() }, Table::<4>::ROW);
    println!("{} {}", sum(4), Sums([0; 15]).0.len());
    #[cfg(INLINE)]
    println!("{:?}", const { UnsafeCell::new(1).get() });
}
