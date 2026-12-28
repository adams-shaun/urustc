use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    size: u32,
}

impl Shape {
    pub fn new(size: u32) -> Shape {
        Shape { size }
    }
}

pub trait Describe {
    fn describe(&self) -> String;
}

impl Describe for Shape {
    fn describe(&self) -> String {
        let module = module_path!().rsplit("::").next().unwrap_or_default();
        format!("{module} of {}", self.size)
    }
}

pub fn count() -> u32 {
    static COUNT: AtomicU32 = AtomicU32::new(1);
    COUNT.fetch_add(1, Ordering::Relaxed)
}
