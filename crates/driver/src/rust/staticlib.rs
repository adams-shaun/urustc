//! A static library for the linkers of other languages (`staticlib`): one
//! archive with the crate's object and those of all that it needs. These are
//! the objects of its crates and of the standard library, without their
//! metadata, and of the static native libraries that it does not leave out
//! (`-bundle`). A linker takes the ones that a program calls for. For Windows
//! it has the import library of the `raw-dylib` libraries too.

use std::path::{Path, PathBuf};

use super::archive;
use super::bundle::{self, Source, entry, failed, is_bundled};
use super::link::Inputs;
use super::options::{NativeLibrary, Options, Print};
use super::{imports, queries, report};
use urc_frontend_rust::metadata::pack::hash;

/// Writes the library of `inputs`, and gives the files that it read.
pub fn run(options: &Options, inputs: &Inputs<'_>) -> Result<Vec<PathBuf>, String> {
    let archives = inputs.archives.iter().map(|path| Source::open(path));
    let mut sources = archives.collect::<Result<Vec<_>, _>>()?;
    let own = bundle::sources((options, inputs.provided), inputs.native)?;
    sources.extend(own.into_iter().map(|(_, source)| source));
    let mut entries = vec![entry(
        options.platform,
        format!("{}.unit.o", stem(inputs.output)),
        inputs.object,
    )?];
    for source in &sources {
        let explained = |why: String| failed(source.path(), &why);
        for (name, member) in source.members().map_err(explained)? {
            let name = format!("{}.{name}", stem(source.path()));
            entries.push(entry(options.platform, name, member).map_err(explained)?);
        }
    }
    if options.platform.is_windows() {
        let unique = hash(&[inputs.object]);
        entries.extend(imports::members(inputs.native, unique));
    }
    let library = archive::write(options.platform, &entries)?;
    super::reuse::store::replace(inputs.output, |path| std::fs::write(path, &library))
        .map_err(|error| format!("cannot write {}: {error}", inputs.output.display()))?;
    let files = (sources.into_iter())
        .flat_map(|source| std::iter::once(source.archive).chain(source.objects))
        .map(|file| file.path);
    Ok(files.collect())
}

/// The library `name` of the file `lib<name>.a`.
fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    stem.strip_prefix("lib").unwrap_or(&stem).to_owned()
}

/// Tells what a program with a static library is linked with too, if the
/// command line asks: the native libraries `own` of the crate and `crates`
/// of those that it needs, which a linker reads after it.
pub fn tell(
    options: &Options,
    crates: &[NativeLibrary],
    own: &[NativeLibrary],
) -> Result<(), String> {
    let Some(file) = queries::told(options, Print::NativeStaticLibs) else {
        return Ok(());
    };
    let gnu = options.platform.is_linux() || options.platform.is_windows();
    let others = crates
        .iter()
        .chain(own)
        .filter(|one| !is_bundled(one) && !one.is_argument && !one.is_raw);
    let mut args: Vec<_> = others
        .map(|library| match gnu && library.verbatim {
            _ if library.is_framework => format!("-framework {}", library.name),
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
