#![deny(warnings)]
#![allow(unexpected_cfgs)]

trait Counter {
    // Without a body there is nothing to change.
    #[allow(patterns_in_fns_without_body)]
    fn after(mut self, mut steps: u32) -> u32;

    // The body of a provided method may.
    fn twice(mut self) -> u32
    where
        Self: Sized + Copy + std::ops::AddAssign,
    {
        self += self;
        self.after(0)
    }

    #[cfg(parameter)]
    fn parameter(mut steps: u32);

    #[cfg(receiver)]
    fn receiver(mut self);

    #[cfg(other_pattern)]
    #[allow(patterns_in_fns_without_body)]
    fn other((a, b): (u32, u32));

    #[cfg(reference)]
    #[allow(patterns_in_fns_without_body)]
    fn reference(ref steps: u32);
}

#[cfg(foreign)]
unsafe extern "C" {
    #[allow(patterns_in_fns_without_body)]
    fn foreign(mut steps: u32);
}

impl Counter for u32 {
    fn after(mut self, mut steps: u32) -> u32 {
        while steps > 0 {
            self += 1;
            steps -= 1;
        }
        self
    }
}

fn main() {
    println!("{} {}", 3u32.after(4), 5u32.twice());
}
