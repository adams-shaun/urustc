//! What a borrowed block, `if` or `match` ends with has an expected type of
//! its own only if the whole operand does. `&{ String::new() }` is a
//! `&String`, which then coerces to `&str`. The tail alone could not.

use std::fmt::Debug;

fn text(value: &str) -> usize {
    value.len()
}

fn bytes(value: &[u8]) -> usize {
    value.len()
}

fn fill(value: &mut [u8]) -> usize {
    value.fill(7);
    value.len()
}

fn show(value: &dyn Debug) -> String {
    format!("{value:?}")
}

fn call(action: &Box<dyn Fn() -> u8>) -> u8 {
    action()
}

#[cfg(boxed)]
fn number(_: &i32) {}

fn main() {
    let owned = String::from("owned");
    let yes = owned.len() == 5;
    println!("{}", text(&{ String::from("abc") }));
    println!(
        "{}",
        text(&if yes {
            String::from("ab")
        } else {
            String::new()
        })
    );
    println!("{}", text(&if yes { "literal" } else { &owned }));
    println!("{}", bytes(&{ vec![1, 2] }) + bytes(&{ [1, 2, 3] }));
    println!("{}", fill(&mut { [0; 4] }));
    println!(
        "{} {}",
        show(&{ 1 }),
        show(&match yes {
            true => 'a',
            false => 'b',
        })
    );

    // The box is stored where the block's value goes: here the expected
    // type reaches the tail, and the closures become one trait object.
    println!(
        "{}",
        call(&if yes { Box::new(|| 1) } else { Box::new(|| 2) })
    );
    let nothing: &Option<Box<dyn Send>> = &{ None };
    let something: &Option<Box<dyn Send>> = &{ Some(Box::new(1)) };
    println!("{} {}", nothing.is_some(), something.is_some());

    // `&{ Box::new(1) }` is no `&i32`: the tail meets `i32` first.
    #[cfg(boxed)]
    number(&{ Box::new(1) });
}
