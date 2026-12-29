// The type that a trait's method returns can depend on a parameter that only a
// clause of the implementation determines: `U` below is what `F` returns.

trait Source {
    fn items(self) -> impl Iterator<Item = u8>;
    async fn count(self, limit: &usize) -> usize;
}

struct Made<F>(F);

impl<U, F> Source for Made<F>
where
    U: IntoIterator<Item = u8>,
    F: FnOnce() -> U,
{
    fn items(self) -> impl Iterator<Item = u8> {
        (self.0)().into_iter().map(|item| item + 1)
    }
    async fn count(self, limit: &usize) -> usize {
        (self.0)().into_iter().count().min(*limit)
    }
}

struct Both<S, F>(S, F);

impl<S, T, F> Source for Both<S, F>
where
    S: Source,
    T: Source,
    F: FnOnce() -> T,
{
    fn items(self) -> impl Iterator<Item = u8> {
        self.0.items().chain((self.1)().items())
    }
    async fn count(self, limit: &usize) -> usize {
        self.0.count(limit).await + (self.1)().count(limit).await
    }
}

fn run<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

#[cfg(wrong_item)]
fn wrong_item() -> Vec<u8> {
    Made(|| vec![1u16]).items().collect()
}

#[cfg(not_a_source)]
fn not_a_source() -> Vec<u8> {
    Both(Made(|| [1]), || 2u8).items().collect()
}

fn main() {
    let sum: u8 = Made(|| vec![1, 2]).items().sum();
    let both = || Both(Made(|| [1, 2, 3]), || Made(|| Some(7)));
    let items: Vec<u8> = both().items().collect();
    let count = run(async {
        let limit = 2;
        both().count(&limit).await
    });
    println!("{sum} {items:?} {count}");
}
