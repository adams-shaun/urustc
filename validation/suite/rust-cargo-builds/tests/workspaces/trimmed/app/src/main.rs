// The folder of the workspace is in no name that the program prints.
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/included.rs"));

fn main() {
    println!("{} {}", file!(), paths::FILE);
    println!("{INCLUDED} {}", located());
    println!("{}", paths::location(()));
    let missing: Option<u8> = std::env::args().nth(1).map(|_| 1);
    missing.expect("no argument");
}
