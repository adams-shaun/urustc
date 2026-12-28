// `k#fn` is one token from edition 2021 on, and an experimental one. It is
// refused as a file is read, so each of the files here has its own `cfg`.
macro_rules! count {
    ($($token:tt)*) => { [$(stringify!($token)),*].len() };
}

#[cfg(input)]
mod input;
#[cfg(output)]
mod output;
#[cfg(removed)]
mod removed;

fn main() {
    // Neither text nor three tokens with spaces.
    println!("{} {}", "k#fn", count!(k # fn));
    // The body of this macro has `k#offset_of`, and `core` has the feature.
    println!("{}", std::mem::offset_of!((u64, u8), 0) % 8);
}
