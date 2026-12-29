//! `recursion_limit` counts the dereferences that one expression makes by
//! itself, and the levels of a proof.

#![cfg_attr(
    not(any(references, overloaded, field, element, coerced, proof)),
    recursion_limit = "300"
)]
#![cfg_attr(
    any(references, overloaded, field, element, coerced, proof),
    recursion_limit = "8"
)]

use std::ops::Deref;

#[derive(Clone)]
struct Layer<T>(T);

impl<T> Deref for Layer<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

struct Core {
    name: &'static str,
}

impl Core {
    fn name(&self) -> &'static str {
        self.name
    }
}

/// Ten layers around its argument's type.
macro_rules! layers {
    ($t:ty) => {
        Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<$t>>>>>>>>>>
    };
}

type Ten<T> = layers!(T);
type Hundred<T> = Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<T>>>>>>>>>>;

fn copied<T: Clone>(_: &T) -> usize {
    size_of::<T>()
}

fn length(text: &str) -> usize {
    text.len()
}

#[cfg(references)]
fn refused(core: &&&&&&&&&&Core) -> &'static str {
    core.name()
}

#[cfg(overloaded)]
fn refused(core: Ten<Core>) -> &'static str {
    core.name()
}

#[cfg(field)]
fn refused(core: &&&&&&&&&&Core) -> &'static str {
    core.name
}

#[cfg(element)]
fn refused(bytes: &&&&&&&&&&[u8]) -> u8 {
    bytes[0]
}

#[cfg(coerced)]
fn refused(text: &&&&&&&&&&&str) -> usize {
    length(text)
}

#[cfg(proof)]
fn refused(core: Ten<u8>) -> usize {
    copied(&core)
}

fn main() {
    let ten = |core| {
        Layer(Layer(Layer(Layer(Layer(Layer(Layer(Layer(Layer(
            Layer(core),
        )))))))))
    };
    println!("{}", ten(Core { name: "ten" }).name());

    let deep: Option<Hundred<Ten<Ten<Ten<Ten<u8>>>>>> = None;
    println!("{}", copied(&deep));

    let core = Core { name: "references" };
    println!("{}", (&&&&&&&&&&&&core).name());
    println!("{}", length(&&&&&&&&&&&&"references"));
}
