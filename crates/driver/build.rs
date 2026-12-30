//! Reviewed scaffold: capture host configuration only, never compiler inputs.
#[path = "build_support/host_configuration.rs"]
mod host_configuration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The Rust compiler has no use for a C++ compiler's settings, and the
    // machine need not have one.
    match std::env::var_os("CARGO_FEATURE_CPP") {
        Some(_) => host_configuration::capture(),
        None => Ok(()),
    }
}
