//! `offset_of!` takes any type that names a record: an alias, an associated
//! type of a known implementation, or one that a bound fixes. The same holds
//! for a field that the next name goes into.

use std::mem::offset_of;

trait Layout {
    type Store;
}

struct Seats<const N: usize>;

#[repr(C)]
struct Header {
    turn: u8,
    phase: u16,
}

#[repr(C)]
struct Small {
    kind: u8,
    header: Header,
}

#[repr(C)]
struct Large {
    slots: [u64; 4],
    header: Header,
}

impl Layout for Seats<2> {
    type Store = Small;
}

impl Layout for Seats<4> {
    type Store = Large;
}

type Store<const N: usize> = <Seats<N> as Layout>::Store;

#[repr(C)]
struct Table<L: Layout> {
    id: u16,
    store: L::Store,
}

const PHASE: usize = offset_of!(Store<4>, header.phase);

fn header<L: Layout<Store = Small>>() -> usize {
    offset_of!(L::Store, header)
}

fn main() {
    println!("kind: {}", offset_of!(Store<2>, kind));
    println!("small: {}", offset_of!(Store<2>, header));
    println!("large: {}", offset_of!(<Seats<4> as Layout>::Store, header));
    println!("constant: {PHASE}");
    println!(
        "in a field: {}",
        offset_of!(Table<Seats<2>>, store.header.phase)
    );
    println!(
        "in a wider field: {}",
        offset_of!(Table<Seats<4>>, store.header)
    );
    println!("through a bound: {}", header::<Seats<2>>());
}
