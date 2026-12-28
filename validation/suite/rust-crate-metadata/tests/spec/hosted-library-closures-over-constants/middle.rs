// A library between them, whose own functions pass the closures on.

pub fn marked() -> impl Fn(&str) -> String {
    steps::exclaimed()
}

#[inline]
pub fn added(value: Option<u32>) -> Option<u32> {
    steps::larger::<5>(value)
}
