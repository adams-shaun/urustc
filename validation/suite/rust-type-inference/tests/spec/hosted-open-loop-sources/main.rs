//! What a `for` loop goes over is an argument of `into_iter`: its type is
//! decided before the loop's body is checked. `concat` belongs to slices of
//! slices and to slices of strings, and the element picks one. The body then
//! sees a `Vec<u32>`, which coerces to a slice as it does after a `let`.

fn total(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn longest(text: &str) -> usize {
    text.split(' ').map(str::len).max().unwrap_or(0)
}

fn pairs(from: u32) -> Vec<Vec<u32>> {
    vec![vec![from, from + 1], vec![from + 2]]
}

fn main() {
    for values in [pairs(1), pairs(10)].concat() {
        let sum = total(&values);
        let mut again = values.clone();
        again.reverse();
        println!("owned: {sum} of {again:?}");
    }
    for values in &[pairs(1), pairs(20)].concat() {
        println!("borrowed: {} of {}", total(values), values.len());
    }
    for values in &mut [pairs(1), pairs(30)].concat() {
        values.push(1);
        println!("changed: {} of {}", total(values), values.len());
    }
    for name in [vec!["one three".to_owned()], vec!["five".to_owned()]].concat() {
        println!("text: {} in {}", longest(&name), name.len());
    }
    for (at, values) in [pairs(1), pairs(40)].concat().iter().enumerate() {
        println!("counted: {at} {}", total(values));
    }
}
