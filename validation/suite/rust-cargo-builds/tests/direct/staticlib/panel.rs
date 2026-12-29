#[unsafe(no_mangle)]
pub static panel_reading: &i32 = unsafe { &(*&raw const meter::meter_readings)[1] };

#[unsafe(no_mangle)]
pub extern "C" fn panel_check(n: i32) -> i32 {
    meter::check()(n) + 10 * meter::calls()
}

#[unsafe(no_mangle)]
pub extern "C" fn panel_read(more: i32) -> i32 {
    meter::read(more)
}

#[unsafe(no_mangle)]
pub extern "C" fn panel_is_check(check: extern "C" fn(i32) -> i32) -> i32 {
    i32::from(check as usize == meter::check() as usize)
}
