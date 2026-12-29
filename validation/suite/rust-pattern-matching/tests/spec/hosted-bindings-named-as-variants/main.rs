#![deny(warnings)]
#![allow(unexpected_cfgs, non_snake_case, unused_variables)]

#[derive(Clone, Copy, Debug, PartialEq)]
enum Light {
    Red,
    Green,
    Level(u8),
}

#[derive(Clone, Copy)]
enum Only {
    One,
}

fn is_red(light: Light) -> bool {
    match light {
        Light::Red => true,
        #[cfg(arm)]
        Green => false,
        #[cfg(not(arm))]
        _ => false,
    }
}

fn others(light: Light) -> usize {
    // Meant as bindings, and `Level` needs its field.
    let ref Red = light;
    let mut Green = *Red;
    if Green == Light::Green {
        Green = Light::Red;
    }
    let Red @ _ = Green;
    let Level = Red;
    // One that a reference makes a borrow.
    match &(light, 1) {
        (Red, one) => usize::from(*Red == Level) + one,
    }
}

#[expect(bindings_with_variant_name)]
fn told(Red: Light) -> Light {
    Red
}

#[cfg(behind_reference)]
fn behind_reference(light: &&Light) {
    match light {
        Red => (),
    }
}

#[cfg(in_tuple)]
fn in_tuple(light: Light) {
    let (Green, _) = (light, 1);
}

#[cfg(parameter)]
fn parameter(Green: Light) {}

#[cfg(only)]
fn only(value: Only) {
    let One = value;
}

#[cfg(external)]
fn external(value: Option<u8>) {
    if let (None, _) = (value, 1) {}
    let Less = 1.cmp(&2);
}

fn main() {
    let _ = Only::One;
    println!("{} {}", is_red(Light::Red), is_red(Light::Level(1)));
    println!("{} {}", others(Light::Green), others(Light::Level(2)));
    println!("{:?}", told(Light::Green));
}
