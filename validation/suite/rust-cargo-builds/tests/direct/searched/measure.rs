//! Named by its clients' `extern crate` items alone.

#[macro_export]
macro_rules! feet {
    ($value:expr) => {
        $value * 3
    };
}

pub struct Rod(pub u32);

impl Drop for Rod {
    fn drop(&mut self) {
        println!("{} yards laid down", self.0);
    }
}
