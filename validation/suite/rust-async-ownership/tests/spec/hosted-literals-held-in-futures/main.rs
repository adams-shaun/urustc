// A future holds `Request { bytes: &bytes, .. }` across `.await`, and the
// clauses about `Request<'_>` answer for a value that a struct literal made.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Request<'a> {
    bytes: &'a [u8],
    origin: *const u8,
}

#[cfg(not(not_send))]
unsafe impl Send for Request<'_> {}

trait Service<R> {
    type Output;
    type Call: Future<Output = Self::Output>;
    fn call(&mut self, request: R) -> Self::Call;
}

async fn pause() {}

fn sent<F: Future + Send>(future: F) -> F {
    future
}

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn held(bytes: Vec<u8>) -> impl Future<Output = usize> + Send {
    sent(async move {
        let request = Request {
            bytes: &bytes,
            origin: bytes.as_ptr(),
        };
        pause().await;
        request.bytes.len() + usize::from(request.origin.is_null())
    })
}

#[cfg(not(any(not_every_lifetime, of_another)))]
fn served<M, T>(mut service: M, bytes: Vec<u8>) -> impl Future<Output = T> + Send
where
    M: for<'a> Service<Request<'a>, Output = T> + Send,
    for<'a> <M as Service<Request<'a>>>::Call: Send,
    T: Send,
{
    sent(async move {
        let call = service.call(Request {
            bytes: &bytes,
            origin: bytes.as_ptr(),
        });
        pause().await;
        call.await
    })
}

#[cfg(not_every_lifetime)]
fn served<M, T>(mut service: M, bytes: Vec<u8>) -> impl Future<Output = T> + Send
where
    M: for<'a> Service<Request<'a>, Output = T> + Send,
    T: Send,
{
    sent(async move {
        let call = service.call(Request {
            bytes: &bytes,
            origin: bytes.as_ptr(),
        });
        pause().await;
        call.await
    })
}

#[cfg(of_another)]
fn served<M, T>(mut service: M, bytes: Vec<u8>) -> impl Future<Output = T> + Send
where
    M: for<'a> Service<Request<'a>, Output = T> + Service<Vec<u8>, Output = T> + Send,
    <M as Service<Vec<u8>>>::Call: Send,
    T: Send,
{
    sent(async move {
        let call = service.call(Request {
            bytes: &bytes,
            origin: bytes.as_ptr(),
        });
        pause().await;
        call.await
    })
}

struct Sum;

impl Service<Request<'_>> for Sum {
    type Output = u32;
    type Call = std::future::Ready<u32>;
    fn call(&mut self, request: Request<'_>) -> Self::Call {
        std::future::ready(request.bytes.iter().map(|&b| u32::from(b)).sum())
    }
}

#[cfg(of_another)]
impl Service<Vec<u8>> for Sum {
    type Output = u32;
    type Call = std::future::Ready<u32>;
    fn call(&mut self, request: Vec<u8>) -> Self::Call {
        std::future::ready(request.len() as u32)
    }
}

fn main() {
    println!("{}", run(held(vec![1, 2, 3])));
    println!("{}", run(served(Sum, vec![4, 5, 6])));
}
