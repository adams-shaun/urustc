//! The Rust compiler.

use std::process::ExitCode;

/// The compiler recurses over types, expressions and bodies: its thread
/// has a stack for the nesting the language allows.
#[cfg(not(target_os = "wasi"))]
const STACK: usize = 256 << 20;

#[cfg(any(
    all(target_os = "linux", target_pointer_width = "64"),
    all(target_arch = "wasm32", target_os = "wasi", feature = "wasi-threads")
))]
#[global_allocator]
static ARENA: urc_host::thread_arena::Arena = urc_host::thread_arena::Arena;

/// A WASI command uses the stack that `tools/wasm.sh` links it with. When
/// built with `wasi-threads` (`wasm32-wasip1-threads`), seat the lead thread in
/// `thread_arena` and join persistent worker threads cleanly before `_start`
/// returns.
#[cfg(target_os = "wasi")]
fn main() -> ExitCode {
    struct Shutdown;
    impl Drop for Shutdown {
        fn drop(&mut self) {
            urc_host::threads::shutdown();
        }
    }
    let _shutdown = Shutdown;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(all(target_arch = "wasm32", feature = "wasi-threads"))]
    {
        urc_host::thread_arena::on(|| urc_driver::rust::main(&args))
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "wasi-threads")))]
    {
        urc_driver::rust::main(&args)
    }
}

#[cfg(not(target_os = "wasi"))]
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let compiler = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || compile(&args));
    match compiler.map(std::thread::JoinHandle::join) {
        Ok(Ok(status)) => status,
        // A panic has said what happened.
        Ok(Err(_)) => ExitCode::from(101),
        Err(error) => {
            eprintln!("error: cannot start the compiler's thread: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn compile(args: &[std::ffi::OsString]) -> ExitCode {
    urc_host::thread_arena::on(|| urc_driver::rust::main(args))
}

#[cfg(not(any(
    target_os = "wasi",
    all(target_os = "linux", target_pointer_width = "64")
)))]
fn compile(args: &[std::ffi::OsString]) -> ExitCode {
    urc_driver::rust::main(args)
}
