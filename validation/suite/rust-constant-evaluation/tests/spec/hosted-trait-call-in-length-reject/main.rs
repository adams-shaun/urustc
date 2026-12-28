//! A trait's method is not `const`: a length cannot call it, wherever the
//! length is written.

trait Size {
    fn size(&self) -> usize;
}

impl Size for u8 {
    fn size(&self) -> usize {
        3
    }
}

struct Row<T = [u8; 1u8.size()]>(T);

fn main() {
    let _row: Row = Row([0; 3]);
}
