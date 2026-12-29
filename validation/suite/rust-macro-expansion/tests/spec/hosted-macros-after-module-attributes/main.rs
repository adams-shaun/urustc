#![deny(warnings)]
#![allow(unexpected_cfgs)]
#![doc = imported!()]
#![doc = concat!("The ", exported!(), ".")]
#![cfg_attr(of_the_crate, doc = in_crate!())]
#![cfg_attr(through_another, doc = concat!(in_crate!()))]

macro_rules! imported {
    () => {
        "a macro that an import gives has no place in the text"
    };
}
use imported;

#[macro_export]
macro_rules! exported {
    () => {
        "root"
    };
}

#[allow(unused_macros)]
macro_rules! in_crate {
    () => {
        "crate"
    };
}

macro_rules! before {
    () => {
        "outer"
    };
}

// The attributes are read where the module ends: `before` is the inner one.
#[allow(out_of_scope_macro_calls)]
#[doc = before!()]
#[doc = later!()]
mod told {
    #![doc = concat!(later!(), before!())]

    macro_rules! before {
        () => {
            later!()
        };
    }
    macro_rules! make {
        ($name:ident) => {
            macro_rules! $name {
                () => {
                    "inner"
                };
            }
        };
    }
    make!(later);

    pub const TEXT: &str = concat!(before!(), later!());
}

#[expect(out_of_scope_macro_calls)]
#[deprecated = concat!(note!(), "!")]
mod expected {
    macro_rules! note {
        () => {
            "none"
        };
    }

    pub const TEXT: &str = note!();
}

#[doc = before!()]
mod quiet {
    #![cfg_attr(of_a_module, doc = inside!())]

    #[allow(unused_macros)]
    macro_rules! inside {
        () => {
            "inside"
        };
    }

    #[doc = inside!()]
    pub const TEXT: &str = before!();
}

// A function is no module: its attributes come before its body.
#[cfg_attr(on_a_function, doc = kept!())]
fn beside() {
    #[allow(unused_macros)]
    macro_rules! kept {
        () => {
            "kept"
        };
    }
}

fn main() {
    #[cfg_attr(in_a_function, doc = local!())]
    mod nested {
        #[allow(unused_macros)]
        macro_rules! local {
            () => {
                "local"
            };
        }
    }
    beside();
    #[allow(deprecated)]
    let text = expected::TEXT;
    println!("{} {} {}", told::TEXT, quiet::TEXT, text);
}
