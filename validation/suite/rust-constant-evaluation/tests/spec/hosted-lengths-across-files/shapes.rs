pub fn length(of: &[u8; crate::tables::second(3)]) -> usize {
    of.len()
}

pub trait Table {
    type Row: Default + AsRef<[u8]>;
}

impl Table for u8 {
    type Row = [u8; crate::numbers::square(3)];
}

pub const fn same(n: usize) -> usize {
    let place = &n as *const usize;
    unsafe { *place }
}
