//! Objects and modules in memory: for a driver that has a program and the
//! bytes of its other inputs, and that writes what comes out itself.

use super::{
    backend_options_h::Options,
    lowir_program_h::Program,
    optimizer_h::OptimizerOptions,
    target_model_h::Target,
    wasm_backend_h::build_object,
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, ErrorKind},
    wasm_object_h::{LinkInputs, Object, link_objects, write_object},
    wasm_object_reader_h::read_object_bytes,
    wasm_object_validation_cpp::validate_object,
};
use crate::compat::{
    byte_string::ByteString,
    standard_streams::{NullOutputStream, StandardError, StandardOutputBuffer},
    threads::Threads,
};
use crate::wasm_archive_cpp::chosen_objects;

/// The relocatable object of `program`, for WASI, optimized at `level` on up
/// to `threads` threads: or why it has none.
pub fn compile(mut program: Program, level: u32, threads: Threads) -> Result<Vec<u8>, String> {
    let optimizer = OptimizerOptions {
        threads,
        ..OptimizerOptions::default()
    };
    let options = Options {
        optimizer: Some(&optimizer),
        target: Target::Wasi,
        optimization_level: level as i32,
        // Without threads an atomic access is a plain one.
        wasm_atomics: false,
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
    );
    if !built.map_err(explained)? {
        return Err(String::from_utf8_lossy(error.as_bytes()).into_owned());
    }
    let written = (|| {
        validate_object(&object)?;
        let mut bytes = Bytes::default();
        write_object(&object, &mut bytes)?;
        Ok(bytes.data)
    })();
    written.map_err(explained)
}

/// The inputs of a WASI module, in the order that a linker reads them.
#[derive(Default)]
pub struct Module(LinkInputs);

/// How a module is linked.
pub struct Form<'f> {
    /// The bytes of its stack.
    pub stack: u32,
    /// Whether it is a program, which starts at `_start`, or its exports are
    /// for its host to call.
    pub program: bool,
    pub exports: &'f [String],
    /// The symbols that stay though nothing refers to them.
    pub kept: &'f [String],
}

impl Module {
    /// Adds the object `bytes`, which messages call `name`.
    pub fn object(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        let read = || {
            let mut object = Object {
                path: ByteString::from_bytes(name.as_bytes())?,
                ..Object::default()
            };
            read_object_bytes(&Bytes { data: bytes }, &mut object)?;
            Ok(object)
        };
        self.0.objects.push(read().map_err(explained)?);
        Ok(())
    }

    /// Adds the objects of the archive `bytes`, but for the member `apart`:
    /// each is linked where another needs it, or `whole` ones all.
    pub fn archive(
        &mut self,
        name: &str,
        bytes: &[u8],
        apart: &str,
        whole: bool,
    ) -> Result<(), String> {
        let first = self.0.objects.len();
        let mut add = || {
            let path = ByteString::from_bytes(name.as_bytes())?;
            let wanted = |member: &[u8]| member != apart.as_bytes();
            chosen_objects(bytes, &path, &mut self.0.objects, wanted)
        };
        add().map_err(explained)?;
        for object in &mut self.0.objects[first..] {
            object.archive_member = !whole;
        }
        Ok(())
    }

    /// Links the inputs.
    pub fn link(&self, form: &Form<'_>) -> Result<Vec<u8>, String> {
        let names = |names: &[String]| -> Result<Vec<ByteString>, Error> {
            let names = names.iter();
            Ok((names.map(|name| ByteString::from_bytes(name.as_bytes())))
                .collect::<Result<_, _>>()?)
        };
        let linked = || {
            let mut options = Options {
                target: Target::Wasi,
                wasm_stack_size: form.stack,
                no_startfiles: !form.program,
                exports: names(form.exports)?,
                ..Options::default()
            };
            options.wasm_link.kept = names(form.kept)?;
            for object in self
                .0
                .objects
                .iter()
                .filter(|object| !object.archive_member)
            {
                validate_object(object)?;
            }
            let mut bytes = Bytes::default();
            link_objects(&self.0.objects, &options, &mut bytes)?;
            Ok(bytes.data)
        };
        linked().map_err(explained)
    }
}

/// The names of the symbols that the object `bytes` defines for others.
pub fn definitions(bytes: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    /// The kind of a symbol that names a section.
    const SECTION: u8 = 3;
    let mut object = Object::default();
    let data = bytes.to_vec();
    read_object_bytes(&Bytes { data }, &mut object).map_err(explained)?;
    let symbols = object.symbols.iter();
    let defined = symbols.filter(|one| !one.undefined() && !one.local() && one.kind != SECTION);
    Ok(defined.map(|one| one.name.as_bytes().to_vec()).collect())
}

fn explained(error: Error) -> String {
    match error.into_kind() {
        ErrorKind::Wasm(failure) => failure.0.what().to_string_lossy().into_owned(),
        ErrorKind::Allocation(_) => "the compiler is out of memory".into(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::compile;
    use crate::compat::byte_string::ByteString;
    use crate::compat::threads::Threads;
    use crate::lowir_program_h::Program;
    use crate::lowir_text_reader_cpp::read_program_text;
    use std::fmt::Write;

    fn sample_program(count: usize) -> String {
        let mut text = String::from("target wasi 1\n\n");
        for k in 0..count {
            writeln!(
                text,
                "function @work.{k}(%x : i64, %n : i64) -> i64 {{
  slot $acc : i64
  block ^entry:
    store i64 %x, $acc
    %cmp = cmp gt i64 %n, 0
    branch %cmp, ^loop, ^done
  block ^loop:
    %cur = load i64 $acc
    %a = binary mul i64 %cur, {}
    %b = binary add i64 %a, {k}
    store i64 %b, $acc
    %ok = cmp lt i64 %b, 1000
    branch %ok, ^loop, ^done
  block ^done:
    %out = load i64 $acc
    return i64 %out
}}",
                k + 3
            )
            .unwrap();
        }
        text
    }

    fn parse_wasi(text: &str) -> Program {
        let mut program = Program::new().unwrap();
        let text = ByteString::from_bytes(text.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"test.lowir").unwrap();
        let mut error = ByteString::new();
        assert!(matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ));
        program
    }

    #[test]
    fn wasm_object_is_deterministic_across_threads() {
        let text = sample_program(48);
        for level in [1, 3] {
            let one = compile(parse_wasi(&text), level, Threads::ONE).unwrap();
            for count in [2, 8] {
                let many = compile(parse_wasi(&text), level, Threads::exactly(count)).unwrap();
                assert_eq!(many, one, "level {level}, {count} threads");
            }
        }
    }
}
