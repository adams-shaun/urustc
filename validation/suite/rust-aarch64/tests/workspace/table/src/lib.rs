#![no_std]

include!(concat!(env!("OUT_DIR"), "/squares.rs"));

pub const TARGET: &str = env!("TARGET");

pub fn squares() -> &'static [u32] {
    &SQUARES
}

pub fn square(number: usize) -> u32 {
    *SQUARES.get(number).expect("out of range")
}

/// A sensor that no computer of this test has. The program uses neither
/// function, so that the linker leaves them out with the symbols they need.
pub mod sensor {
    unsafe extern "C" {
        fn table_sensor_power(on: bool);
        fn table_sensor_read(channel: u32) -> u32;
    }

    /// Turns the sensor off, also when a panic leaves the function.
    struct Powered;

    impl Drop for Powered {
        fn drop(&mut self) {
            unsafe { table_sensor_power(false) }
        }
    }

    pub fn measure(channel: u32) -> u32 {
        let _powered = Powered;
        unsafe { table_sensor_read(channel) + super::square(channel as usize) }
    }

    pub fn measure_all() -> u32 {
        let _powered = Powered;
        (0..4).map(measure).sum()
    }
}
