trait Grow {
    type Out;
}

impl<T> Grow for T {
    type Out = Option<Cycle<(T, T)>>;
}

struct Cycle<T: Grow> {
    next: T::Out,
}

fn main() {
    let _ = core::mem::size_of::<Cycle<u8>>();
}
