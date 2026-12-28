// `unsafe(..)` belongs to the attributes that can break the program: here a
// function's name for the linker. Around any other one it is an error.
#[unsafe(no_mangle)]
pub extern "C" fn exported_answer() -> u32 {
    42
}

// The branch that is not taken has no say in it.
#[cfg_attr(any(), unsafe(inline))]
fn configured() -> u32 {
    1
}

#[cfg_attr(lint, unsafe(allow(dead_code)))]
struct Allowed;

#[cfg_attr(derived, unsafe(derive(Clone)))]
struct Derived;

#[cfg_attr(tool, unsafe(rustfmt::skip))]
fn formatted() {}

#[cfg_attr(library, unsafe(link(name = "c")))]
unsafe extern "C" {
    safe fn abs(n: i32) -> i32;
}

fn main() {
    #[cfg_attr(statement, unsafe(allow(unused_variables)))]
    let (_, _) = (Allowed, Derived);
    formatted();
    println!("{} {} {}", exported_answer(), configured(), abs(-3));
}
