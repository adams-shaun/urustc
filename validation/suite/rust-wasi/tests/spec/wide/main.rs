// `wide-arithmetic` is stable since Rust 1.101. The instructions for 128-bit
// sums and products are optional: the results are the same without them.
#[target_feature(enable = "wide-arithmetic")]
fn product(left: u64, right: u64) -> u128 {
    u128::from(left) * u128::from(right)
}

#[target_feature(enable = "wide-arithmetic")]
fn difference(left: i128, right: i128) -> (i128, bool) {
    left.overflowing_sub(right)
}

#[cfg(thread_feature)]
#[target_feature(enable = "atomics")]
fn thread() {}

fn main() {
    let words = [0, 1, 0x1_0000_0001, u64::MAX];
    for left in words {
        for right in words {
            print!("{:x} ", product(left, right));
        }
    }
    println!();
    let ends = [i128::MIN, -1, 1 << 64, i128::MAX];
    println!("{:?}", ends.map(|end| difference(end, 1 << 64)));
}
