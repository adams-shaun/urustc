pub const ONE: usize = crate::numbers::square(1);

pub struct Sized<const N: usize>;

impl Sized<{ crate::shapes::same(ONE) }> {
    pub fn size(&self) -> usize {
        10 + ONE
    }
}

pub const fn second(n: usize) -> usize {
    let few = [1u16, 2, 3];
    let place = few.as_ptr();
    #[cfg(EXPIRED)]
    let place = {
        let gone = [1u16, 2, 3];
        gone.as_ptr()
    };
    unsafe { *place.byte_add(2) as usize + n - 2 }
}
