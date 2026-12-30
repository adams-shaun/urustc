//! The common type of elements and branches when a later one is a slice or a
//! `dyn` reference: those before it are coerced to it, and those after it are not
//! held to the first one's length.
use std::fmt::Debug;

fn middle(name: &str) -> Vec<u8> {
    [&[0, 0], name.as_bytes(), &[7]].concat()
}

fn main() {
    println!("{:?}", middle("ab"));
    let slice: &[u8] = &[4];
    println!("{:?}", [&[0], slice, &[7, 8, 9], &[1, 2], slice]);
    // A vector is dereferenced, and its numbers get their type from the slice.
    println!("{:?}", [&vec![1], slice, &[7], &vec![3, 4]]);
    println!("{:?}", vec![&[5; 2], slice, &[6; 3]]);

    let (mut one, mut two) = ([1], [3, 4]);
    let part: &mut [u8] = &mut two;
    let parts = [&mut one, part, &mut [5, 6, 7]];
    parts.into_iter().for_each(|part| part[0] += 10);
    println!("{one:?} {two:?}");

    // Numbers that nothing decides are `i32` and `f64` behind the object.
    let object: &dyn Debug = &6u8;
    println!("{:?}", [&1.5, object, &7, &"x", &[2, 3], &Some(4)]);
    for case in 0..3 {
        let chosen = if case == 0 { &7 } else { object };
        let matched = match case {
            0 => object,
            1 => &-7,
            _ => &("text", 8),
        };
        println!("{chosen:?} {matched:?}");
    }

    // The first element's type is still what a call's argument is for.
    #[cfg(boxed_text)]
    {
        let object: Box<dyn Debug> = Box::new(5);
        println!("{:?}", [Box::new(1), object, Box::new("x")]);
    }
    #[cfg(no_slice)]
    println!("{:?}", [&[1], &[2, 3], slice]);
}
