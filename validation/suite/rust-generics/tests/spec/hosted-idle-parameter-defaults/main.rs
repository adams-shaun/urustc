#![deny(warnings)]
#![allow(unexpected_cfgs)]
#![cfg_attr(weakened, forbid(invalid_type_param_default))]

#[cfg(function)]
pub fn denied<T = u8>(_: T) {}

// Allowed, the default says nothing: only the uses decide the type.
#[allow(invalid_type_param_default)]
fn made<T: Default = u8>() -> T {
    T::default()
}

fn first<U, #[expect(invalid_type_param_default)] T = u8>(value: T, _: U) -> T
where
    T: Copy,
{
    value
}

struct Pair<A, B = A>(A, B);

#[allow(invalid_type_param_default)]
impl<A: Copy, B: Into<A> + Copy = u8> Pair<A, B> {
    fn both(&self) -> (A, A) {
        (self.0, self.1.into())
    }
}

#[cfg(implementation)]
impl<A = u8> Pair<A, ()> {}

trait Family {
    #[cfg(not(associated))]
    type Member<T>;
    #[cfg(associated)]
    type Member<T = u8>;

    #[cfg(method)]
    fn method<T = u8>() {}
}

impl Family for u8 {
    type Member<T> = Vec<T>;
}

#[cfg(constant)]
#[allow(invalid_type_param_default)]
fn constant<const N: usize = 1>() {}

#[cfg(unknown)]
#[allow(invalid_type_param_default)]
fn unknown<T = Missing>() {}

fn main() {
    let number: u32 = made();
    println!("{number} {}", first('a', 1));
    println!("{:?}", Pair(1u32, 2u8).both());
    let members: <u8 as Family>::Member<char> = vec!['b'];
    println!("{members:?}");
}
