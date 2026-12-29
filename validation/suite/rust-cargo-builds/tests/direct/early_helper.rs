//! A derive that counts its helper attributes.
extern crate proc_macro;

use proc_macro::TokenStream;

#[proc_macro_derive(Notes, attributes(note, aside))]
pub fn notes(item: TokenStream) -> TokenStream {
    let text = item.to_string();
    let count = text.matches("note").count();
    let name = text.split_whitespace().skip_while(|word| *word != "struct");
    let name: String = name.skip(1).take(1).collect();
    let name = name.trim_end_matches(';');
    format!("impl {name} {{ pub const NOTES: usize = {count}; }}").parse().unwrap()
}
