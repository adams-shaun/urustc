// `M: for<'a> Service<Stream<'a>>` holds for a value that a struct literal, a
// tuple constructor or a unit variant makes, before its lifetime is known.
trait Service<R> {
    type Response;
    type Future: Iterator<Item = Self::Response>;
    fn call(&mut self, request: R) -> Self::Future;
}

struct Stream<'a> {
    io: &'a str,
}

struct Raw<'a>(&'a str);

enum Event<'a> {
    Idle,
    Data(&'a str),
}

fn by_literal<M, S>(service: &mut M, io: String) -> S
where
    M: for<'a> Service<Stream<'a>, Response = S>,
    S: Clone,
{
    service.call(Stream { io: &io }).next().unwrap().clone()
}

fn by_constructor<M, S>(service: &mut M, io: String) -> S
where
    M: for<'a> Service<Raw<'a>, Response = S>,
    S: Clone,
{
    service.call(Raw(&io)).next().unwrap().clone()
}

fn by_variant<M, S>(service: &mut M, io: String) -> Vec<S>
where
    M: for<'a> Service<Event<'a>, Response = S>,
    S: Clone,
{
    let idle: Option<S> = service.call(Event::Idle).next();
    let data = service.call(Event::Data(&io)).next();
    idle.into_iter().chain(data).collect()
}

#[cfg(other_service)]
fn by_another<M, S>(service: &mut M, io: String) -> S
where
    M: Service<Stream<'static>, Response = S>,
    S: Clone,
{
    service.call(Stream { io: &io }).next().unwrap().clone()
}

struct Length(usize);

impl Service<Stream<'_>> for Length {
    type Response = usize;
    type Future = std::option::IntoIter<usize>;
    fn call(&mut self, request: Stream<'_>) -> Self::Future {
        self.0 += request.io.len();
        Some(self.0).into_iter()
    }
}

impl Service<Raw<'_>> for Length {
    type Response = usize;
    type Future = std::option::IntoIter<usize>;
    fn call(&mut self, request: Raw<'_>) -> Self::Future {
        self.0 += request.0.len();
        Some(self.0).into_iter()
    }
}

impl Service<Event<'_>> for Length {
    type Response = usize;
    type Future = std::option::IntoIter<usize>;
    fn call(&mut self, request: Event<'_>) -> Self::Future {
        if let Event::Data(text) = request {
            self.0 += text.len();
        }
        Some(self.0).into_iter()
    }
}

fn main() {
    let mut length = Length(0);
    let first = by_literal(&mut length, "stream".to_owned());
    let second = by_constructor(&mut length, "raw".to_owned());
    println!("{first} {second}");
    println!("{:?}", by_variant(&mut length, "data".to_owned()));
}
