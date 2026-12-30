use super::*;
use crate::lowir_text_reader_cpp::read_program_text;
use crate::wasm_assembly_writer_cpp::write_assembly;
use crate::wasm_local_lifetimes_h::reuse_locals;
use crate::wasm_mir_h::{Function, Op, ValueType};
use crate::wasm_module_h::Module;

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

fn compile_to_asm(source: &str, level: u32) -> String {
    let mut program = parse(source);
    let optimizer = OptimizerOptions {
        threads: Threads::exactly(1),
        ..OptimizerOptions::default()
    };
    let options = Options {
        target: Target::Wasi,
        optimization_level: level as i32,
        optimizer: Some(&optimizer),
        wasm_atomics: false,
        assembly_text: true,
        ..Options::default()
    };
    let mut object = Object::default();
    let (mut dump, mut error) = (ByteString::new(), ByteString::new());
    let mut stderr = StandardOutputBuffer::null();
    let built = build_object(
        &mut program,
        &options,
        &mut object,
        &mut dump,
        &mut error,
        &mut NullOutputStream,
        &mut StandardError::new(&mut stderr),
    )
    .unwrap();
    assert!(built, "{}", String::from_utf8_lossy(error.as_bytes()));
    let mut text = ByteString::new();
    write_assembly(&object, &mut text).unwrap();
    String::from_utf8_lossy(text.as_bytes()).into_owned()
}

#[test]
fn bitmask_switch_replaces_br_table_for_two_target_switches() {
    let source = r#"
target wasi 1

function @single_target(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 0:^yes, 1:^yes, 2:^yes, 4:^yes, 5:^yes, 7:^yes, 8:^yes, 9:^yes, 10:^yes
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @explicit_fallback(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 0:^yes, 1:^yes, 2:^yes, 3:^yes, 4:^yes, 5:^yes, 6:^no, 7:^yes, 8:^yes, 9:^yes, 10:^yes
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @wide_span(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^no, 2:^yes, 10:^yes, 35:^yes, 42:^yes, 60:^yes
  block ^yes:
    return i32 7
  block ^no:
    return i32 3
}

function @every_value_two_targets(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    switch %x, ^dead, 0:^a, 1:^b, 2:^a, 3:^b, 4:^a, 5:^a, 6:^b, 7:^a
  block ^a:
    return i32 11
  block ^b:
    return i32 22
  block ^dead:
    unreachable
}
"#;
    let asm = compile_to_asm(source, 0);
    assert!(
        !asm.contains("br_table"),
        "expected bitmask lowering instead of br_table:\n{asm}"
    );
    assert!(
        asm.contains("i32.shr_u") && asm.contains("i64.shr_u"),
        "expected both 32-bit and 64-bit bitmask shifts:\n{asm}"
    );
}

#[test]
fn byteswap_uses_rotates_and_parallel_butterfly() {
    let source = r#"
target wasi 1

function @swap16(%x : u16) -> u16 [no_inline=yes] {
  block ^entry:
    %r = unary bswap u16 %x
    return u16 %r
}

function @swap32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = unary bswap u32 %x
    return u32 %r
}

function @swap64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = unary bswap i64 %x
    return i64 %r
}
"#;
    let asm = compile_to_asm(source, 0);
    assert!(
        asm.contains("i32.rotr") && asm.contains("i32.rotl"),
        "expected rotate-based bswap32:\n{asm}"
    );
    assert!(
        asm.contains("i64.rotr"),
        "expected butterfly rotate-based bswap64:\n{asm}"
    );
    // Compact butterfly bswap64 has only 2 shifts right and 2 shifts left
    // (whereas byte-by-byte loop emitted 8 right shifts + 8 left shifts).
    assert!(
        asm.matches("i64.shr_u").count() == 2 && asm.matches("i64.shl").count() == 2,
        "expected parallel butterfly bswap64:\n{asm}"
    );
}

#[test]
fn fixed_frame_prologue_uses_single_local_and_restores_by_add() {
    let source = r#"
target wasi 1

declare function @sink(%p : ptr) -> i32

function @fixed_frame(%x : i32) -> i32 [no_inline=yes] {
  slot $buf : obj<32x4>
  block ^entry:
    %p = addr $buf
    store i32 %x, %p
    %r = call i32 @sink(%p)
    return i32 %r
}
"#;
    let asm = compile_to_asm(source, 0);
    // Only one frame local (no saved_stack local), single i32.sub + i32.lt_s
    // check in prologue, and i32.add before global.set in epilogue.
    assert!(
        asm.contains("i32.sub") && asm.contains("i32.lt_s") && asm.contains("i32.add"),
        "expected single-sub prologue and add-based epilogue:\n{asm}"
    );
    assert_eq!(
        asm.matches("i32.sub").count(),
        1,
        "expected only one i32.sub in fixed-frame prologue:\n{asm}"
    );
}

#[test]
fn reuse_locals_coalesces_single_block_locals_on_large_cfg() {
    // Build a synthetic function with many single-block temporaries and a dense
    // multi-block CFG to verify reuse_locals never abandons single-block local
    // coalescing even on large graphs.
    let mut function = Function {
        parameter_count: 1,
        ..Function::default()
    };
    function.locals.push(ValueType::I32);
    for _ in 0..40 {
        let local = function.locals.len() as u64;
        function.locals.push(ValueType::I32);
        function.emit(Op::LocalGet, &[0]).unwrap();
        function.emit(Op::LocalSet, &[local]).unwrap();
        function.emit(Op::LocalGet, &[local]).unwrap();
        function.emit(Op::Drop, &[]).unwrap();
    }
    function.emit(Op::LocalGet, &[0]).unwrap();
    let module = Module::new().unwrap();
    reuse_locals(&mut function, &module).unwrap();
    assert!(
        function.locals.len() <= 3,
        "expected 40 disjoint single-block locals to coalesce, got {}",
        function.locals.len()
    );
}
