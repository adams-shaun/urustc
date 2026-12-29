//! A constant block that control cannot reach is not evaluated, wherever
//! control has left before it. One that it might reach is, even if it never
//! does.
#![allow(unreachable_code, unused)]

const fn quarter(of: u32) -> u32 {
    assert!(of % 4 == 0, "no quarter");
    of / 4
}

fn after_return(x: u32) -> u32 {
    return x;
    let y = const { quarter(1) };
    const { quarter(2) }
}

fn in_branches(x: u32) -> u32 {
    if (return x + 1) {
        const { quarter(1) }
    } else {
        const { quarter(2) }
    }
}

fn in_loops(x: u32) -> u32 {
    while (return x + 2) {
        const { quarter(1) };
    }
    for i in {
        return x;
        0..x
    } {
        const { quarter(2) };
    }
    x
}

fn in_arms(x: u32) -> u32 {
    match x {
        1 if (return 10) => const { quarter(1) },
        2 => match (return 20) {
            () => const { quarter(2) },
        },
        _ => const { quarter(12) },
    }
}

fn after_loops(x: u32) -> u32 {
    loop {
        break return x + 3;
    }
    const { quarter(1) }
}

fn without_value(x: Option<u32>) -> u32 {
    let Some(y) = ({
        return 30;
        x
    }) else {
        const { quarter(1) };
        return 31;
    };
    y
}

#[cfg(reached_loop)]
fn reached_loop() -> u32 {
    loop {
        break;
    }
    const { quarter(1) }
}

#[cfg(reached_branch)]
fn reached_branch() -> u32 {
    if true { 1 } else { const { quarter(1) } }
}

#[cfg(reached_operand)]
fn reached_operand() -> bool {
    false && const { quarter(1) } == 1
}

#[cfg(reached_after)]
fn reached_after(x: u32) -> u32 {
    match x {
        1 if (return 1) => 2,
        _ => const { quarter(1) },
    }
}

fn main() {
    println!("{} {} {}", after_return(1), in_branches(1), in_loops(1));
    println!("{} {} {}", in_arms(1), in_arms(2), in_arms(3));
    println!("{} {}", after_loops(1), without_value(None));
    #[cfg(reached_loop)]
    reached_loop();
    #[cfg(reached_branch)]
    reached_branch();
    #[cfg(reached_operand)]
    reached_operand();
    #[cfg(reached_after)]
    reached_after(2);
}
