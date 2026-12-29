// A constant that fails in another crate's body: a call from a constant of
// this crate is reported at the call, a constant of the other crate at the
// place that crate recorded.

const PICKED: u8 = provider::pick(&[1, 2, 3], 2);

#[cfg(called)]
const PAST: u8 = provider::pick(&[1, 2, 3], 3);

fn main() {
    println!("{PICKED} {}", provider::checked::<4>());
    println!("{}", provider::wide::<u64>());
    #[cfg(called)]
    println!("{PAST}");
    #[cfg(required)]
    provider::checked::<2>();
    #[cfg(inline)]
    provider::wide::<u8>();
}
