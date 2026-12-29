// A second read of a value, a shared static and the result of `main` use
// implementations that nobody names. Their clauses are held against the
// lifetimes too: `for<'a> &'a u8: Kept` fails where `Kept` is implemented for
// `&'static u8` alone.

use std::process::{ExitCode, Termination};

trait Kept {}
impl Kept for &'static u8 {}

trait Read {}
impl Read for &u8 {}

// Copies.
struct Ticket<T>(T);

impl<T: Copy> Copy for Ticket<T> where T: Kept {}
impl<T: Copy> Clone for Ticket<T> {
    fn clone(&self) -> Self {
        Ticket(self.0)
    }
}

struct Handle(u8);

impl Copy for Handle where for<'a> &'a u8: Read {}
impl Clone for Handle {
    fn clone(&self) -> Self {
        *self
    }
}

fn twice(ticket: Ticket<&'static u8>, handle: Handle) -> u8 {
    let (first, second) = (ticket, ticket);
    let (third, fourth) = (handle, handle);
    first.0 + second.0 + third.0 + fourth.0
}

#[cfg(a_shorter_copy)]
fn wrong(ticket: Ticket<&u8>) -> u8 {
    let (first, second) = (ticket, ticket);
    first.0 + second.0
}

#[cfg(a_copy)]
mod wrong {
    use super::Kept;

    struct Once(u8);
    impl Copy for Once where for<'a> &'a u8: Kept {}
    impl Clone for Once {
        fn clone(&self) -> Self {
            Once(self.0)
        }
    }

    fn twice(once: Once) -> u8 {
        let (first, second) = (once, once);
        first.0 + second.0
    }
}

// Statics.
struct Shared(*const u8);

unsafe impl Sync for Shared where for<'a> &'a u8: Read {}

static SHARED: Shared = Shared(&7);
static PAIR: (u8, Option<Shared>) = (1, Some(Shared(&8)));

#[cfg(any(a_static, a_nested_static))]
struct Alone(*const u8);

#[cfg(any(a_static, a_nested_static))]
unsafe impl Sync for Alone where for<'a> &'a u8: Kept {}

#[cfg(a_static)]
static ALONE: Alone = Alone(&7);

#[cfg(a_nested_static)]
static ALONE: (u8, Option<Alone>) = (1, Some(Alone(&8)));

// The result of `main`.
struct Done;

#[cfg(not(a_result))]
impl Termination for Done
where
    for<'a> &'a u8: Read,
{
    fn report(self) -> ExitCode {
        println!("done");
        ExitCode::SUCCESS
    }
}

#[cfg(a_result)]
impl Termination for Done
where
    for<'a> &'a u8: Kept,
{
    fn report(self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

fn main() -> Result<Done, String> {
    println!("{}", twice(Ticket(&3), Handle(4)));
    println!(
        "{} {}",
        SHARED.0.is_null(),
        PAIR.1.as_ref().unwrap().0.is_null()
    );
    Ok(Done)
}
