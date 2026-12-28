//! Exercise the parser and semantic analyzer with separate arenas. Object
//! equality alone would pass if the reuse path had never been connected.
use crate::analyzer_h::{AnalysisMode, Analyzer, AnalyzerFailure};
use crate::compat::arena_h::MonotonicArenaStorage;
use crate::compat::byte_string::ByteString;
use crate::parser_bindings::parse_unit;
use crate::preprocessor_h::PreprocessorOptions;
use crate::semantic_unit_h::SemanticGraph;
use crate::syntax_unit_h::{SyntaxUnit, SyntaxUnitFailure};
use std::cell::Cell;
use std::path::Path;

thread_local! {
    pub(super) static REPLAYS: Cell<usize> = const { Cell::new(0) };
}

fn analyze(path: &Path, options: &PreprocessorOptions) -> usize {
    REPLAYS.set(0);
    let path = ByteString::from_bytes(path.as_os_str().as_encoded_bytes()).unwrap();
    SyntaxUnit::with_unit::<_, SyntaxUnitFailure>(options, &path, |u| {
        assert!(parse_unit(u)?);
        let mut storage = MonotonicArenaStorage::new();
        let graph = SemanticGraph::new_in(
            storage.monotonic(),
            options.plain_char_unsigned,
            options.target,
        )
        .unwrap();
        Analyzer::with_init::<_, AnalyzerFailure>(
            &graph,
            u.identifiers_ref(),
            AnalysisMode::Semantics,
            |a| {
                Analyzer::configure(&a, |analyzer| {
                    analyzer.set_source_language(options);
                    analyzer.set_source_positions(Some(u.positions()));
                });
                Analyzer::analyze(&a, u.parsed_tree())
            },
        )
        .unwrap();
        Ok(REPLAYS.get())
    })
    .unwrap()
}

#[test]
fn second_client_reuses_only_the_shared_resolved_type() {
    let dir = std::env::temp_dir().join(format!("urc-preamble-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("api.h"), "typedef unsigned long Word;\n").unwrap();
    let mut options = PreprocessorOptions::new();
    options.enable_header_reuse();
    let first = dir.join("a.cpp");
    let second = dir.join("b.cpp");
    std::fs::write(&first, "#include \"api.h\"\nWord a;\n").unwrap();
    std::fs::write(&second, "#include \"api.h\"\nWord b;\n").unwrap();
    assert_eq!(analyze(&first, &options), 0);
    assert_eq!(analyze(&second, &options), 1);
    // The same header now expands differently at the same source offset.
    std::fs::write(dir.join("api.h"), "typedef signed short Word;\n").unwrap();
    assert_eq!(analyze(&first, &options), 0);
    assert_eq!(analyze(&second, &options), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replay_checks_the_whole_declaration_and_keeps_local_names() {
    use crate::declaration_sequences::HITS;
    let dir = std::env::temp_dir().join(format!("urc-runs-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut options = PreprocessorOptions::new();
    options.enable_header_reuse();
    std::fs::write(
        dir.join("api.h"),
        concat!(
            "typedef unsigned long Word;\n",
            "extern const int read(const char *, int);\n",
            "extern TYPE NAME;\n",
            "int tail();\n",
            "Word named(Word);\n",
            "int isolated;\n"
        ),
    )
    .unwrap();
    let client = |file: &str, ty: &str, name: &str, hits| {
        let path = dir.join(file);
        std::fs::write(&path,format!(
            "#define TYPE {ty}\n#define NAME {name}\n#include \"api.h\"\nWord f() {{ return tail() + read(\"x\", 1); }}\n"
        )).unwrap();
        HITS.set(0);
        analyze(&path, &options);
        assert_eq!(HITS.get(), hits, "{file}");
    };
    client("first.cpp", "int", "index", 0);
    client("same.cpp", "int", "index", 4);
    client("name.cpp", "int", "other", 3);
    client("type.cpp", "short", "index", 3);
    // The semicolon is now an equals sign. Only the first two plans match.
    client("init.cpp", "int", "index = 1", 2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn raw_tokens_require_an_unchanged_image() {
    use crate::header_tokens::HITS;
    let dir = std::env::temp_dir().join(format!("urc-raw-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let header = dir.join("api.h");
    let text = |ty: &str| format!("/*{}*/\ntypedef {ty} Word;\n", " ".repeat(160));
    std::fs::write(&header, text("unsigned long")).unwrap();
    let before = header.metadata().unwrap();
    let mut shared = PreprocessorOptions::new();
    shared.enable_header_reuse();
    let client =
        |file: &str, ty: &str, options: &PreprocessorOptions| {
            let path = dir.join(file);
            std::fs::write(&path, format!(
            "#include \"api.h\"\nstatic_assert(sizeof(Word) == sizeof({ty}), \"stale type\");\n"
        )).unwrap();
            HITS.set(0);
            analyze(&path, options);
            HITS.get()
        };
    assert_eq!(client("a.cpp", "long", &shared), 0);
    assert!(client("b.cpp", "long", &shared) > 0);
    std::fs::write(&header, text("signed short ")).unwrap();
    let after = header.metadata().unwrap();
    assert_eq!(before.len(), after.len());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(before.ino(), after.ino());
    }
    assert_eq!(client("c.cpp", "short", &shared), 0);
    assert_eq!(client("c.cpp", "short", &PreprocessorOptions::new()), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unsuccessful_search_does_not_block_later_clients() {
    use crate::declaration_sequences::{HITS, PROBE_LIMIT};
    let dir = std::env::temp_dir().join(format!("urc-probes-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut options = PreprocessorOptions::new();
    options.enable_header_reuse();
    let client = |file: &str, prefix: &str, expected| {
        let path = dir.join(file);
        std::fs::write(&path, format!("{prefix}int one(); int two();\n")).unwrap();
        HITS.set(0);
        analyze(&path, &options);
        assert_eq!(HITS.get(), expected, "{file}");
    };
    let prefix = "extern int named(int x);\n".repeat(PROBE_LIMIT);
    client("long.cpp", &prefix, 0);
    client("long_again.cpp", &prefix, 0);
    client("short.cpp", "", 0);
    client("short_again.cpp", "", 2);
    std::fs::remove_dir_all(dir).unwrap();
}
