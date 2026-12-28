//! `#[cfg(..)]` on an operand: an argument, an element or a field that the
//! configuration leaves out is gone before the call is checked. A block or
//! an `if` that a macro ends with keeps its value, whatever was in front.

struct Pair(i32, i32);

impl Pair {
    fn combine(&self, left: i32, right: i32) -> i32 {
        self.0 * left - self.1 * right
    }
}

fn join(left: i32, right: i32) -> i32 {
    left * 10 + right
}

macro_rules! report {
    () => {
        #[cfg(not(absent))]
        if true {
            println!("present");
        }
        #[cfg(absent)]
        {
            println!("absent");
        }
    };
}

macro_rules! leave {
    () => {{
        report!();
        std::process::exit(0)
    }};
}

fn nested() {
    {
        report!();
        println!("after");
    }
}

fn never<T>() -> T {
    leave!();
}

fn main() {
    println!("{}", join(#[cfg(absent)] 1, #[cfg(not(absent))] 2, #[allow(unused)] 3, #[cfg(absent)] 4));
    let pair = Pair(#[cfg(not(absent))] 5, #[cfg(absent)] 1, 6);
    println!("{}", pair.combine(#[cfg(absent)] 9, 2, 1));
    println!("{:?} {:?}", [#[cfg(absent)] 1, 2, 3], (#[cfg(absent)] 1, 2,));
    println!("{:?}", vec![#[cfg(not(absent))] 5, 6]);
    let nothing: [i32; 0] = [#[cfg(absent)] 1];
    println!("{nothing:?}");
    let chosen = {
        #[cfg(not(absent))]
        {
            "yes"
        }
        #[cfg(absent)]
        {
            "no"
        }
    };
    println!("{chosen}");
    nested();
    never::<u8>();
}
