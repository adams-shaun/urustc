//! How many objects of `libenrol.a` are in the program?
#[unsafe(no_mangle)]
static mut enrolled: i32 = 0;

#[cfg(whole)]
#[link(name = "enrol", kind = "static", modifiers = "+whole-archive,-bundle")]
unsafe extern "C" {}

#[cfg(needed)]
#[link(name = "enrol", kind = "static", modifiers = "-whole-archive")]
unsafe extern "C" {}

#[cfg(exact)]
#[link(
    name = "libenrol.a",
    kind = "static",
    modifiers = "+verbatim,+whole-archive"
)]
unsafe extern "C" {}

fn main() {
    println!("{}", unsafe { enrolled });
}
