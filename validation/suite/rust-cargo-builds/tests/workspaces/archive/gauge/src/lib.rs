//! Cargo asks for both libraries at once. It puts them beside each other.
#[unsafe(no_mangle)]
pub extern "C" fn gauge(pressure: f64) -> f64 {
    scale::bar(pressure)
}
