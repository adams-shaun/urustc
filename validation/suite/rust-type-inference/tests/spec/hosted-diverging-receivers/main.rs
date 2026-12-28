//! A value that is never made can take any type. A method call on it finds
//! none that says which, so it is a call on `!`.
#![allow(unreachable_code, clippy::diverging_sub_expression)]

fn first(stop: bool) -> String {
    if stop {
        let never = return "stopped".to_owned();
        #[expect(method_call_on_diverging_infer_var)]
        never.to_string();
    }
    "went on".to_owned()
}

fn second(values: &[u8]) -> u8 {
    for &value in values {
        let found = if value > 2 { return value } else { continue };
        #[expect(method_call_on_diverging_infer_var)]
        let _text = found.to_string();
    }
    0
}

/// Its use says what it is before the call.
fn typed(stop: bool) -> usize {
    if stop {
        let text: &str = return 1;
        return text.trim().len();
    }
    2
}

#[cfg(denied)]
#[deny(method_call_on_diverging_infer_var)]
fn denied() {
    let never = panic!("stopped");
    never.clone();
}

fn main() {
    println!("{} {}", first(true), first(false));
    println!("{} {}", second(&[1, 2, 3, 4]), second(&[1]));
    println!("{} {}", typed(true), typed(false));
}
