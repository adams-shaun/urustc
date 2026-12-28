// Rust does not know how to call a function of convention `"custom"`.
#[unsafe(naked)]
unsafe extern "custom" fn double() {
    std::arch::naked_asm!("add rax, rax", "ret")
}

fn main() {
    unsafe { double() }
}
