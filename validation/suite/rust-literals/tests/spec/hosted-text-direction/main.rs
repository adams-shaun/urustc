#![deny(warnings)]
#![allow(unexpected_cfgs)]
#![cfg_attr(not(in_comment), allow(text_direction_codepoint_in_comment))]
#![cfg_attr(not(in_literal), allow(text_direction_codepoint_in_literal))]
#![cfg_attr(of_the_item, warn(text_direction_codepoint_in_literal))]

// Shown from the ‮right to the‬ left.

/// A documentation comment ⁦counts⁩ as a literal.
fn documented() -> &'static str {
    "a‮b‬c"
}

macro_rules! ignore {
    ($($input:tt)*) => {};
}

// An unused input and code that configuration removes were written too.
ignore!("‮‬" /* ‮‬ */);

#[cfg(any())]
fn removed() -> char {
    '‮'
}

fn main() {
    // Escapes hide nothing, nor do other characters of these blocks.
    let escaped = "a\u{202e}b\u{202c}c";
    println!("{} {}", documented() == escaped, "“–”…‏".chars().count());
}
