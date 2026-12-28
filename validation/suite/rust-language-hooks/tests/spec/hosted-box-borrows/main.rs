//! A borrowed box coerces to a borrow of what it owns, without a call to
//! `Deref`: the place `*b` is a part of the box. So two fields can be
//! borrowed at once, and unsized contents work alike.

use std::rc::Rc;

fn length(text: &str) -> usize {
    text.len()
}

fn increment(number: &mut u32) {
    *number += 1;
}

fn inner<T: ?Sized>(value: &Box<T>) -> &T {
    value
}

fn inner_mut<T: ?Sized>(value: &mut Box<T>) -> &mut T {
    value
}

/// Two boxes, an `Rc` and a `String` lie on the way.
fn nested(value: &Box<Box<Rc<String>>>) -> &str {
    value
}

fn both(value: &mut Box<(u32, String)>) -> (&mut u32, &mut String) {
    let pair: &mut (u32, String) = value;
    (&mut pair.0, &mut pair.1)
}

#[cfg(outlives)]
fn longer<'a, 'b>(value: &'a Box<&'b mut u32>) -> &'b u32 {
    value
}

fn main() {
    let text: Box<str> = "hello".into();
    println!("{} {}", length(&text), length(&Box::new("literal")));

    let mut number = Box::new(4);
    increment(&mut number);
    *inner_mut(&mut number) += 10;
    println!("{number} {}", inner(&number));
    println!(
        "{}",
        nested(&Box::new(Box::new(Rc::new(String::from("deep")))))
    );

    let add: Box<dyn Fn(u32) -> u32> = Box::new(move |x| x + *number);
    let object: &dyn Fn(u32) -> u32 = &add;
    println!("{}", object(1));

    let mut pair = Box::new((1, String::from("a")));
    let (left, right) = both(&mut pair);
    *left += 1;
    right.push('!');
    println!("{pair:?}");

    #[cfg(dropped)]
    {
        let kept: &u32;
        {
            let short = Box::new(1);
            kept = &short;
        }
        println!("{kept}");
    }
}
