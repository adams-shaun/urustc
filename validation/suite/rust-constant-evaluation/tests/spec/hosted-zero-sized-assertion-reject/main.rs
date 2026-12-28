// `CHECK` has no storage and its value is discarded, but the instance for
// `u8` mentions it, so its panic is an error.
struct Buffer<T>(T);

impl<T> Buffer<T> {
    const CHECK: () = assert!(align_of::<T>() >= 4, "misaligned buffer");

    fn new(value: T) -> Self {
        let _ = Self::CHECK;
        Buffer(value)
    }
}

fn main() {
    let words = Buffer::new(1u32);
    let bytes = Buffer::new(2u8);
    println!("{} {}", words.0, bytes.0);
}
