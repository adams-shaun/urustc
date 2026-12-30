use std::path::Path;
use std::process::Command;

/// The constants of a program are the same on every computer that compiles it,
/// also if that has another `long double`.
#[test]
fn constants_do_not_depend_on_the_host() {
    let lesson = Path::new("../../validation/suite/constant-evaluation/tests/general");
    for name in [
        "200-integer-to-float-rounds-once",
        "200-long-double-constants-have-64-bits",
        "200-smallest-floating-constants",
    ] {
        let source = lesson.join(name).with_extension("t");
        let lowir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let result = Command::new(env!("CARGO_BIN_EXE_cppgm"))
            .args(["--emit-lowir", "--target=x86_64-linux-gnu", "-O0", "-o"])
            .args([&lowir, &source])
            .output()
            .expect("run the compiler");
        let errors = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{errors}");
        let read = |path| std::fs::read_to_string(path).expect("read LowIR");
        let expected = read(lesson.join(name).with_extension("ref"));
        assert_eq!(read(lowir), expected, "{name}");
    }
}
