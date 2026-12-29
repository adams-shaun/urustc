// `impl<T: Step> Take<T> for Wrap<T::Out>` meets `impl<T> Take<T> for T` where
// `Wrap<U>: Step<Out = U>` for some `U`. Naming `T` inside `T::Out` keeps no
// type from being its own `T`: what the projection is decides, as far as the
// implementations of `Step` tell. Two methods would answer for one type.

trait Step {
    type Out;
}

struct Wrap<T>(T);

trait Take<T> {
    fn take(&self) -> &'static str;
}

#[cfg(by_parameter)]
mod wrong {
    use super::*;
    impl<T> Step for Wrap<T> {
        type Out = T;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Wrap<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }
}

#[cfg(nested)]
mod wrong {
    use super::*;
    impl<T: Step> Step for Wrap<T> {
        type Out = Wrap<T::Out>;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Wrap<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }
}

#[cfg(one_type)]
mod wrong {
    use super::*;
    impl Step for Wrap<u8> {
        type Out = u8;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Wrap<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }
}

#[cfg(two_types)]
mod wrong {
    use super::*;
    impl Step for Wrap<u8> {
        type Out = u16;
    }
    impl Step for Wrap<u16> {
        type Out = u16;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Wrap<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }
}

#[cfg(default_argument)]
mod wrong {
    use super::*;
    pub struct Pair<T, S = Vec<T>>(T, S);
    impl<T> Step for Pair<T> {
        type Out = T;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Pair<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }
}

// No type is the `Vec` of itself, and `Wrap<u16>` has no `Step`.
#[cfg(not(any(by_parameter, nested, one_type, two_types, default_argument)))]
mod right {
    use super::*;

    impl Step for u32 {
        type Out = char;
    }

    pub mod lists {
        pub trait Step {
            type Out;
        }
        pub struct Wrap<T>(pub T);
        pub trait Take<T> {
            fn take(&self) -> &'static str;
        }
        impl<T> Step for Wrap<T> {
            type Out = Vec<T>;
        }
        impl<T> Take<T> for T {
            fn take(&self) -> &'static str {
                "itself"
            }
        }
        impl<T: Step> Take<T> for Wrap<T::Out> {
            fn take(&self) -> &'static str {
                "a list"
            }
        }
    }

    impl Step for Wrap<u8> {
        type Out = u16;
    }
    impl<T> Take<T> for T {
        fn take(&self) -> &'static str {
            "itself"
        }
    }
    impl<T: Step> Take<T> for Wrap<T::Out> {
        fn take(&self) -> &'static str {
            "stepped"
        }
    }

    pub fn show() {
        println!("{}", Take::<Wrap<char>>::take(&Wrap('c')));
        println!("{}", Take::<u32>::take(&Wrap('c')));
        println!("{}", Take::<Wrap<u8>>::take(&Wrap(1u16)));
        let list = lists::Wrap(vec![1u8]);
        println!("{}", lists::Take::<lists::Wrap<Vec<u8>>>::take(&list));
        println!("{}", lists::Take::<lists::Wrap<u8>>::take(&list));
    }
}

#[cfg(any(by_parameter, nested, one_type, two_types, default_argument))]
mod right {
    pub fn show() {}
}

fn main() {
    right::show();
}
