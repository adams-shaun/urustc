pub trait Output<'a> {
    type Sent;

    fn send(&self, to: &'a str) -> Self::Sent;
}
