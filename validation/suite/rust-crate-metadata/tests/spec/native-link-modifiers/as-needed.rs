#![feature(native_link_modifiers_as_needed)]
#[link(name = "candidate", kind = "dylib", modifiers = "+as-needed")]
unsafe extern "C" {}
