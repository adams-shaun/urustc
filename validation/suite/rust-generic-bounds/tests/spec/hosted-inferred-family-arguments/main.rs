//! The arguments of a generic associated type may be left out where it
//! prefixes a value path, or be written `_` in a type. Its clauses then hold
//! for what is inferred.

trait Shelf {
    type Of<T>;
    type Copied<T: Copy>;
    type Rule<F: Fn(u8) -> u32>;
    type Same<F: Fn(u8) -> u32>;
    type View<'a, T: 'a>;
}

struct Lists;

impl Shelf for Lists {
    type Of<T> = Vec<T>;
    type Copied<T: Copy> = Vec<T>;
    type Rule<F: Fn(u8) -> u32> = Option<F>;
    type Same<F: Fn(u8) -> u32> = F;
    type View<'a, T: 'a> = Option<T>;
}

trait Code {
    const CODE: u8;
}

impl<T> Code for Vec<T> {
    const CODE: u8 = std::mem::size_of::<T>() as u8;
}

trait Store {
    type Of<T>: Default + Code;

    fn words() -> Self::Of<u16> {
        Self::Of::default()
    }
}

impl Store for Lists {
    type Of<T> = Vec<T>;
}

fn made<S: Store>() -> (S::Of<u8>, u8) {
    (
        S::Of::default(),
        S::Of::<u32>::CODE + <S as Store>::Of::<u64>::CODE,
    )
}

fn inferred() -> Vec<u8> {
    let mut list = <Lists as Shelf>::Of::new();
    list.push(1);
    list
}

fn written() -> Vec<u16> {
    <Lists as Shelf>::Of::<u16>::with_capacity(4)
}

fn copied() -> u32 {
    let list: <Lists as Shelf>::Copied<_> = vec![1u8, 2];
    let more = <Lists as Shelf>::Copied::from([3u8]);
    #[cfg(argument)]
    let _: <Lists as Shelf>::Copied<_> = vec![String::new()];
    #[cfg(clause)]
    let _: Vec<String> = <Lists as Shelf>::Copied::new();
    list.iter().chain(&more).map(|&n| u32::from(n)).sum()
}

fn ruled(factor: u32) -> u32 {
    // The clauses of `Same` and `Rule` give the closures their signatures.
    let same: <Lists as Shelf>::Same<_> = |n| n.count_ones();
    let other = <Lists as Shelf>::Rule::Some(|n| u32::from(n) * factor);
    #[cfg(closure)]
    let _: <Lists as Shelf>::Rule<_> = Some(|n: u16| n.count_ones());
    #[cfg(signature)]
    let _ = <Lists as Shelf>::Rule::Some(|n| n);
    same(7) + other.map_or(0, |f| f(2))
}

fn viewed(text: &str) -> usize {
    let view: <Lists as Shelf>::View<'_, _> = Some(text);
    #[cfg(lifetime)]
    let _: <Lists as Shelf>::View<'static, _> = Some(text);
    view.map_or(0, str::len)
}

fn main() {
    println!("{:?} {:?} {}", inferred(), written(), copied());
    println!("{:?} {:?}", made::<Lists>(), Lists::words());
    println!("{} {}", ruled(10), viewed("four"));
}
