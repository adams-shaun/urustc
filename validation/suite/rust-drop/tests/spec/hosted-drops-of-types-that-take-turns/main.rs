//! A struct can hold a box of itself for another argument, which an
//! associated type names. The arguments repeat after some steps.

trait Layer {
    type Below: Layer;

    fn name(&self) -> String;
}

struct Red<'a>(&'a str);

struct Blue<'a>(&'a str);

impl<'a> Layer for Red<'a> {
    type Below = Blue<'a>;

    fn name(&self) -> String {
        format!("red {}", self.0)
    }
}

impl<'a> Layer for Blue<'a> {
    type Below = Red<'a>;

    fn name(&self) -> String {
        format!("blue {}", self.0)
    }
}

impl Drop for Red<'_> {
    fn drop(&mut self) {
        println!("drop red {}", self.0);
    }
}

impl Drop for Blue<'_> {
    fn drop(&mut self) {
        println!("drop blue {}", self.0);
    }
}

struct Stack<T: Layer> {
    top: T,
    below: Option<Box<Stack<T::Below>>>,
}

impl<T: Layer> Stack<T> {
    fn names(&self) -> String {
        match &self.below {
            Some(below) => match &below.below {
                Some(last) => format!(
                    "{}, {}, {}",
                    self.top.name(),
                    below.top.name(),
                    last.top.name()
                ),
                None => format!("{}, {}", self.top.name(), below.top.name()),
            },
            None => self.top.name(),
        }
    }
}

/// Another box of itself at each step, each for a new argument.
#[cfg(endless)]
struct Endless<T> {
    value: T,
    next: Option<Box<Endless<Vec<T>>>>,
}

#[cfg(endless)]
fn endless(_: Endless<u8>) {}

fn main() {
    let text = String::from("one two three");
    let mut words = text.split(' ');
    let mut next = || words.next().unwrap();
    let bottom = Stack {
        top: Red(next()),
        below: None,
    };
    let middle = Stack {
        top: Blue(next()),
        below: Some(Box::new(bottom)),
    };
    println!("{}", middle.names());
    let mut top = Stack {
        top: Red(next()),
        below: None,
    };
    println!("{}", top.names());
    top.below = Some(Box::new(Stack {
        top: Blue("four"),
        below: None,
    }));
    println!("{}", top.names());
    drop(middle);

    #[cfg(outlived)]
    let late;
    let number = 5.to_string();
    #[cfg(not(outlived))]
    let late;
    late = Stack {
        top: Blue(&number),
        below: Some(Box::new(Stack {
            top: Red("six"),
            below: None,
        })),
    };
    println!("{}", late.names());
}
