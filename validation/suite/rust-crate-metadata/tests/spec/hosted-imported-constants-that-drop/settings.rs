// Constants of types with a destructor. The first two have nothing to drop.
use std::cell::Cell;

pub struct Name(pub Option<String>, pub u8);

pub enum Text {
    Static(&'static str),
    Owned(String),
}

pub struct Method {
    pub text: Text,
}

impl Method {
    pub fn name(&self) -> &str {
        match &self.text {
            Text::Static(text) => text,
            Text::Owned(text) => text,
        }
    }
}

pub const NONE: Name = Name(None, 1);
pub const GET: Method = Method {
    text: Text::Static("GET"),
};
pub const EMPTY: Option<Cell<u8>> = None;
pub const FULL: Option<Cell<u8>> = Some(Cell::new(1));
