//! A crate that adds a part to a section of the module it is linked into.

#[unsafe(link_section = "notes")]
pub static PART: [u8; 6] = *b"three\n";

#[inline(never)]
pub fn parts() -> usize {
    PART.len()
}
