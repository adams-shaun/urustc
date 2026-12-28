// A macro in place of an expression may leave a `;` after it. The crate that
// wrote the macro is asked to remove it: this one is only warned about the
// macros of others.
#![deny(unfulfilled_lint_expectations)]

use macros::{statement, through};

#[allow(semicolon_in_expressions_from_macros)]
fn own() -> u32 {
    macro_rules! two {
        () => {
            2;
        };
    }
    let value = two!();
    value
}

// It is the macro that counts, not where the `;` was written.
#[expect(semicolon_in_expressions_from_non_local_macros)]
fn passed_on() -> u32 {
    let value = through!(3;);
    value
}

fn main() {
    #[cfg_attr(another_crate, deny(semicolon_in_expressions_from_non_local_macros))]
    #[cfg_attr(not(another_crate), allow(semicolon_in_expressions_from_non_local_macros))]
    let value = statement!(1);
    // A statement ends with a `;` anyway.
    statement!(value);

    // A macro belongs to the crate that it is declared in, whatever declares it.
    #[cfg(this_crate)]
    {
        macros::declare!(four);
        let _ = four!();
    }
    #[cfg(this_crate_passes_on)]
    {
        macro_rules! pass {
            ($($token:tt)*) => { $($token)* };
        }
        let _ = pass!(5;);
    }
    println!("{value} {} {}", own(), passed_on());
}
