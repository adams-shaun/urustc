fn f<'a, 'b, 'c>(_: &'a &'c u8, both: &'b &'c u8) -> impl Copy + 'a + 'b { *both }
fn take<T>(_: T) {}

fn main() {
    let kept;
    {
        let c = 2;
        kept = f(&&c, &&c);
    }
    take(kept);
}
