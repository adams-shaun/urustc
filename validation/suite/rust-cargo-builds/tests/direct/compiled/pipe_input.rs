pub trait Input<'a> {
    type Read;

    fn read(&self, from: &'a str) -> Self::Read;
}
