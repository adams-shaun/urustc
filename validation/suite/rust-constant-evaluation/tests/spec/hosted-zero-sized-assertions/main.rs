// Constants of zero size check their arguments. Each instance evaluates
// those it mentions, and only those: the ones that would panic belong to
// instances and paths that no code reaches.
use std::cell::Cell;

struct Ring<T, const N: usize>([T; N]);

impl<T, const N: usize> Ring<T, N> {
    const POWER: () = assert!(N.is_power_of_two(), "capacity must be a power of two");
    const SMALL: () = assert!(size_of::<T>() <= 8);

    fn slot(&self, at: usize) -> usize {
        let _ = Self::POWER;
        Self::SMALL;
        at & (N - 1)
    }

    // No constant is mentioned, so any capacity is fine.
    fn len(&self) -> usize {
        N
    }

    // The return ends the path before the mention.
    #[allow(unreachable_code)]
    fn early(&self) -> usize {
        return N * 2;
        let () = Self::POWER;
        0
    }
}

trait Layout {
    const CHECK: Marker;
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Marker;

impl Layout for u16 {
    const CHECK: Marker = {
        assert!(align_of::<u16>() == 2);
        Marker
    };
}

impl Layout for u8 {
    const CHECK: Marker = panic!("never demanded");
}

fn checked<T: Layout>() -> Marker {
    T::CHECK
}

fn unchecked<T: Layout>() -> usize {
    size_of::<T>()
}

fn main() {
    let calls = Cell::new(0);
    let ring = Ring([7u32; 8]);
    let odd = Ring([(); 3]);
    calls.set(calls.get() + ring.slot(13));
    println!("{} {} {}", calls.get(), odd.len(), odd.early());
    println!("{:?} {}", checked::<u16>(), unchecked::<u8>());
}
