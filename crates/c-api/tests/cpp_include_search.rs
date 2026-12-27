//! A cached search still names the directory where include_next must start.
use std::fs;
use std::process::Command;

#[test]
fn include_next_after_a_probe_and_a_repeated_include() {
    let dir = std::env::temp_dir().join(format!("urc-search-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for name in ["first", "second"] {
        fs::create_dir(dir.join(name)).unwrap();
    }
    fs::write(dir.join("first/choice.h"), "#include_next <choice.h>\n").unwrap();
    fs::write(dir.join("second/choice.h"), "#define PICK 42\n").unwrap();
    fs::write(
        dir.join("probe.cpp"),
        r#"
#if !__has_include(<choice.h>)
#error header missing
#endif
#include <choice.h>
static_assert(PICK == 42, "include_next");
#undef PICK
#include <choice.h>
static_assert(PICK == 42, "repeated include_next");
"#,
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_urc"))
        .current_dir(&dir)
        .args(["-Ifirst", "-Isecond", "-c", "probe.cpp"])
        .output()
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
