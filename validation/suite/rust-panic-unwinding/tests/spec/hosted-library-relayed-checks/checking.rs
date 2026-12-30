//! Generic functions that check their arguments and then pass all of them,
//! unchanged, to one unchecked function. An index into a slice panics where
//! it is out of bounds, also when the element is not used.

pub trait Exchange {
    fn exchange(&mut self, a: usize, b: usize);
    fn first_of(&mut self, from: usize) -> usize;
    /// # Safety
    /// Both must be in bounds.
    unsafe fn exchange_unchecked(&mut self, a: usize, b: usize);
    /// # Safety
    /// `from` must be in bounds.
    unsafe fn first_unchecked(&mut self, from: usize) -> usize;
}

impl<T> Exchange for [T] {
    #[inline]
    fn exchange(&mut self, a: usize, b: usize) {
        let _ = &self[a];
        let _ = &self[b];
        // SAFETY: both were checked above.
        unsafe { self.exchange_unchecked(a, b) }
    }

    #[inline]
    #[track_caller]
    fn first_of(&mut self, from: usize) -> usize {
        let _ = &self[from..];
        // SAFETY: the range was checked above.
        unsafe { self.first_unchecked(from) }
    }

    unsafe fn exchange_unchecked(&mut self, a: usize, b: usize) {
        let items = self.as_mut_ptr();
        // SAFETY: the caller has both in bounds.
        unsafe { std::ptr::swap(items.add(a), items.add(b)) }
    }

    unsafe fn first_unchecked(&mut self, from: usize) -> usize {
        self.len() - from
    }
}

/// One element of a row, checked before `cell_unchecked` takes it.
#[inline]
pub fn cell<T: Copy, const N: usize>(rows: &[[T; N]], row: usize, column: usize) -> T {
    let _ = &rows[row][column];
    // SAFETY: both were checked above.
    unsafe { cell_unchecked(rows, row, column) }
}

unsafe fn cell_unchecked<T: Copy, const N: usize>(
    rows: &[[T; N]],
    row: usize,
    column: usize,
) -> T {
    // SAFETY: the caller has both in bounds.
    unsafe { *rows.as_ptr().add(row).cast::<T>().add(column) }
}

/// Checks nothing itself: `cell` does.
#[inline]
pub fn passed_on<T: Copy, const N: usize>(rows: &[[T; N]], row: usize, column: usize) -> T {
    cell(rows, row, column)
}
