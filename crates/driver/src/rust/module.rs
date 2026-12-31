//! The link of a WebAssembly module, which the compiler does itself: with the
//! startup code and the C library of WASI, that a WASI SDK has.

use std::io::Write;
use std::path::{Path, PathBuf};

use urc_codegen_wasm::command::{Form, Module};
use urc_frontend_rust::metadata::extent::MEMBER;

use super::link::Inputs;
use super::options::{NativeLibrary, Options};

/// The variable that names a WASI SDK, as other tools read it.
pub const SDK: &str = "WASI_SDK_PATH";
/// The folder of an SDK that has its C library.
const SDK_LIBRARIES: &str = "share/wasi-sysroot/lib/wasm32-wasip1";
/// The startup code of a program, and of a module whose host calls its
/// exports, first the one that readies its C library.
const PROGRAM: &str = "crt1-command.o";
const REACTOR: &str = "crt1-reactor.o";
const INITIALIZE: &str = "_initialize";
/// What an archive begins with.
const ARCHIVE: &[u8] = b"!<arch>\n";

/// What arguments for the linker change: those of `-C link-arg` and of
/// `#[link(kind = "link-arg")]`.
#[derive(Debug, PartialEq)]
struct Asked {
    stack: u32,
    exports: Vec<String>,
    /// More objects and archives.
    files: Vec<PathBuf>,
}

impl Asked {
    /// What `args` ask for, in the words of LLVM's linker.
    fn of(args: &[&str]) -> Result<Asked, String> {
        let mut asked = Asked {
            stack: 1 << 20,
            exports: Vec::new(),
            files: Vec::new(),
        };
        let mut words = args.iter().copied();
        while let Some(word) = words.next() {
            let next = |words: &mut dyn Iterator<Item = &str>| {
                let value = words.next().map(str::to_owned);
                value.ok_or_else(|| format!("the linker argument `{word}` has no value"))
            };
            if let Some(rest) = word.strip_prefix("-z") {
                let setting = match rest {
                    "" => next(&mut words)?,
                    rest => rest.to_owned(),
                };
                let size = setting.strip_prefix("stack-size=");
                asked.stack = size
                    .and_then(|size| size.parse().ok())
                    .ok_or_else(|| unknown(&format!("-z {setting}")))?;
            } else if word == "--export" {
                asked.exports.push(next(&mut words)?);
            } else if let Some(name) = word.strip_prefix("--export=") {
                asked.exports.push(name.to_owned());
            } else if !word.starts_with('-') {
                asked.files.push(word.into());
            } else if !matches!(word, "--gc-sections" | "--stack-first" | "--no-demangle") {
                return Err(unknown(word));
            }
        }
        Ok(asked)
    }
}

fn unknown(arg: &str) -> String {
    format!("the linker argument `{arg}` is not supported: urustc links WebAssembly modules itself")
}

/// Links `inputs` as `options` say, and gives the files that it read.
pub fn run(options: &Options, inputs: &Inputs<'_>) -> Result<Vec<PathBuf>, String> {
    if let Some(linker) = &options.codegen.linker {
        return Err(format!(
            "cannot use the linker `{}`: urustc links WebAssembly modules itself",
            linker.display()
        ));
    }
    let (args, libraries): (Vec<_>, Vec<_>) =
        (inputs.native.iter()).partition(|library| library.is_argument);
    let args = args.iter().map(|library| &library.name);
    let args = args.chain(&options.codegen.link_args).map(String::as_str);
    let asked = Asked::of(&args.collect::<Vec<_>>())?;
    let folders = Folders::of(options, inputs);
    let mut module = Module::default();
    let mut files = Vec::new();
    let mut read = |path: PathBuf| {
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let name = path.display().to_string();
        files.push(path);
        Ok::<_, String>((name, bytes))
    };
    // Without it, `asked.files` has what the module starts with.
    if options.codegen.self_contained != Some(false) {
        let (name, bytes) =
            read(folders.startup(if inputs.shared() { REACTOR } else { PROGRAM })?)?;
        module.object(&name, bytes)?;
    }
    module.object("the crate's object", inputs.object.to_vec())?;
    for path in inputs.archives {
        let (name, bytes) = read(path.clone())?;
        let packed = inputs
            .packed
            .iter()
            .filter(|packed| packed.archive == *path);
        let mut apart = vec![MEMBER, super::archive::LOWIR_MEMBER];
        apart.extend(packed.map(|packed| packed.member.as_str()));
        module.archive(&name, &bytes, &apart, false)?;
    }
    for packed in inputs.packed {
        module.archive(&packed.member, &packed.read()?, &[], true)?;
    }
    for library in libraries {
        let path = folders.library(library)?;
        let (name, bytes) = read(path)?;
        module.archive(&name, &bytes, &[], library.whole_archive)?;
    }
    for path in asked.files {
        let (name, bytes) = read(path)?;
        if bytes.starts_with(ARCHIVE) {
            module.archive(
                &name,
                &bytes,
                &[MEMBER, super::archive::LOWIR_MEMBER],
                false,
            )?;
        } else {
            module.object(&name, bytes)?;
        }
    }
    let mut exports = asked.exports;
    if inputs.shared() {
        exports.push(INITIALIZE.into());
        exports.extend(super::link::exports(options, inputs)?.iter().cloned());
    }
    let form = Form {
        stack: asked.stack,
        program: !inputs.shared(),
        exports: &exports,
        kept: inputs.kept,
    };
    let linked = module
        .link(&form)
        .map_err(|why| format!("linking failed: {why}"))?;
    super::reuse::store::replace(inputs.output, |path| write_program(path, &linked))
        .map_err(|error| format!("cannot write {}: {error}", inputs.output.display()))?;
    Ok(files)
}

/// Writes a file that a system may run, as linkers do.
fn write_program(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o777);
    options.open(path)?.write_all(bytes)
}

/// Where a link looks for libraries, in order.
struct Folders {
    /// `-L`'s, which have no startup code.
    given: Vec<PathBuf>,
    own: Vec<PathBuf>,
}

impl Folders {
    fn of(options: &Options, inputs: &Inputs<'_>) -> Folders {
        let sdk = std::env::var_os(SDK).filter(|path| !path.is_empty());
        let sdk = sdk.map(|path| Path::new(&path).join(SDK_LIBRARIES));
        Folders {
            given: options.native_search.clone(),
            own: std::iter::once(inputs.provided.to_owned())
                .chain(sdk)
                .collect(),
        }
    }

    fn startup(&self, name: &str) -> Result<PathBuf, String> {
        let mut paths = self.own.iter().map(|folder| folder.join(name));
        paths.find(|path| path.is_file()).ok_or_else(|| {
            format!(
                "cannot find the C library of WASI: set `{SDK}` to the folder of a WASI SDK, or copy `{PROGRAM}`, `{REACTOR}` and `libc.a` to {}",
                self.own[0].display()
            )
        })
    }

    fn library(&self, library: &NativeLibrary) -> Result<PathBuf, String> {
        let name = match library.verbatim {
            true => library.name.clone(),
            false => format!("lib{}.a", library.name),
        };
        let folders = self.given.iter().chain(&self.own);
        let mut paths = folders.map(|folder| folder.join(&name));
        paths
            .find(|path| path.is_file())
            .ok_or_else(|| format!("cannot find the native library `{}` ({name})", library.name))
    }
}

#[cfg(test)]
mod tests {
    use super::Asked;

    #[test]
    fn link_arguments_are_those_of_llvms_linker() {
        let of = Asked::of;
        let asked = |stack, exports: &[&str]| {
            let exports = exports.iter().map(|&name| name.into()).collect();
            Ok(Asked {
                stack,
                exports,
                files: Vec::new(),
            })
        };
        let files = of(&["a.o", "-z", "stack-size=16", "b/libc.a"]).map(|asked| asked.files);
        assert_eq!(files, Ok(vec!["a.o".into(), "b/libc.a".into()]));
        assert_eq!(of(&[]), asked(1 << 20, &[]));
        assert_eq!(of(&["-z", "stack-size=65536"]), asked(65536, &[]));
        assert_eq!(
            of(&["-zstack-size=16", "--export", "a", "--export=b"]),
            asked(16, &["a", "b"])
        );
        for wrong in [
            &["-z"][..],
            &["-z", "now"],
            &["--export"],
            &["--shared-memory"],
        ] {
            assert!(of(wrong).is_err(), "{wrong:?}");
        }
    }
}
