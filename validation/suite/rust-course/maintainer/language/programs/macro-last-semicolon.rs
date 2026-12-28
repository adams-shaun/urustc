// What a procedural macro makes in place of an expression ends with it, even if
// the invocation wrote the `;`.
//# proc-macro echo
extern crate proc_macro;
#[proc_macro]
pub fn echo(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream { tokens }
//# bin main
#![allow(semicolon_in_expressions_from_macros, semicolon_in_expressions_from_non_local_macros)]
fn main() {
    echo::echo!(println!("a statement"););
    let value = echo::echo!(1;);
    println!("{value}");
}
//# error
//# at main.rs:4:30
