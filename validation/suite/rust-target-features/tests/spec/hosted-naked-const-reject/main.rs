// The evaluator of constants runs no assembly.
#[unsafe(naked)]
const extern "C" fn nothing() {
    std::arch::naked_asm!("ret")
}

fn main() {
    nothing();
}
