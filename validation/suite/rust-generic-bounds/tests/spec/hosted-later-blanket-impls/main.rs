// The result of `connect` names an associated type that an impl for every
// type gives. That impl stands later in the file.
trait Connect {
    type Service: Call;
    fn connect(self) -> <Self::Service as Call>::Future;
}

trait Call {
    type Future;
    fn call(self) -> Self::Future;
}

struct Once<S>(S);

impl<S> Connect for S {
    type Service = S;
    #[cfg(not(other_future))]
    fn connect(self) -> Once<S> {
        self.call()
    }
    #[cfg(other_future)]
    fn connect(self) -> Once<(S,)> {
        Once((self,))
    }
}

impl<S> Call for S {
    type Future = Once<S>;
    fn call(self) -> Once<S> {
        Once(self)
    }
}

fn main() {
    let Once(name) = "client".connect();
    println!("{name} {}", 7u8.connect().0);
}
