//! A pattern tells which part of a variable a closure captures. `if let`,
//! `while let`, `match` and `let` agree.

struct Pair(String, #[allow(dead_code)] String);

fn if_let(pair: Pair) -> usize {
    let first = || {
        #[allow(irrefutable_let_patterns)]
        if let Pair(first, _) = pair {
            drop(first);
        }
    };
    size_of_val(&first)
}

fn by_match(pair: Pair) -> usize {
    let first = || match pair {
        Pair(first, _) => drop(first),
    };
    size_of_val(&first)
}

fn by_let(pair: Pair) -> usize {
    let first = || {
        let Pair(first, _) = pair;
        drop(first);
    };
    size_of_val(&first)
}

fn pair() -> Pair {
    Pair("left".into(), "right".into())
}

fn main() {
    let one = size_of::<String>();
    println!("{}", if_let(pair()) == one);
    println!("{}", by_match(pair()) == one);
    println!("{}", by_let(pair()) == one);

    // The other half stays with its owner.
    let both = pair();
    let greet = || {
        #[allow(irrefutable_let_patterns)]
        if let Pair(first, _) = &both {
            println!("{first}");
        }
    };
    greet();

    let mut state = (Some(3), String::from("kept"));
    let mut count = || {
        while let (Some(n @ 1..), _) = state {
            state.0 = Some(n - 1);
        }
    };
    count();
    println!("{state:?}");

    let split = pair();
    let take = move || {
        #[allow(irrefutable_let_patterns)]
        if let Pair(first, _) = split {
            first.len()
        } else {
            0
        }
    };
    println!("{}", take());
}
