//! `let (A(x) | B(x)) = value` needs its parentheses. A closure captures what
//! the pattern in them takes.

enum Camera {
    Still { zoom: u32 },
    Moving { speed: u32 },
}

fn faster(camera: &mut Camera) -> u32 {
    #[cfg(not(immutable))]
    let mut step = || {
        let (Camera::Still { zoom: value } | Camera::Moving { speed: value }) = camera;
        *value += 1;
        *value
    };
    #[cfg(immutable)]
    let step = || {
        let (Camera::Still { zoom: value } | Camera::Moving { speed: value }) = camera;
        *value += 1;
        *value
    };
    step() + step()
}

#[allow(unused_parens)]
fn first(pair: (String, String)) -> usize {
    let take = || {
        let ((name, _)) = pair;
        name.len()
    };
    #[cfg(again)]
    println!("{}", take());
    let length = take();
    #[cfg(held)]
    println!("{}", pair.0);
    // The closure moved the first field alone.
    length + pair.1.len()
}

#[allow(unused_parens)]
fn look(name: Option<String>) -> usize {
    let length = || match &name {
        (Some(text)) => text.len(),
        (None) => 0,
    };
    length() + length() + name.as_ref().map_or(0, String::len)
}

fn main() {
    println!("{}", faster(&mut Camera::Still { zoom: 1 }));
    println!("{}", faster(&mut Camera::Moving { speed: 4 }));
    println!("{}", first((String::from("ab"), String::from("c"))));
    println!("{}", look(Some(String::from("abc"))));
}
