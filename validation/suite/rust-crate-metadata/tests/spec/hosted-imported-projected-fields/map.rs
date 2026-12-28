// The types of two fields are projections that name the lifetime.
pub struct Map<T>(pub Vec<T>);

pub trait Borrowed {
    type First;
}

impl<'a, T> Borrowed for &'a Map<T> {
    type First = &'a T;
}

pub struct Entry<'a, T> {
    pub value: <&'a Map<T> as Borrowed>::First,
}

pub struct Pair<'a, T>(pub <&'a Map<T> as Borrowed>::First, pub u8);

pub fn first<T>(map: &Map<T>) -> Entry<'_, T> {
    Entry { value: &map.0[0] }
}
