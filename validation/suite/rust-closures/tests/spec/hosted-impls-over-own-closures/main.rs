// The header of an impl may ask for a projection from a type that holds a
// closure. In the function that writes the closure, its result is known.
trait Step {
    type Output;
    fn run(self) -> Self::Output;
}

trait TryStep: Step<Output = Result<Self::Ok, Self::Error>> {
    type Ok;
    type Error;
}

impl<S: Step<Output = Result<T, E>>, T, E> TryStep for S {
    type Ok = T;
    type Error = E;
}

struct Ready<T>(T);

impl<T> Step for Ready<T> {
    type Output = T;
    fn run(self) -> T {
        self.0
    }
}

struct Then<S, F>(S, F);

impl<S, F, N> Step for Then<S, F>
where
    S: TryStep,
    F: FnOnce(S::Ok) -> N,
    N: TryStep<Error = S::Error>,
{
    type Output = Result<N::Ok, N::Error>;
    fn run(self) -> Self::Output {
        let value = self.0.run()?;
        (self.1)(value).run()
    }
}

fn then<S, F, N>(step: S, next: F) -> Then<S, F>
where
    S: TryStep,
    F: FnOnce(S::Ok) -> N,
    N: TryStep<Error = S::Error>,
{
    Then(step, next)
}

fn finish<S: TryStep>(step: S) -> Result<S::Ok, S::Error> {
    step.run()
}

fn chain<S, E>(first: S, offset: usize) -> Result<usize, E>
where
    S: TryStep<Ok = String, Error = E>,
{
    #[cfg(not(other_error))]
    let second = then(first, move |text| Ready(Ok(text.len() + offset)));
    #[cfg(other_error)]
    let second = then(first, move |text| {
        Ready(Err::<usize, bool>(text.is_empty()))
    });
    finish(then(second, |length| Ready(Ok(length * 2))))
}

fn main() {
    let good: Result<String, &str> = Ok("four".to_owned());
    println!("{:?}", chain(Ready(good), 1));
    println!("{:?}", chain(Ready(Err("no text")), 1));
}
