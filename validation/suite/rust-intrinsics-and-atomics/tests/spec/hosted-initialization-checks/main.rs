// `zeroed` and `assume_init` check their type when they run. A type
// without values, or one that zeros are never valid for, ends the program
// with a panic that does not unwind and names the type.
use std::mem::{self, MaybeUninit};
use std::num::NonZero;
use std::ptr::NonNull;
use std::sync::mpsc;
use std::{panic, thread};

enum Void {}

#[allow(dead_code)]
#[repr(i32)]
enum Direction {
    Left = 1,
    Right = 2,
}

#[allow(dead_code)]
enum Reply<E> {
    Value(&'static u32),
    Failed(E),
}

#[allow(dead_code)]
struct Entry<T> {
    count: u32,
    value: T,
}

fn zero<T>() {
    mem::forget(unsafe { mem::zeroed::<T>() });
}

fn init<T>() {
    mem::forget(unsafe { MaybeUninit::<T>::zeroed().assume_init() });
}

const CHECKS: [(&str, fn()); 25] = [
    // Without values.
    ("never", zero::<!>),
    ("never, assumed", init::<!>),
    ("empty enum", init::<Void>),
    ("field of it", zero::<Entry<Void>>),
    ("array of it", zero::<[Void; 2]>),
    ("no elements", zero::<[Void; 0]>),
    // Pointers that are never null.
    ("reference", zero::<&u8>),
    ("slice", zero::<Entry<&[u16]>>),
    ("box", zero::<Box<()>>),
    ("function", zero::<fn(u8) -> u8>),
    ("non-null", zero::<NonNull<u8>>),
    ("raw", zero::<*const u8>),
    ("raw slice", zero::<*const [u8]>),
    ("raw object", zero::<*const dyn Send>),
    // Integers and tags.
    ("nonzero", zero::<(u8, NonZero<u64>)>),
    ("bool", zero::<bool>),
    ("char", zero::<char>),
    ("tag", zero::<Direction>),
    ("optional tag", zero::<Result<bool, Direction>>),
    // The one variant with values has no tag.
    ("sole variant", zero::<Reply<Void>>),
    ("two variants", zero::<Reply<u64>>),
    // Zeros are a value: `None`.
    ("option", zero::<Option<&u8>>),
    ("optional box", zero::<Entry<Option<Box<u8>>>>),
    // Not looked into.
    ("elements", zero::<[&u8; 1]>),
    ("union", zero::<MaybeUninit<&u8>>),
];

fn main() {
    // The hook reports the message, and keeps the panic from ending the
    // program.
    let (send, messages) = mpsc::channel();
    let report = send.clone();
    panic::set_hook(Box::new(move |info| {
        report.send(info.payload_as_str().map(String::from)).unwrap();
        loop {
            thread::park();
        }
    }));
    for (name, check) in CHECKS {
        let done = send.clone();
        thread::spawn(move || {
            check();
            done.send(None).unwrap();
        });
        let message = messages.recv().unwrap();
        println!("{name}: {}", message.as_deref().unwrap_or("ok"));
    }
}
