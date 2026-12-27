#[unsafe(no_mangle)]
pub fn quote(weight: u32) -> u32 {
    postage::price(weight, true)
}

#[unsafe(no_mangle)]
pub fn quote_all(weights: &[u32]) -> u32 {
    postage::prices(weights)
}

fn main() {
    println!("{} {}", quote(250), quote(20_000));
    println!("{}", quote_all(&[250, 20_000]));
    let price: fn(u32, bool) -> u32 = postage::price;
    println!("{:?}", [false, true].map(|abroad| price(2_001, abroad)));
}
