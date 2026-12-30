//! Constants whose types have destructors. A crate that uses one evaluates it again.

pub struct List {
    pub more: Option<Box<u32>>,
    pub first: u32,
}

impl List {
    pub const EMPTY: List = List::new(0);

    pub const fn new(first: u32) -> List {
        List { more: None, first }
    }
}

macro_rules! lists {
    ($($name:ident $constant:ident $value:expr),*) => {
        $(const $constant: u32 = $value;
        const fn $name() -> List {
            List::new($constant)
        })*

        /// Each field needs a constant that only the body of a function names.
        pub struct Lists {
            $(pub $name: List),*
        }

        impl Lists {
            pub const ALL: Lists = Lists { $($name: $name()),* };

            pub const fn sum(&self) -> u32 {
                0 $(+ self.$name.first)*
            }
        }
    };
}

lists!(
    a A 1, b B 2, c C A + B, d D B + C, e E C + D, f F D + E, g G E + F, h H F + G, i I G + H,
    j J H + I, k K I + J, l L J + K
);
