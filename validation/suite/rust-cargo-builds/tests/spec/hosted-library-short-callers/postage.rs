//! Functions without inline hints. `price` does little besides its calls.

#[inline(never)]
pub fn band(weight: u32) -> u32 {
    weight.div_ceil(100)
}

#[inline(never)]
pub fn handling(weight: u32) -> u32 {
    if weight > 2_000 { 40 } else { 5 }
}

/// Five calls. One that knows `abroad` needs four of them.
pub fn price(weight: u32, abroad: bool) -> u32 {
    let base = band(weight) + handling(weight);
    let doubled = band(base);
    if abroad {
        return base + (doubled ^ handling(doubled));
    }
    base + band(doubled)
}

/// It calls a helper with a closure. A client that copied it would compile
/// that helper too, so this one stays here.
pub fn prices(weights: &[u32]) -> u32 {
    sum(weights, |weight| price(weight, false))
}

pub fn sum(weights: &[u32], each: impl Fn(u32) -> u32) -> u32 {
    let mut total = 0;
    for &weight in weights {
        total += each(weight);
    }
    total
}
