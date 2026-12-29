pub fn root_val() -> u32 {
    10
}

mod outer {
    pub fn outer_val() -> u32 {
        20
    }

    pub mod inner {
        use super::super as root;
        use self::super as parent;

        pub fn sum() -> u32 {
            root::root_val() + parent::outer_val()
        }
    }
}

fn main() {
    println!("{} {}", outer::inner::sum(), root_val());
}
