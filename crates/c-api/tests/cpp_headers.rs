//! Check the multi-input path against independent preprocessing and compilation.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::fs;
use std::path::Path;
use std::process::Command;

fn compile(dir: &Path, files: &[&str]) -> Vec<Vec<u8>> {
    let output = Command::new(env!("CARGO_BIN_EXE_urc"))
        .current_dir(dir)
        .args(["-std=gnu++11", "-MD", "-O3", "-c"])
        .arg("-I")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/suite/host-objects/tests/general"
        ))
        .args(files)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut bytes = vec![output.stderr];
    for file in files {
        for ext in ["o", "d"] {
            let path = dir.join(file).with_extension(ext);
            bytes.push(fs::read(&path).unwrap());
            fs::remove_file(path).unwrap();
        }
    }
    bytes
}

#[test]
fn each_client_has_its_own_macros_guards_and_packing() {
    let dir = std::env::temp_dir().join(format!("urc-headers-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation/suite/host-objects/tests/general");
    for (file, ext) in [("a.cpp", "t.1"), ("b.cpp", "t.2")] {
        fs::copy(
            root.join(format!("100-header-clients.{ext}")),
            dir.join(file),
        )
        .unwrap();
    }
    let a = compile(&dir, &["a.cpp"]);
    let b = compile(&dir, &["b.cpp"]);
    assert!(a[0].is_empty() && b[0].is_empty());
    assert_ne!(a[1], b[1]);
    for (first, second, files) in [(&a, &b, ["a.cpp", "b.cpp"]), (&b, &a, ["b.cpp", "a.cpp"])] {
        let batch = compile(&dir, &files);
        assert!(batch[0].is_empty());
        assert_eq!(batch[1..3], first[1..]);
        assert_eq!(batch[3..], second[1..]);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn gnu_spelling_does_not_let_lookahead_mask_an_earlier_error() {
    let dir = std::env::temp_dir().join(format!("urc-first-error-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation/suite/hosted-extensions/tests/compile");
    for file in [
        "500-attribute-prefix-first-error-bad.t",
        "500-template-operator-first-error-bad.t",
    ] {
        let input = fs::read_to_string(root.join(file)).unwrap();
        let prefix = input.trim_end().strip_suffix('@').unwrap();
        let first_error = |ending: &str| {
            fs::write(dir.join("bad.cpp"), format!("{prefix}{ending}\n")).unwrap();
            let output = Command::new(env!("CARGO_BIN_EXE_urc"))
                .current_dir(&dir)
                .args(["-std=gnu++11", "-fsyntax-only", "bad.cpp"])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1));
            String::from_utf8(output.stderr)
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .to_owned()
        };
        let control = first_error(";");
        for ending in ["@", "/*", "\n#error second"] {
            assert_eq!(first_error(ending), control, "{file} with {ending:?}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
