use super::*;
use crate::lowir_text_reader_cpp::read_program_text;

fn parse(source: &str) -> Program {
    let mut program = Program::new().unwrap();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    let mut error = ByteString::new();
    let read = read_program_text(&mut program, &text, &name, &mut error);
    assert!(
        matches!(read, Ok(true)),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program
}

/// Functions of several sizes that call one another: enough that threads
/// finish them in another order than the program's.
fn program(count: usize) -> String {
    use std::fmt::Write;
    let mut text = String::from("target wasi 1\n\n");
    for k in 0..count {
        let global = format!("global @table.{k} : i32 [storage=readonly] = {}\n", k * k);
        text.push_str(&global);
    }
    for k in 0..count {
        write!(
            text,
            "function @sum.{k}(%from : ptr, %count : i32) -> i32 [binding=internal] {{
  slot $i : i32
  slot $sum : i32
  block ^entry:
    store i32 0, $i
    store i32 0, $sum
    jump ^test
  block ^test:
    %i = load i32 $i
    %more = cmp lt i32 %i, %count
    branch %more, ^step, ^done
  block ^step:
    %at = index i32 %from, %i
    %v0 = load i32 %at
    store i32 0, %at
"
        )
        .unwrap();
        let steps = k % 23;
        for step in 0..steps {
            let factor = step + k + 3;
            writeln!(
                text,
                "    %v{} = binary mul i32 %v{step}, {factor}",
                step + 1
            )
            .unwrap();
        }
        write!(
            text,
            "    %old = load i32 $sum
    %new = binary add i32 %old, %v{steps}
    store i32 %new, $sum
    %next = binary add i32 %i, 1
    store i32 %next, $i
    jump ^test
  block ^done:
    %result = load i32 $sum
    return i32 %result
}}
function @all.{k}(%from : ptr) -> i32 {{
  block ^entry:
    %sum = call i32 @sum.{k}(%from, {})
    %known = load i32 @table.{}
    %n = binary add i32 %sum, %known
    %other = call i32 @all.{}(%from)
    %both = binary xor i32 %n, %other
    return i32 %both
}}
",
            k + 1,
            (k * 7) % count,
            // Chains of calls, and now and then a circle.
            if k % 9 == 0 { (k + 8) % count } else { k - 1 },
        )
        .unwrap();
    }
    text
}

#[test]
fn an_object_is_the_same_whatever_the_number_of_threads() {
    let text = program(96);
    for level in 0..4 {
        let object = |count| compile(parse(&text), level, Threads::exactly(count)).unwrap();
        let one = object(1);
        for count in [2, 8] {
            assert!(object(count) == one, "level {level}, {count} threads");
        }
    }
}

#[test]
fn a_function_without_code_fails_on_every_number_of_threads() {
    let mut text = program(96);
    text.push_str(
        "declare function @strlen(%from : f64) -> i32 [linkage=c]
function @length(%from : f64) -> i32 {
  block ^entry:
    %length = call i32 @strlen(%from)
    return i32 %length
}
",
    );
    let failure = |count| compile(parse(&text), 0, Threads::exactly(count)).err();
    let one = failure(1);
    assert!(
        one.as_ref().is_some_and(|text| text.contains("strlen")),
        "{one:?}"
    );
    for count in [2, 8] {
        assert_eq!(failure(count), one);
    }
}
