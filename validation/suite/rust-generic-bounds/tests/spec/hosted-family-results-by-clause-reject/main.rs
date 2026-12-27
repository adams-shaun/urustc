// The clause of `Kept` holds in `Kept` alone. It does not show that `Seen`
// can be cloned.

trait Source {
    type Row;
}

struct Numbers;

impl Source for Numbers {
    type Row = u32;
}

trait Collect {
    type Kept<S: Source>: Clone
    where
        S::Row: Clone;
    type Seen<S: Source>: Clone;
}

struct All;

impl Collect for All {
    type Kept<S: Source>
        = Option<S::Row>
    where
        S::Row: Clone;
    type Seen<S: Source> = Option<S::Row>;
}

fn main() {
    let kept: <All as Collect>::Kept<Numbers> = Some(1);
    let seen: <All as Collect>::Seen<Numbers> = Some(2);
    println!("{kept:?} {seen:?}");
}
