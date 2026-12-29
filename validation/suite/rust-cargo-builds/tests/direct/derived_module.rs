//! Derives that put what they make in a module.
extern crate proc_macro;

use proc_macro::TokenStream;

/// The module names an item beside the derive's, with and without `super`.
#[proc_macro_derive(Doubled)]
pub fn doubled(_: TokenStream) -> TokenStream {
    "mod doubled {
        pub type Unit = super::Unit;
        pub fn give() -> Result { twice(LIMIT) }
        pub fn shadow() -> u8 { let LIMIT = 1; LIMIT }
        #[allow(proc_macro_derive_resolution_fallback)]
        pub fn quiet() -> u8 { LIMIT }
    }"
    .parse()
    .unwrap()
}

/// Its inner module is not beside the item.
#[proc_macro_derive(Nested)]
pub fn nested(_: TokenStream) -> TokenStream {
    "mod nested { pub mod inner { pub fn give() -> u8 { LIMIT } } }".parse().unwrap()
}

#[proc_macro_attribute]
pub fn replaced(_: TokenStream, _: TokenStream) -> TokenStream {
    "mod replaced { pub fn give() -> u8 { LIMIT } }".parse().unwrap()
}
