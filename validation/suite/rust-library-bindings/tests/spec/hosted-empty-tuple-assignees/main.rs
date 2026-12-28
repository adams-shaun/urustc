//! The empty tuple is an assignee: it takes a unit value and stores
//! nothing, alone or as a part of another assignee.

fn say(name: &str) {
    println!("{name}");
}

fn first(result: Result<(), u8>) -> Result<u8, u8> {
    () = result?;
    Ok(1)
}

const fn seven() -> u8 {
    let number;
    ((), number) = ((), 7);
    () = ();
    number
}

fn main() {
    () = say("alone");
    (()) = say("in parentheses");
    let mut number = 0;
    (number, ()) = (1, say("in a tuple"));
    println!("{number}");
    [(), ()] = [say("in an"), say("array")];
    println!("{:?} {:?}", first(Ok(())), first(Err(2)));
    const SEVEN: u8 = seven();
    println!("{SEVEN}");

    #[cfg(value)]
    {
        () = 1;
    }
    #[cfg(compound)]
    {
        () += ();
    }
}
