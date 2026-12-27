//! The optimized C++ driver can borrow a worker without changing its output.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::io::{Write, pipe};
use std::path::Path;
use std::process::Command;

const SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../validation/suite/lowir-optimization/tests/object-roundtrip/600-threaded-functions.cpp"
);

fn compile(path: &Path, args: &[&str], mode: Option<&str>, borrow: bool) -> Vec<u8> {
    // Split the jobserver into two pipes. The compiler can take one token
    // from stdin. Only a worker that took it will return it on stdout.
    let (reader, mut writer) = pipe().unwrap();
    writer.write_all(b"+").unwrap();
    drop(writer);
    let mut command = Command::new(env!("CARGO_BIN_EXE_urc"));
    command.env_remove("URC_THREADS");
    if let Some(value) = mode {
        command.env("URC_THREADS", value);
    }
    let result = command
        .env("CARGO_MAKEFLAGS", "-j --jobserver-auth=0,1")
        .stdin(reader)
        .args(args)
        .arg(SOURCE)
        .arg("-o")
        .arg(path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    let token = if borrow { b"+".as_slice() } else { b"" };
    assert_eq!(result.stdout, token, "{args:?} {mode:?}");
    let bytes = std::fs::read(path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(!bytes.is_empty());
    bytes
}

#[test]
fn cpp_workers_preserve_lowir_and_objects() {
    let path = std::env::temp_dir().join(format!("urc-threads-{}.o", std::process::id()));
    let spare = std::thread::available_parallelism().is_ok_and(|n| n.get() > 1);
    for args in [
        &["-O3", "-S", "-emit-lowir"][..],
        &["-O3", "-c", "-fno-lowir-passes"],
        &["-O3", "-c"],
    ] {
        let serial = compile(&path, args, None, false);
        assert!(
            serial == compile(&path, args, Some("auto"), spare),
            "different output for {args:?}"
        );
    }
    compile(&path, &["-O3", "-c"], Some("4"), false);
    compile(&path, &["-O3", "-c", "-x", "c"], Some("auto"), false);
    compile(&path, &["-O0", "-c"], Some("auto"), false);
}
