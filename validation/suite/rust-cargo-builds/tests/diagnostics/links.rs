//! Mistakes in `#[link]` are errors, also when nothing gets linked.
#[cfg(kind)]
#[link(name = "z", kind = "shared")]
unsafe extern "C" {}

#[cfg(nameless)]
#[link(kind = "dylib")]
unsafe extern "C" {}

#[cfg(modifier)]
#[link(name = "z", kind = "dylib", modifiers = "+whole-archive")]
unsafe extern "C" {}
