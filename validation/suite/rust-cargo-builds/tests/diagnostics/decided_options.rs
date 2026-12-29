//! `--cfg` may add to what the compiler decides, but only if the crate allows
//! it: it takes nothing away.
#![cfg_attr(allowed, allow(explicit_builtin_cfgs_in_flags))]

#[cfg(all(unix, target_os = "linux", target_os = "none", debug_assertions))]
pub fn value() -> u8 {
    1
}

pub fn double() -> u8 {
    2 * value()
}
