//! A static library for the linkers of other languages (`staticlib`): one
//! archive with the crate's object and those of all that it needs. These are
//! the objects of its crates and of the standard library, without their
//! metadata, and of the static native libraries that it does not leave out
//! (`-bundle`). A linker takes the ones that a program calls for.

use std::path::{Path, PathBuf};

use super::archive::{self, Entry};
use super::link::{self, Inputs};
use super::options::{NativeLibrary, Options};
use super::{object, queries, report};
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::MEMBER;

/// Writes the library of `inputs`, and gives the files that it read.
pub fn run(options: &Options, inputs: &Inputs<'_>) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = inputs.archives.to_vec();
    for library in inputs.native.iter().filter(|library| is_bundled(library)) {
        files.push(link::find(options, inputs, library)?);
    }
    let read = |path: &PathBuf| {
        std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
    };
    let archives = files.iter().map(read).collect::<Result<Vec<_>, _>>()?;
    let mut entries = vec![entry(
        options.platform,
        format!("{}.unit.o", stem(inputs.output)),
        inputs.object,
    )?];
    for (path, bytes) in files.iter().zip(&archives) {
        let explained = |why| format!("failed to add native library {}: {why}", path.display());
        for (name, member) in archive::members(bytes).map_err(explained)? {
            if name != MEMBER {
                let name = format!("{}.{name}", stem(path));
                entries.push(entry(options.platform, name, member).map_err(explained)?);
            }
        }
    }
    let library = archive::write(&entries)?;
    super::reuse::store::replace(inputs.output, |path| std::fs::write(path, &library))
        .map_err(|error| format!("cannot write {}: {error}", inputs.output.display()))?;
    Ok(files)
}

fn entry(platform: Platform, name: String, object: &[u8]) -> Result<Entry<'_>, String> {
    Ok(Entry {
        name,
        parts: vec![object],
        defines: match platform {
            Platform::Wasm32Wasi => urc_codegen_wasm::command::definitions(object)?,
            Platform::X86_64Linux | Platform::AArch64Linux => (object::definitions(object).iter())
                .map(|name| name.to_vec())
                .collect(),
        },
    })
}

/// The library `name` of the file `lib<name>.a`.
fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    stem.strip_prefix("lib").unwrap_or(&stem).to_owned()
}

/// Whether `library` becomes a part of a static library.
fn is_bundled(library: &NativeLibrary) -> bool {
    library.is_static && !library.unbundled
}

/// Tells what a program with a static library is linked with too, if the
/// command line asks: the native libraries `own` of the crate and `crates`
/// of those that it needs, which a linker reads after it.
pub fn tell(
    options: &Options,
    crates: &[NativeLibrary],
    own: &[NativeLibrary],
) -> Result<(), String> {
    let Some(file) = queries::native_static_libs(options) else {
        return Ok(());
    };
    let gnu = options.platform != Platform::Wasm32Wasi;
    let others = crates.iter().chain(own).filter(|one| !is_bundled(one));
    let mut args: Vec<_> = others
        .map(|library| match gnu && library.verbatim {
            true => format!("-l:{}", library.name),
            false => format!("-l{}", library.name),
        })
        .collect();
    args.dedup();
    let args = args.join(" ");
    const ORDER: &str = "The order and any duplication can be significant on some platforms";
    match file {
        None => {
            report::note(&format!(
                "link against the following native artifacts when linking against this static library. {ORDER}"
            ));
            report::note(&format!("native-static-libs: {args}"));
        }
        Some(path) => {
            std::fs::write(path, args)
                .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
            report::note(&format!(
                "native artifacts to link against have been written to {}. {ORDER}",
                path.display()
            ));
        }
    }
    Ok(())
}
