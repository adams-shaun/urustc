#![allow(unreachable_code)]

struct Pair {
    left: u8,
}

fn stop(code: u8) -> ! {
    println!("stopped with {code}");
    std::process::exit(0)
}

// The patterns alone give the type of an input that never arrives.
fn unit(value: Option<u8>) -> u8 {
    if let Some(value) = value {
        match (return value) {
            () => {}
        }
    }
    0
}

fn option(value: u8) -> u8 {
    match { return value } {
        Some(1u8) => 1,
        #[cfg(not(missing))]
        Some(_) => 2,
        None => 3,
    }
}

fn structure(value: u8) -> u8 {
    match { return value + 1 } {
        Pair { left } => left,
    }
}

fn binding(value: u8) -> u8 {
    match { return value + 2 } {
        number => {
            #[cfg(mixed)]
            let _: u16 = number;
            number
        }
    }
}

fn from_loop(times: u8) -> u8 {
    let mut count = 0;
    match loop {
        count += 1;
        if count == times {
            return count;
        }
    } {
        "text" => 1,
        _ => 2,
    }
}

// Without an arm nothing gives another type.
fn others(value: u8) -> u8 {
    match { return value + 3 } {}
}

// A `ref` binding borrows the input as it is.
#[cfg(reference)]
fn borrowed(value: u8) -> u8 {
    match stop(value) {
        ref number => {
            let number: &u8 = number;
            *number
        }
    }
}

#[cfg(unknown)]
fn unknown(value: u8) {
    match stop(value) {
        (_left, _right) => {}
    }
}

fn main() {
    println!("{} {}", unit(Some(7)), unit(None));
    println!("{}", from_loop(5));
    for run in [option, structure, binding, others] {
        print!("{} ", run(9));
    }
    println!();
    match stop(others(97)) {
        (true, 0u8..) => println!("true"),
        (false, _) => println!("false"),
    }
}
