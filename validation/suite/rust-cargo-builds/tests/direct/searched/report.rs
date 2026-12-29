//! A crate that another one needs, whichever folder that is in.
extern crate measure;

pub fn describe(rod: &measure::Rod) -> String {
    format!("{} feet", measure::feet!(rod.0))
}
