//! Attribute macros over items that have modules in them.

extern crate proc_macro;

use proc_macro::TokenStream;

/// Returns `item`, which must name its module files without their contents.
#[proc_macro_attribute]
pub fn keep(names: TokenStream, item: TokenStream) -> TokenStream {
    let text = item.to_string();
    for name in names.to_string().split(',') {
        let file = format!("mod {};", name.trim());
        assert!(text.contains(&file), "no `{file}` in `{text}`");
    }
    item
}

/// Replaces `unsafe mod name;`, which only a macro can take, by a constant.
#[proc_macro_attribute]
pub fn count_words(_: TokenStream, item: TokenStream) -> TokenStream {
    let words: Vec<String> = item.into_iter().map(|token| token.to_string()).collect();
    let name = words[2].to_uppercase();
    format!("const {name}: &str = {:?};", words.join(" "))
        .parse()
        .unwrap()
}
