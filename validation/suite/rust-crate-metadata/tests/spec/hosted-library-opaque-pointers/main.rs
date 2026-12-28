//! A library's `impl Trait` results hide function pointers and objects whose
//! types bind lifetimes of their own. The client relates the other lifetimes
//! of such a type, and only those.

fn again() -> impl Fn(&u8) -> u8 + Copy {
    shapes::doubled()
}

fn later(bytes: &[u8]) -> impl Iterator<Item = &u8> {
    shapes::all(bytes).skip(1)
}

fn main() {
    println!("{} {}", shapes::doubled()(&3), again()(&4));
    let base = 10;
    println!("{}", shapes::added(&base)(&5));
    let bytes = [1, 2, 3];
    println!("{:?}", shapes::all(&bytes).collect::<Vec<_>>());
    println!("{:?}", later(&bytes).collect::<Vec<_>>());
    println!(
        "{:?}",
        shapes::Shelf::new(&bytes).iter().rev().collect::<Vec<_>>()
    );

    // The second part keeps the second argument's loan, not the first's.
    let kept = {
        let first = 1;
        shapes::pair(&first, &base).1
    };
    println!("{}", kept(&1));

    #[cfg(loan)]
    let wrong = {
        let number = 2;
        shapes::added(&number)
    };
    #[cfg(iterator)]
    let wrong = {
        let bytes = vec![1, 2];
        later(&bytes)
    };
    #[cfg(pair)]
    let wrong = {
        let second = 2;
        shapes::pair(&base, &second).1
    };
    #[cfg(any(loan, iterator, pair))]
    drop(wrong);
}
