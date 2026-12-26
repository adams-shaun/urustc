//! What the validator says does not depend on how many threads it uses.

use urc_common::compat::byte_string::ByteString;
use urc_common::compat::threads::Threads;
use urc_lowir::lowir_instruction_h::Instruction;
use urc_lowir::lowir_model_h::Opcode;
use urc_lowir::lowir_program_h::{FunctionBody, Program};
use urc_lowir::lowir_text_reader_cpp::read_program_text;
use urc_lowir::lowir_types_h::{Type, TypeKind};
use urc_lowir::lowir_validator_h::{Diagnostic, describe, validate_constructed_program_on_threads};

const FUNCTIONS: usize = 200;

/// Functions that add one to their parameter.
fn program() -> Program {
    let source: String = (0..FUNCTIONS)
        .map(|n| {
            format!(
                "function @f{n}(%v : i32) -> i32 {{\n  block ^entry:\n    \
                 %sum = binary add i32 %v, 1\n    return i32 %sum\n}}\n"
            )
        })
        .collect();
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    let read = read_program_text(&mut program, &text, &name, &mut error);
    let error = String::from_utf8_lossy(error.as_bytes());
    assert!(matches!(read, Ok(true)), "{error}");
    program
}

fn body(program: &mut Program, function: usize) -> &mut FunctionBody {
    program.functions[function].body.get_mut().unwrap()
}

fn instruction(program: &mut Program, function: usize, op: Opcode) -> &mut Instruction {
    let instructions = &mut body(program, function).instructions;
    instructions.iter_mut().find(|inst| inst.op == op).unwrap()
}

/// What is wrong with `program`, as each number of threads must say it.
fn wrong(program: &Program) -> Option<String> {
    let mut found = [1, 2, 8, 32].map(|threads| {
        let mut diagnostic = Diagnostic::default();
        let threads = Threads::exactly(threads);
        let valid =
            validate_constructed_program_on_threads(program, &mut diagnostic, true, threads);
        (!valid.unwrap()).then(|| {
            let text = describe(program, &diagnostic).unwrap();
            let text = String::from_utf8_lossy(text.as_bytes()).into_owned();
            format!("{text} at {}", diagnostic.inst)
        })
    });
    let one = found[0].take();
    assert!(
        found[1..].iter().all(|several| *several == one),
        "{one:?} but {found:?}"
    );
    one
}

#[test]
fn a_valid_program_is_valid_on_any_thread() {
    assert_eq!(wrong(&program()), None);
}

#[test]
fn the_first_wrong_function_is_reported() {
    let mut program = program();
    for (function, first) in [(170, 170), (90, 90), (91, 90), (30, 30)] {
        instruction(&mut program, function, Opcode::Return).r#type = Type::scalar(TypeKind::I64);
        let found = wrong(&program).unwrap();
        assert!(
            found.starts_with(&format!(
                "return type does not match function in function @f{first} at "
            )),
            "{found}"
        );
    }
    // How functions are made is checked in all of them before.
    for function in [150, 60] {
        instruction(&mut program, function, Opcode::Binary).sub = u8::MAX;
        let found = wrong(&program).unwrap();
        assert!(
            found.starts_with(&format!(
                "invalid instruction field in function @f{function} at "
            )),
            "{found}"
        );
    }
}
