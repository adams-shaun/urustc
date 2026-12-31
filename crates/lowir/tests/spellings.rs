use urc_lowir::lowir_model_h::*;

#[test]
fn visible_defaults_are_not_ir_keywords() {
    let mut value = SV_PROTECTED;
    for text in [b"".as_slice(), b"default", b"hidden!"] {
        assert!(!from_spelling_SymbolVisibility(
            text,
            text.len(),
            &mut value
        ));
        assert_eq!(value, SV_PROTECTED);
    }
    assert!(from_spelling_SymbolVisibility(b"hidden!", 6, &mut value));
    assert_eq!(value, SV_HIDDEN);
    assert!(source_visibility(b"default", 7, &mut value));
    assert_eq!(value, SV_DEFAULT);
}

#[test]
fn type_parser_includes_void_and_excludes_object_storage() {
    let mut value = TypeKind::Obj;
    for index in 0..TypeKind::Obj.0 {
        let expected = TypeKind(index);
        let word = spelling_TypeKind(expected).to_bytes();
        assert!(from_spelling_TypeKind(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }
    let previous = value;
    assert!(!from_spelling_TypeKind(b"obj", 3, &mut value));
    assert_eq!(value, previous);
    // The number of the type of 32 bytes is behind the one of an object.
    assert!(from_spelling_TypeKind(b"v256", 4, &mut value));
    assert_eq!(value, TypeKind::V256);
    assert!(value > TypeKind::Obj);
}

#[test]
fn opcode_table_round_trips() {
    for index in 0..kOpcodeCount {
        let expected = Opcode(index as u8);
        let word = spelling_Opcode(expected).to_bytes();
        let mut value = Opcode(u8::MAX);
        assert!(from_spelling_Opcode(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }
}

#[test]
fn unary_op_table_round_trips() {
    for index in 0..kUnaryOpCount {
        let expected = UnaryOp(index as u8);
        let word = spelling_UnaryOp(expected).to_bytes();
        let mut value = UnaryOp(u8::MAX);
        assert!(from_spelling_UnaryOp(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }
}

#[test]
fn metadata_key_table_and_isa_facts_round_trip() {
    use urc_common::compat::byte_string::ByteString;
    use urc_lowir::ir_symbol_model_h::*;
    use urc_lowir::lowir_program_h::Program;
    use urc_lowir::lowir_text_reader_cpp::read_program_text;
    use urc_lowir::lowir_text_writer_h::write_program;

    for index in 0..kMetadataKeyCount {
        let expected = MetadataKey(index as u8);
        let word = spelling_MetadataKey(expected).to_bytes();
        let mut value = MetadataKey(u8::MAX);
        assert!(from_spelling_MetadataKey(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }

    let ir = "function @f() -> void [avx2=yes, bmi1=yes, bmi2=yes, avx512f=yes] {\n  block ^entry:\n    return void\n}\n";
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(ir.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"isa.lowir").unwrap();
    assert!(matches!(
        read_program_text(&mut program, &text, &name, &mut error),
        Ok(true)
    ));
    let facts = program.symbols[0].metadata.facts;
    assert!(facts.avx2 && facts.bmi1 && facts.bmi2 && facts.avx512f);
    let mut out = ByteString::new();
    assert!(write_program(&program, &mut out).is_ok());
    assert_eq!(std::str::from_utf8(out.as_bytes()).unwrap(), ir);
}
