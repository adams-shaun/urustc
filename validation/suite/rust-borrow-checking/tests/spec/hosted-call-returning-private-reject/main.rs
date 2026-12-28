//! Outside `gauge` nobody can tell that a `Seal` has no values: its field
//! is private. The call counts as one that returns.
mod gauge {
    enum Stop {}

    pub struct Seal(Stop);

    pub fn seal() -> Seal {
        panic!("sealed")
    }

    pub fn inside() -> u32 {
        let level: u32;
        seal();
        level
    }
}

fn outside() -> u32 {
    let level: u32;
    gauge::seal();
    level
}

fn main() {
    println!("{}", gauge::inside() + outside());
}
