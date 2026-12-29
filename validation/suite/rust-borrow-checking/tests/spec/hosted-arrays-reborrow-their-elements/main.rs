//! An array whose elements are `&mut T` and `&T` holds shared references. The
//! mutable one is borrowed for as long as the array is used.

struct Held<'a>(&'a mut i32);

fn main() {
    let (mut one, mut two) = (1, 2);
    let (a, b) = (&mut one, &mut two);
    let shared = [a, &5, b];
    println!("{shared:?}");
    #[cfg(first)]
    {
        *a += 10;
        println!("{shared:?}");
    }
    #[cfg(later)]
    {
        *b += 10;
        println!("{shared:?}");
    }
    // The loans end with the last use of the array.
    *a += 10;
    *b += 10;
    println!("{one} {two}");

    // The element that needs a coercion is borrowed in the same way.
    let mut list = vec![1, 2];
    let grown = &mut list;
    let fixed: &[i32] = &[3];
    let slices = [grown, fixed];
    println!("{slices:?}");
    grown.push(4);
    #[cfg(slice)]
    println!("{slices:?}");
    println!("{grown:?}");

    let mut number = 6;
    let held = Held(&mut number);
    let fields = [&7, held.0];
    #[cfg(field)]
    {
        *held.0 = 8;
    }
    println!("{fields:?}");
    *held.0 = 9;
    println!("{number}");

    // A raw pointer keeps no loan, wherever the reference stands.
    let mut cell = 1;
    let null = std::ptr::null_mut();
    let pointers = [&mut cell, null];
    cell += 1;
    println!("{} {}", unsafe { *pointers[0] }, pointers[1].is_null());
    let read = [&raw const cell, &cell];
    cell += 1;
    println!("{} {cell}", unsafe { *read[1] });
}
