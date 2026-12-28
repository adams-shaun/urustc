// Public functions whose results or small bodies hold closures of private
// functions with constant parameters.

fn add<const N: u32>(value: Option<u32>) -> Option<u32> {
    value.map(|v| v + N)
}

fn adder<const N: u32>() -> impl Fn(u32) -> u32 {
    move |v| v + N
}

fn ending<const C: char>() -> impl Fn(&str) -> String {
    |text| format!("{text}{C}")
}

fn nested<T: Copy + Into<u32>, const N: u32, const DEEP: bool>(value: Option<T>) -> Option<u32> {
    value.map(|v| Some(v.into()).map_or(0, |v| if DEEP { v + N } else { v }))
}

struct Scale<const N: u32>;

impl<const N: u32> Scale<N> {
    fn by<const M: u32>(&self, value: Option<u32>) -> Option<u32> {
        value.map(|v| v * N + M)
    }
}

trait Times<const N: u32> {
    fn times(&self, value: Option<u32>) -> Option<u32> {
        value.map(|v| v * N)
    }
}

impl Times<2> for () {}

pub fn hidden() -> impl Fn(u32) -> u32 {
    adder::<3>()
}

pub fn exclaimed() -> impl Fn(&str) -> String {
    ending::<'!'>()
}

#[inline]
pub fn next(value: Option<u32>) -> Option<u32> {
    add::<1>(value)
}

#[inline]
pub fn larger<const N: u32>(value: Option<u32>) -> Option<u32> {
    add::<N>(value)
}

#[inline]
pub fn joined(value: Option<u8>) -> Option<u32> {
    nested::<u8, 40, true>(value)
}

#[inline]
pub fn kept(value: Option<u8>) -> Option<u32> {
    nested::<u8, 40, false>(value)
}

#[inline]
pub fn scaled(value: Option<u32>) -> Option<u32> {
    Scale::<10>.by::<2>(value)
}

#[inline]
pub fn doubled(value: Option<u32>) -> Option<u32> {
    ().times(value)
}
