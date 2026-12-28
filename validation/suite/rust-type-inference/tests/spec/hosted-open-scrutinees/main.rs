//! A scrutinee's type is decided before its arms are checked. `NonNull::from`
//! belongs to several implementations, and the argument picks one. The arms
//! then see a `NonNull<[u8; 3]>`, which coerces to `NonNull<[u8]>` as it does
//! after a `let`.

use std::ptr::NonNull;

fn address<T: ?Sized>(pointer: NonNull<T>) -> usize {
    pointer.as_ptr().cast::<u8>().addr()
}

fn main() {
    let data = [1u8, 2, 3];
    let slice: NonNull<[u8]> = NonNull::from(&data);

    // An arm of `assert_eq!` compares what two patterns bind.
    assert_eq!(slice, NonNull::from(&data));
    match NonNull::from(&data) {
        found => println!("whole: {}", slice == found),
    }
    match (&slice, &NonNull::from(&data)) {
        (left, right) => println!("in a tuple: {}", *left == *right),
    }
    match (NonNull::from(&data),) {
        (found,) => {
            let wide: NonNull<[u8]> = found;
            println!("coerced: {}", wide.len());
        }
    }
    if let (found, true) = (NonNull::from(&data), data.len() == 3) {
        let wide: NonNull<[u8]> = found;
        println!("in a condition: {}", address(wide) == address(slice));
    }
}
