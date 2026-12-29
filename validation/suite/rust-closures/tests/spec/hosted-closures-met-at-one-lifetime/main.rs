// Closures of an array or of two branches meet as a function pointer. An
// argument whose type each closure states with a lifetime of its own may have
// any lifetime. One that a closure fixes has the same at every call.

fn keep(text: &'static str) -> usize {
    text.len()
}

fn main() {
    let steps = [|text: &str| text.len(), |text: &str| text.len() * 2];
    let mut sum = 0;
    for step in steps {
        let local = String::from("abc");
        sum += step(&local);
    }

    // `keep` fixes the lifetime of `text`.
    let fixed = [|text: _| keep(text), |_: _| 5];
    sum += fixed[0]("four") + fixed[1]("");
    #[cfg(by_a_call)]
    {
        let local = String::from("abc");
        sum += fixed[1](&local);
    }

    println!("{sum} {}", outer("outer", "x"));

    let first = 9;
    let mut list: Vec<&u8> = vec![&first];
    let fill = [
        |list: &mut Vec<_>, item| list.push(item),
        |list: &mut Vec<_>, item| {
            list.clear();
            list.push(item)
        },
    ];
    let second = 4;
    fill[0](&mut list, &second);
    #[cfg(by_a_variable)]
    {
        let third = 3;
        fill[1](&mut list, &third);
    }
    println!("{list:?}");
}

fn outer<'a>(named: &'a str, other: &str) -> usize {
    let of = [|text: &'a str| text.len(), |text: &'a str| text.len() + 1];
    #[cfg(by_a_name)]
    {
        let local = String::from("abc");
        return of[0](&local);
    }
    of[0](named) + of[1](named) + other.len()
}
