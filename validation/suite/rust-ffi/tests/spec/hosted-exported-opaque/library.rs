#![allow(improper_ctypes_definitions)]

use std::fmt::Display;

#[unsafe(no_mangle)]
pub fn adder(step: u32) -> impl Fn(u32) -> u32 {
    move |value| value + step
}

#[unsafe(no_mangle)]
pub extern "C" fn widened(value: u16) -> impl Copy + Into<u64> {
    value + 1
}

pub struct Label(pub &'static str);

impl Label {
    #[unsafe(export_name = "label_parts")]
    pub fn parts(&self) -> impl Iterator<Item = impl Display + use<>> + use<> {
        self.0.split('-')
    }
}
