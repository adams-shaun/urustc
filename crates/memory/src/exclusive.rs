//! A value that only the owner reaches, inside data that threads share.

/// Holds a value that a shared reference gives no way to. So threads may
/// share what contains it, even if they could not share the value.
#[derive(Default)]
pub struct Exclusive<T>(T);

// SAFETY: a shared reference to an `Exclusive` has no operation, not even
// `Clone` or `Debug`, so threads that share one cannot reach its value.
unsafe impl<T> Sync for Exclusive<T> {}

impl<T> Exclusive<T> {
    pub const fn new(value: T) -> Self {
        Exclusive(value)
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Exclusive;
    use std::cell::Cell;

    #[test]
    fn what_holds_one_can_be_shared() {
        struct Table {
            number: u32,
            own: Exclusive<Cell<u32>>,
        }
        let mut table = Table {
            number: 7,
            own: Exclusive::new(Cell::new(1)),
        };
        let table_ref = &table;
        let read = std::thread::scope(|scope| scope.spawn(|| table_ref.number).join().unwrap());
        table.own.get_mut().set(read);
        assert_eq!(table.own.get_mut().get(), 7);
    }
}
