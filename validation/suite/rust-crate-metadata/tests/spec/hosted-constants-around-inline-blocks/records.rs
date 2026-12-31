// Constants whose initializers hold blocks that are constants of their own.
// `offset_of!` expands to such a block.
use std::mem::offset_of;

#[repr(C)]
pub struct Header {
    pub id: u64,
    pub kind: u16,
    pub flags: u8,
}

#[repr(C)]
pub struct Record {
    pub sum: u32,
    pub header: [u8; 16],
}

pub const FLAGS: usize = offset_of!(Record, header) + offset_of!(Header, flags);
pub const AFTER_KIND: usize = offset_of!(Header, kind) + 2;
pub const HAS_ROOM: bool = offset_of!(Record, header) == 4;
pub const LIMIT: u32 = const { 20 } + 3;
pub const SCALED: u32 = 2 * const { LIMIT + 1 };
pub static PAGES: u32 = const { 7 } + 1;

pub struct Pool;

impl Pool {
    pub const SLOTS: u8 = const { 5 } * 3;
}

/// Compiled in the crate that calls it.
pub fn flags_of<T: AsRef<[u8]>>(record: T) -> Option<u8> {
    record.as_ref().get(FLAGS).copied()
}
