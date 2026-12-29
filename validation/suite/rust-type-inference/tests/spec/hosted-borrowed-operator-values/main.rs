//! `&value?`, `&value.await` and `&loop { break value }` borrow the value of
//! an expression with several ends. Each end meets the type that is expected
//! behind the `&` if that type has a size.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn number(value: &i32) -> i32 {
    *value
}

fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn nested(values: &&[i32]) -> usize {
    values.len()
}

fn letters(path: &Path) -> usize {
    path.as_os_str().len()
}

/// `[i32]`, `Path` and `dyn Fn` have no size: the `&` itself coerces.
fn asked(list: Option<Vec<i32>>, path: Option<PathBuf>) -> Option<i32> {
    let sum = total(&list?);
    Some(sum + letters(&path?) as i32)
}

/// `&[i32]` has a size: `&[i32; 2]` becomes one before it is borrowed.
fn sliced(pair: Option<&[i32; 2]>) -> Option<usize> {
    Some(nested(&pair?))
}

async fn waited() -> i32 {
    let sum = total(&async { vec![1, 2, 3] }.await);
    sum + nested(&async { &[7, 8] }.await) as i32
}

fn looped(stop: bool) -> i32 {
    let sum = total(&loop {
        break vec![4, 5];
    });
    let add: &dyn Fn(i32) -> i32 = &'found: {
        if stop {
            break 'found |x| x + 1;
        }
        return sum;
    };
    let word: &str = &loop {
        break String::from("seven");
    };
    add(sum) + word.len() as i32
}

fn finish<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            return value;
        }
    }
}

// `i32` has a size, and a box is none.
#[cfg(question)]
fn boxed(value: Option<Box<i32>>) -> Option<i32> {
    Some(number(&value?))
}

#[cfg(awaited)]
async fn boxed(value: i32) -> i32 {
    number(&async { Box::new(value) }.await)
}

#[cfg(looped)]
fn boxed(value: i32) -> i32 {
    number(&loop {
        break Box::new(value);
    })
}

#[cfg(named)]
fn boxed(value: i32) -> i32 {
    number(&'found: { break 'found Box::new(value) })
}

fn main() {
    println!("{:?}", asked(Some(vec![1, 2]), Some("ab".into())));
    println!("{:?}", sliced(Some(&[1, 2])));
    println!("{}", finish(waited()));
    println!("{}", looped(true));
    // A box itself is behind a reference to it.
    println!("{}", number(&Box::new(6)));
}
