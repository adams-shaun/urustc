#![cfg_attr(not(stable), feature(cfg_target_compact, cfg_version))]

// `target(..)` is `all(..)` whose options lack their `target_`.
#[cfg(target(family = "unix", pointer_width = "64"))]
const WORD: &str = "unix, 64 bits";
#[cfg(target(family = "unix", pointer_width = "32"))]
const WORD: &str = "unix, 32 bits";
#[cfg(target(family = "wasm"))]
const WORD: &str = "wasm";

#[cfg(version("1.101"))]
const NEW: bool = true;
#[cfg(not(version("1.101.0")))]
const NEW: bool = false;

macro_rules! only {
    ($option:meta, $value:literal, $name:ident) => {
        #[cfg(any(target($option), target(os = $value)))]
        const $name: bool = true;
        #[cfg(not(any(target($option), target(os = $value))))]
        const $name: bool = false;
    };
}

only!(os = "none", "none", BARE);
only!(endian = "little", "none", LITTLE);

#[cfg(name)]
#[cfg(target(os))]
const REJECTED: () = ();

#[cfg(nested)]
#[cfg(target(not(os = "linux")))]
const REJECTED: () = ();

#[cfg(number)]
#[cfg(target(pointer_width = 64))]
const REJECTED: () = ();

#[cfg(version)]
#[cfg(version("1.50", "1.60"))]
const REJECTED: () = ();

fn main() {
    let known = ["unix, 64 bits", "unix, 32 bits", "wasm"];
    println!("{} {NEW} {BARE} {LITTLE}", known.contains(&WORD));
    println!("{} {}", cfg!(target()), cfg!(target(os = "none",)));
    println!("{} {}", cfg!(version("1.0")), cfg!(version("2.0")));
}
