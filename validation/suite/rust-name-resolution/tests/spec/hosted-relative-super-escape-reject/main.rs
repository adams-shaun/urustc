mod outer {
    pub mod inner {
        use super::super::super as nope;

        pub fn bad() {
            let _ = nope::main;
        }
    }
}

fn main() {
    outer::inner::bad();
}
