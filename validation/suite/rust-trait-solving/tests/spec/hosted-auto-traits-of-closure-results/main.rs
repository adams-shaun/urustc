//! Auto traits of a type with a field for the result of a closure.

use std::iter::Peekable;

/// A callable and its last result.
trait Job {
    type Output;

    fn run(&self, input: u32) -> Self::Output;
}

impl<R, F: Fn(u32) -> R> Job for F {
    type Output = R;

    fn run(&self, input: u32) -> R {
        self(input)
    }
}

struct Worker<J: Job> {
    job: J,
    last: Option<J::Output>,
}

impl<J: Job> Worker<J> {
    fn new(job: J) -> Self {
        Worker { job, last: None }
    }

    fn step(&mut self, input: u32) {
        self.last = Some(self.job.run(input));
    }
}

fn is_send<T: Send>(value: T) -> T {
    value
}

/// Implemented for what may be sent to another thread.
trait Transfer {
    fn describe(&self) -> &'static str;
}

impl<T: Send> Transfer for T {
    fn describe(&self) -> &'static str {
        "may be sent"
    }
}

/// `Peekable` keeps an item, which is the closure's result.
fn doubled(values: &[u32]) -> impl Iterator<Item = u32> + Send + Sync + Unpin {
    values.iter().map(|x| x * 2).peekable()
}

fn evens(values: Vec<u32>) -> Box<dyn Iterator<Item = String> + Send> {
    let texts = values.into_iter().map(|x| format!("<{x}>"));
    Box::new(texts.peekable())
}

fn first<I: Iterator<Item: Copy>>(iter: &mut Peekable<I>) -> Option<I::Item> {
    iter.peek().copied()
}

fn main() {
    let offset = 5;
    // The check comes before the closure's result is known.
    let mut worker = is_send(Worker::new(move |x| x + offset));
    worker.step(2);
    println!("{:?} {}", worker.last, worker.describe());

    let mut lengths = is_send(["a", "bcd"].iter().map(|x| x.len()).peekable());
    println!("{:?} {}", first(&mut lengths), lengths.count());
    println!("{:?}", doubled(&[1, 2, 3]).collect::<Vec<_>>());
    println!("{:?}", evens(vec![4, 6]).collect::<Vec<_>>());

    // The closure may be sent, but not its result.
    #[cfg(SHARED)]
    is_send(Worker::new(|x| std::rc::Rc::new(x))).step(1);
    #[cfg(OBJECT)]
    let _: Box<dyn Iterator<Item = std::rc::Rc<u32>> + Send> = Box::new(
        [1].into_iter()
            .map(std::rc::Rc::new)
            .map(|x| x.clone())
            .peekable(),
    );
}
