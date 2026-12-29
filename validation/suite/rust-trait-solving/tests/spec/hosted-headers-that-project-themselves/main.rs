//! `impl<T: Step> Reach<T> for Next<T::Unit>` beside `impl<T> Reach<T> for T`:
//! they meet for a `T` that is `Next<T::Unit>`, if there is one.

struct Next<T>(T);

trait Step {
    type Unit;
    const NAME: &'static str;
}

/// `Next<u8>` steps to `u16`, so it isn't `Next<Self::Unit>`.
#[cfg(not(any(same, open, endless)))]
impl Step for Next<u8> {
    type Unit = u16;
    const NAME: &'static str = "byte";
}

#[cfg(same)]
impl Step for Next<u8> {
    type Unit = u8;
    const NAME: &'static str = "byte";
}

/// `Unit` is its own argument for every `Next`.
#[cfg(open)]
impl<T> Step for Next<T> {
    type Unit = T;
    const NAME: &'static str = "any";
}

/// `T = Next<T::Unit>` is `Next<Next<..>>` without an end.
#[cfg(endless)]
impl<T: Step> Step for Next<T> {
    type Unit = Next<T::Unit>;
    const NAME: &'static str = "nested";
}

impl Step for u32 {
    type Unit = char;
    const NAME: &'static str = "word";
}

trait Reach<T> {
    fn reach(&self) -> String;
}

impl<T> Reach<T> for T {
    fn reach(&self) -> String {
        "itself".to_owned()
    }
}

impl<T: Step> Reach<T> for Next<T::Unit> {
    fn reach(&self) -> String {
        format!("from {}", T::NAME)
    }
}

/// The same for the names of inherent members.
struct Pair<A, B>(A, B);

impl<A> Pair<A, A> {
    fn kind() -> &'static str {
        "equal"
    }
}

impl<T: Step> Pair<T, Next<T::Unit>> {
    fn kind() -> &'static str {
        T::NAME
    }
}

/// With two impls for `Next` either may be the one.
#[cfg(several)]
impl Step for Next<i8> {
    type Unit = i16;
    const NAME: &'static str = "signed";
}

#[cfg(any(same, open, endless, several))]
fn main() {}

#[cfg(not(any(same, open, endless, several)))]
fn main() {
    println!("{}", Reach::<Next<u16>>::reach(&Next(1u16)));
    println!("{}", Reach::<u32>::reach(&Next('c')));
    println!(
        "{} {}",
        Pair::<u8, u8>::kind(),
        Pair::<u32, Next<char>>::kind()
    );

    let pair = Pair(Next(1u8), Next(2u16));
    let step: &dyn Reach<Next<u8>> = &pair.1;
    println!("{} {}", step.reach(), pair.0.0);
}
