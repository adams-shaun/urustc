#![deny(warnings)]
#![allow(unexpected_cfgs)]

macro_rules! table {
    () => {
        include!("table.rs")
    };
}

// The rest of the file is no part of the program.
#[cfg_attr(not(first), allow(incomplete_include))]
const TABLE: [u8; 3] = table!();

#[expect(incomplete_include)]
fn sum() -> u8 {
    include!("table.rs").iter().sum::<u8>() + include!("whole.rs")
}

fn main() {
    #[cfg(again)]
    let _ = include!("table.rs");
    #[cfg(as_a_statement)]
    include!("table.rs");
    #[cfg(unbalanced)]
    #[allow(incomplete_include)]
    let _: u8 = include!("unbalanced.rs");
    #[allow(incomplete_include)]
    let table = include!("table.rs");
    println!("{:?} {} {}", TABLE, sum(), table.len());
}
