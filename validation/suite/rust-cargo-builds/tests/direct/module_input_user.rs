use module_input::{count_words, keep};

#[keep(module_input_file)]
mod module_input_file;

#[keep(inner, other)]
#[path = "."]
mod outer {
    #[path = "module_input_file.rs"]
    pub mod inner;

    #[path = "module_input_file.rs"]
    pub mod other;
}

#[keep(local)]
fn nested() -> &'static str {
    #[path = "module_input_file.rs"]
    mod local;
    local::place()
}

#[count_words]
unsafe mod wild;

fn main() {
    println!("{} {}", module_input_file::place(), nested());
    println!("{} {}", outer::inner::place(), outer::other::place());
    println!("{WILD}");
}

#[cfg(plain)]
unsafe mod plain {}
