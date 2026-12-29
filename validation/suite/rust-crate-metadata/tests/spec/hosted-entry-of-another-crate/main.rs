// The entry function of a program may be another crate's. What rustc asks of
// `main` holds for it, too: it has no parameters of any kind and no `where`
// clause, does not learn its caller, and has a result that ends a program.

#[cfg(not(any(generic, sized, clause, tracked, later, asks, lent, text)))]
pub use tool::run as main;

#[cfg(generic)]
pub use tool::generic as main;

#[cfg(sized)]
pub use tool::sized as main;

#[cfg(clause)]
pub use tool::clause as main;

#[cfg(tracked)]
pub use tool::tracked as main;

#[cfg(later)]
pub use tool::later as main;

#[cfg(asks)]
pub use tool::asks as main;

#[cfg(lent)]
pub use tool::lent as main;

#[cfg(text)]
pub use tool::text as main;
