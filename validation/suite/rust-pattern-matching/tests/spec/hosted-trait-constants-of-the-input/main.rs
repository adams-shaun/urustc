// `Limit::TOP` names no type: its `Self` is the type of the value that the
// pattern meets, at the end of a range too. A number whose type is decided
// later, or by default, decides it then.

trait Limit {
    const TOP: Self;
}

impl Limit for u8 {
    const TOP: u8 = 5;
}

impl Limit for u16 {
    const TOP: u16 = 50;
}

impl Limit for i32 {
    const TOP: i32 = 9;
}

impl Limit for f64 {
    const TOP: f64 = 0.5;
}

fn small(value: u8) -> &'static str {
    match value {
        Limit::TOP => "top",
        0..Limit::TOP => "below",
        _ => "above",
    }
}

fn by_default() -> &'static str {
    match 7 {
        Limit::TOP => "top",
        1..=Limit::TOP => "in range",
        _ => "above",
    }
}

fn decided_later() -> (bool, u16) {
    let value = 50;
    let top = matches!(value, Limit::TOP);
    (top, value)
}

fn in_a_tuple(value: (u16, f64)) -> &'static str {
    match value {
        (Limit::TOP, 0.0..=Limit::TOP) => "both",
        (_, Limit::TOP) => "float",
        (..=Limit::TOP, _) => "integer",
        _ => "none",
    }
}

#[cfg(no_implementation)]
fn no_implementation(value: i8) -> bool {
    matches!(value, 0..=Limit::TOP)
}

#[cfg(of_parameter)]
fn of_parameter<T: Limit>(value: T) -> bool {
    matches!(value, Limit::TOP)
}

#[cfg(both_types)]
fn both_types(value: u8) -> bool {
    matches!(value, 0..=<u16 as Limit>::TOP)
}

fn main() {
    println!("{} {} {}", small(5), small(4), small(6));
    println!("{} {:?}", by_default(), decided_later());
    for value in [(50, 0.25), (3, 0.5), (3, 0.75), (51, 0.75)] {
        print!("{} ", in_a_tuple(value));
    }
    println!();
}
