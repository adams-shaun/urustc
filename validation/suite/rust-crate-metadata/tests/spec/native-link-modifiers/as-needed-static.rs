#![feature(native_link_modifiers_as_needed)]
#[link(name = "candidate", kind = "static", modifiers = "+as-needed")]
unsafe extern "C" {}
