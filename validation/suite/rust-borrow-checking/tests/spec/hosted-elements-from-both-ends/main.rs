// Elements that slice patterns count from the two ends are different ones
// where one of the patterns says that the slice is long enough.

fn add_ends(values: &mut [i32]) -> Option<(&i32, &i32, &mut i32)> {
    if let [first, second, _, ..] = values {
        if let [.., last] = values {
            // (The slice has three elements or more.)
            *last += *first;
            return Some((first, second, last));
        }
    }
    None
}

fn take_second(values: &mut [String]) -> usize {
    let [_, second, _, _, ..] = values else {
        return values.len();
    };
    match values {
        [.., before, last] if before.is_empty() => {
            std::mem::swap(second, last);
        }
        [.., before, _] => std::mem::swap(second, before),
        _ => {}
    }
    second.len()
}

#[cfg(too_short)]
fn too_short(values: &mut [i32]) -> i32 {
    if let [_, second, ..] = values {
        if let [.., last] = values {
            *last = 3;
            return *second;
        }
    }
    0
}

#[cfg(same_element)]
fn same_element(values: &mut [i32]) -> i32 {
    if let [_, _, third, _, ..] = values {
        if let [.., before, _] = values {
            *before = 3;
            return *third;
        }
    }
    0
}

#[cfg(written)]
fn written(values: &mut [i32]) -> i32 {
    if let [_, second, _, ..] = values {
        values[2] = 1;
        return *second;
    }
    0
}

#[cfg(at_the_rest)]
fn at_the_rest(values: &mut [i32]) -> i32 {
    if let [_, second, _, ..] = values {
        if let [_, rest @ ..] = values {
            rest[0] = 1;
            return *second;
        }
    }
    0
}

fn main() {
    println!("{:?}", add_ends(&mut [1, 2, 3, 4]));
    println!("{:?}", add_ends(&mut [1, 2]));
    let mut words: Vec<String> = ["a", "bc", "def", ""].map(String::from).into();
    println!("{} {words:?}", take_second(&mut words));
    println!("{} {words:?}", take_second(&mut words));
}
