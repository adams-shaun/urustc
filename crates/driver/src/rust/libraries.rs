//! The crates a unit is compiled against and linked with: the sysroot's,
//! those `--extern` names and those they depend on, which `-L` says
//! where to find.

use std::path::{Path, PathBuf};

use super::hosted::CORE;
use super::options::{CrateFolder, Extern};
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::expand::procedural::root::SERVER;
use urc_frontend_rust::metadata::extent::Container;
use urc_frontend_rust::metadata::link::DepLink;
use urc_frontend_rust::metadata::{self, Artifact, Build, Entry, Graph, Identity, Probe};
use urc_frontend_rust::names::{FxMap, FxSet};

/// The disambiguator of the sysroot's crates but `core`.
pub const HOSTED: &str = "hosted";

/// The extensions of shared libraries, Linux's, macOS's and Windows'. A macro
/// crate's host has that of its library for rustc, whichever platform its
/// client is for.
const SHARED: [&str; 3] = ["so", "dylib", "dll"];

/// The linkable files that `--extern NAME=PATH` names for one crate. A link
/// takes no others for it.
#[derive(Clone, Debug, Default)]
struct Supplied {
    rlib: Option<PathBuf>,
    dylib: Option<PathBuf>,
}

/// The admitted crate graph together with the files that `--extern` names.
pub struct ResolvedGraph {
    pub graph: Graph,
    supplied: FxMap<Identity, Supplied>,
}

/// The compiled hosted libraries for one panic strategy.
#[derive(Clone, Debug)]
pub struct Set {
    pub folder: PathBuf,
    pub platform: Platform,
    pub unwind: bool,
}

impl Set {
    pub fn name(&self) -> &'static str {
        if self.unwind { "unwind" } else { "abort" }
    }

    pub fn metadata(&self, name: &str) -> PathBuf {
        self.folder.join(format!("lib{name}.rmeta"))
    }

    pub fn archive(&self, name: &str) -> PathBuf {
        self.folder.join(format!("lib{name}.rlib"))
    }

    /// The folder for what a link takes from the system's C library, where
    /// that comes with the compiler: rustc has WASI's in one of this name.
    pub fn provided(&self) -> PathBuf {
        self.folder.with_file_name("self-contained")
    }

    /// The libraries every crate can name: rustc's others than `core` and
    /// `std` need `extern crate`.
    fn externs(&self) -> Vec<metadata::Extern> {
        const NAMED: [(&str, Entry); 6] = [
            ("std", Entry::Unless),
            ("core", Entry::Unless),
            ("alloc", Entry::Never),
            ("compiler_builtins", Entry::Never),
            ("proc_macro", Entry::Never),
            ("test", Entry::Never),
        ];
        let named = NAMED.iter().map(|&(name, prelude)| metadata::Extern {
            alias: name.to_owned(),
            path: self.metadata(name),
            prelude,
        });
        // Only the unwinding set has the last two.
        named.filter(|used| used.path.is_file()).collect()
    }
}

/// The files of the folders `-L` adds, listed when first asked for.
struct Search<'s> {
    platform: Platform,
    folders: &'s [CrateFolder],
    /// The files, and whether each may be a crate that the source names.
    listed: [Option<Vec<PathBuf>>; 2],
}

impl Search<'_> {
    /// The files that may hold crate `name` with `extension`, one that the
    /// source `names` or that another crate needs.
    fn files<'n>(&'n mut self, name: &str, extension: &str, names: bool) -> Vec<&'n Path> {
        let files = self.listed[usize::from(names)].get_or_insert_with(|| {
            let folders = self.folders.iter();
            let folders = folders.filter(|folder| folder.named || !names);
            let entries = folders.filter_map(|folder| std::fs::read_dir(&folder.path).ok());
            let mut files: Vec<PathBuf> = (entries.flatten().flatten())
                .map(|entry| entry.path())
                .collect();
            files.sort_unstable();
            files.dedup();
            files
        });
        // A shared library for Windows has its crate's name alone.
        let prefix = match extension {
            "dll" => name.to_owned(),
            _ => format!("lib{name}"),
        };
        let named = files.iter().filter(|path| {
            let stem = path.file_stem().and_then(|stem| stem.to_str());
            stem.is_some_and(|stem| stem.starts_with(&prefix))
                && path.extension().is_some_and(|given| given == extension)
        });
        named.map(PathBuf::as_path).collect()
    }

    /// The file with `extension` of crate `id`: of the build it names,
    /// else of any.
    fn find(&mut self, id: &Identity, extension: &str) -> Option<PathBuf> {
        let platform = self.platform;
        let found = self.files(&id.name, extension, false).into_iter();
        let found = found.filter_map(|path| Some((path, Artifact::identify(path, platform).ok()?)));
        let mut other = None;
        for (path, known) in found {
            if known == *id {
                return Some(path.to_owned());
            }
            if known.name == id.name && known.disambiguator == id.disambiguator {
                other = Some(path.to_owned());
            }
        }
        other
    }
}

/// The metadata a unit is checked against: `set`'s, and what `externs`
/// name in place of them or beside them. `asked` are the others that the
/// source names, which only its `extern crate` items bring into scope.
/// `hosts` adds the bridge's server, which a macro crate's host is
/// linked with.
pub fn graph(
    set: &Set,
    (externs, asked): (&[Extern], &[String]),
    folders: &[CrateFolder],
    hosts: bool,
) -> Result<ResolvedGraph, String> {
    let mut search = Search {
        platform: set.platform,
        folders,
        listed: [None, None],
    };
    let mut named = Vec::new();
    // Reported where the name is used, as rustc's.
    let mut missing = Vec::new();
    let mut supplied: FxMap<Identity, Supplied> = FxMap::default();
    let mut own = set.externs();
    if hosts {
        own.push(metadata::Extern {
            alias: SERVER.to_owned(),
            path: set.metadata(SERVER),
            prelude: Entry::Never,
        });
    }
    for used in externs {
        let path = match &used.path {
            Some(path) => {
                if let Ok(probe) = Artifact::probe(path)
                    && !probe.hosts_macros
                {
                    let id = probe.identity;
                    let path = || path.clone();
                    match probe.container {
                        Container::Archive => {
                            let files = supplied.entry(id).or_default();
                            files.rlib.get_or_insert_with(path);
                        }
                        Container::Object => {
                            let files = supplied.entry(id).or_default();
                            files.dylib.get_or_insert_with(path);
                        }
                        Container::Metadata => {}
                    }
                }
                path.clone()
            }
            None => match own.iter().find(|own| own.alias == used.name) {
                Some(own) => own.path.clone(),
                None => match locate(&mut search, &used.name) {
                    Ok(path) => path,
                    Err(why) => {
                        missing.push((used.name.clone(), why));
                        continue;
                    }
                },
            },
        };
        named.push(metadata::Extern {
            alias: used.name.clone(),
            path,
            prelude: Entry::Always,
        });
    }
    for name in asked {
        match locate(&mut search, name) {
            Ok(path) => named.push(metadata::Extern {
                alias: name.clone(),
                path,
                prelude: Entry::Never,
            }),
            Err(why) => missing.push((name.clone(), why)),
        }
    }
    let own = own.into_iter();
    let own = own.filter(|own| externs.iter().all(|used| used.name != own.alias));
    // The sysroot's first, as the crates they are the same for all.
    let named: Vec<_> = own.chain(named).collect();
    if !named.iter().any(|used| used.alias == "core") {
        return Err(format!(
            "can't find crate for `core`: the sysroot has no libraries under {}; \
             `urustc --target {} --urustc-build-sysroot` compiles them",
            set.folder.display(),
            set.platform.name()
        ));
    }
    let graph = Graph::resolve(set.platform, &named, &[], &mut |id, dependent| {
        let own = set.metadata(&id.name);
        if Artifact::identify(&own, set.platform).is_ok_and(|known| known == *id) {
            return Ok(own);
        }
        let found = search.find(id, "rmeta");
        found
            .or_else(|| search.find(id, "rlib"))
            .or_else(|| SHARED.iter().find_map(|end| search.find(id, end)))
            .ok_or_else(|| match id.disambiguator == HOSTED && own.is_file() {
                true => format!(
                    "found crate `{}` compiled by an incompatible version of the sysroot, which `{dependent}` depends on",
                    id.name
                ),
                false => format!(
                    "can't find crate for `{}` which `{dependent}` depends on",
                    id.name
                ),
            })
    })
    .map_err(|why| explain(&named, why))?;
    let mut graph = graph;
    graph.unusable.extend(missing);
    graph.fix(|krate| krate.disambiguator == HOSTED || krate.disambiguator == CORE);
    Ok(ResolvedGraph { graph, supplied })
}

/// The library that the source names `name`, in the `-L` folders for it.
fn locate(search: &mut Search<'_>, name: &str) -> Result<PathBuf, String> {
    let platform = search.platform;
    let mut found: Vec<(PathBuf, Identity)> = Vec::new();
    for extension in ["rlib", "rmeta"].into_iter().chain(SHARED) {
        for path in search.files(name, extension, true) {
            let Ok(id) = Artifact::identify(path, platform) else {
                continue;
            };
            if id.name == name && !found.iter().any(|(_, known)| *known == id) {
                found.push((path.to_owned(), id));
            }
        }
    }
    match found.len() {
        0 => Err(format!("can't find crate for `{name}`")),
        1 => Ok(found.remove(0).0),
        _ => Err(format!(
            "multiple candidates for `rlib` dependency `{name}` found"
        )),
    }
}

/// `why` a graph was refused, naming the file of a refused artifact.
fn explain(named: &[metadata::Extern], why: String) -> String {
    let refused = |used: &&metadata::Extern| Artifact::open(&used.path).is_err();
    match named.iter().find(refused) {
        Some(used) => format!(
            "found invalid metadata in files for crate `{}`: {}: {why}",
            used.alias,
            used.path.display()
        ),
        None => why,
    }
}

/// One crate a link takes.
#[derive(Clone, Debug)]
pub struct Linked {
    id: Identity,
    build: Build,
    /// The file its metadata was read from.
    pub path: PathBuf,
    pub link: metadata::link::Link,
    /// Its place in the graph, and those of the crates it needs.
    pub(super) at: u32,
    pub(super) needs: Vec<u32>,
    /// Its files that `--extern` names, if any.
    supplied: Option<Supplied>,
}

impl Linked {
    /// Whether it is the sysroot's library `name`.
    pub fn is_library(&self, name: &str) -> bool {
        let own = if name == "core" { CORE } else { HOSTED };
        self.id.name == name && self.id.disambiguator == own
    }
}

/// The crates of `resolved` a program may link, dependents first: a macro
/// crate is its host's. Uses the single unified [`Artifact::linked_deps`]
/// dependency edge rule.
pub fn linked(resolved: &ResolvedGraph) -> Vec<Linked> {
    let linked = resolved.graph.crates.iter().enumerate().rev();
    let linked = linked.filter(|(_, krate)| !krate.hosts_macros());
    let linked = linked.map(|(at, krate)| {
        let id = krate.identity();
        Linked {
            supplied: resolved.supplied.get(&id).cloned(),
            id,
            build: krate.build,
            path: krate.path.clone(),
            link: krate.link.clone(),
            at: at as u32,
            needs: krate.linked_deps().collect(),
        }
    });
    linked.collect()
}

/// Those of `crates` that a program which names the crates at `uses` is
/// linked with: rustc loads no crate that none names.
pub fn needed(crates: &[Linked], uses: &[u32]) -> Vec<Linked> {
    let mut needed: FxSet<u32> = uses.iter().copied().collect();
    // Dependents are first.
    let taken = crates.iter().filter(|krate| {
        let taken = needed.contains(&krate.at);
        if taken {
            needed.extend(&krate.needs);
        }
        taken
    });
    taken.cloned().collect()
}

/// The resolved native link plan for one unit.
pub struct LinkPlan {
    /// All reachable needed crates (excluding the opposite panic runtime).
    pub needed: Vec<Linked>,
    /// Concrete native artifacts (`.rlib` and `.so`) to pass to the linker,
    /// dependents first.
    pub inputs: Vec<PathBuf>,
    /// Indices into `needed` of crates linked statically into this unit, and
    /// the archive of each.
    pub static_crates: Vec<usize>,
    pub archives: Vec<PathBuf>,
    /// Per graph crate (`0..graph_len`), how this unit linked it (embedded in
    /// `section::DYLIB_DEPS` when linking a `dylib`).
    pub dep_formats: Vec<DepLink>,
}

impl LinkPlan {
    /// The first crate that has no archive to link, if there is one.
    pub fn without_archive(&self) -> Option<&str> {
        let mut crates = self.needed.iter().enumerate();
        let found = crates.find(|(at, _)| !self.static_crates.contains(at));
        found.map(|(_, krate)| krate.id.name.as_str())
    }
}

/// A dynamic library candidate together with its recorded dependency link table.
#[derive(Clone)]
struct DylibCandidate {
    path: PathBuf,
    deps: Option<Vec<(Identity, DepLink)>>,
}

/// Available native candidates for one crate identity.
#[derive(Default)]
struct Candidates {
    rlib: Option<PathBuf>,
    dylib: Option<DylibCandidate>,
}

/// Lazily populated directory index keyed by exact crate [`Identity`] and
/// build.
struct IdentityIndex {
    scanned: FxSet<PathBuf>,
    by_id: FxMap<(Identity, Build), Candidates>,
}

impl IdentityIndex {
    fn new() -> Self {
        Self {
            scanned: FxSet::default(),
            by_id: FxMap::default(),
        }
    }

    fn scan_dir(&mut self, dir: &Path) {
        let dir = if dir.as_os_str().is_empty() {
            Path::new(".")
        } else {
            dir
        };
        if !self.scanned.insert(dir.to_owned()) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e == "rlib" || SHARED.contains(&e))
            })
            .collect();
        paths.sort_unstable();
        for path in paths {
            let Ok(probe) = Artifact::probe(&path) else {
                continue;
            };
            if probe.hosts_macros {
                continue;
            }
            let entry = self.by_id.entry((probe.identity, probe.build)).or_default();
            match probe.container {
                Container::Archive => {
                    entry.rlib.get_or_insert(path);
                }
                Container::Object => {
                    entry.dylib.get_or_insert(DylibCandidate {
                        path,
                        deps: probe.dylib_deps,
                    });
                }
                Container::Metadata => {}
            }
        }
    }
}

/// Resolves one consistent link plan across the full reachable dependency graph,
/// respecting the files that `--extern` names and rejecting any graph
/// where a crate would be statically duplicated.
pub fn plan(
    set: &Set,
    crates: &[Linked],
    uses: &[u32],
    graph_len: usize,
    folders: &[CrateFolder],
    prefer_dynamic: bool,
) -> Result<LinkPlan, String> {
    let needed: Vec<Linked> = needed(crates, uses)
        .into_iter()
        .filter(|krate| !(set.unwind && krate.is_library("panic_abort")))
        .collect();
    let mut resolved = resolve_candidates(set, &needed, folders, prefer_dynamic)?;
    solve_plan(needed, &mut resolved, uses, graph_len, prefer_dynamic)
}

/// The file `path` that `--extern` names for `krate`, unless it changed since
/// its metadata was read.
fn supplied_as(krate: &Linked, path: &Path) -> Result<Probe, String> {
    let name = &krate.id.name;
    let shown = path.display();
    let probe = Artifact::probe(path).map_err(|why| {
        format!("failed to read explicit artifact `{shown}` for crate `{name}`: {why}")
    })?;
    match (&probe.identity, probe.build) == (&krate.id, krate.build) {
        true => Ok(probe),
        false => Err(format!(
            "explicit artifact `{shown}` for crate `{name}` no longer matches compiled metadata"
        )),
    }
}

/// Collects valid concrete candidates for every crate in `needed`: the files
/// that `--extern` names, or else companions found by exact crate
/// [`Identity`].
fn resolve_candidates(
    set: &Set,
    needed: &[Linked],
    folders: &[CrateFolder],
    prefer_dynamic: bool,
) -> Result<Vec<Candidates>, String> {
    let mut resolved = Vec::with_capacity(needed.len());
    let mut needs_scan = false;
    for krate in needed {
        let mut cand = Candidates::default();
        if let Some(supplied) = &krate.supplied {
            if let Some(path) = &supplied.rlib {
                supplied_as(krate, path)?;
                cand.rlib = Some(path.clone());
            }
            if let Some(path) = &supplied.dylib {
                cand.dylib = Some(DylibCandidate {
                    path: path.clone(),
                    deps: supplied_as(krate, path)?.dylib_deps,
                });
                needs_scan |= prefer_dynamic || cand.rlib.is_none();
            }
            resolved.push(cand);
            continue;
        }
        // Fast direct probes for crates without named files: exact path, adjacent rlib,
        // and sysroot archive (for hosted/core crates).
        let probe_match = |path: &Path| {
            Artifact::probe(path)
                .ok()
                .filter(|p| !p.hosts_macros && p.identity == krate.id && p.build == krate.build)
        };
        if let Some(p) = probe_match(&krate.path) {
            match p.container {
                Container::Archive => cand.rlib = Some(krate.path.clone()),
                Container::Object => {
                    cand.dylib = Some(DylibCandidate {
                        path: krate.path.clone(),
                        deps: p.dylib_deps,
                    })
                }
                Container::Metadata => {}
            }
        }
        if cand.rlib.is_none() {
            let beside = krate.path.with_extension("rlib");
            if probe_match(&beside).is_some_and(|p| p.container == Container::Archive) {
                cand.rlib = Some(beside);
            } else if krate.id.disambiguator == HOSTED || krate.id.disambiguator == CORE {
                let archive = set.archive(&krate.id.name);
                if probe_match(&archive).is_some_and(|p| p.container == Container::Archive) {
                    cand.rlib = Some(archive);
                }
            }
        }
        if cand.rlib.is_none() || prefer_dynamic {
            let mut beside_so = krate.path.with_extension(set.platform.library_extension());
            if set.platform.is_windows()
                && let Some(name) = beside_so.file_name().and_then(|name| name.to_str())
                && let Some(name) = name.strip_prefix("lib")
            {
                beside_so = beside_so.with_file_name(name);
            }
            if cand.dylib.is_none()
                && let Some(p) =
                    probe_match(&beside_so).filter(|p| p.container == Container::Object)
            {
                cand.dylib = Some(DylibCandidate {
                    path: beside_so,
                    deps: p.dylib_deps,
                });
            }
            needs_scan = true;
        }
        resolved.push(cand);
    }
    if needs_scan {
        let mut index = IdentityIndex::new();
        for folder in folders {
            index.scan_dir(&folder.path);
        }
        for krate in needed {
            if krate.supplied.is_none()
                && let Some(parent) = krate.path.parent()
            {
                index.scan_dir(parent);
            }
        }
        for (krate, cand) in needed.iter().zip(&mut resolved) {
            if krate.supplied.is_some() {
                continue;
            }
            if let Some(found) = index.by_id.get(&(krate.id.clone(), krate.build)) {
                if cand.rlib.is_none() {
                    cand.rlib = found.rlib.clone();
                }
                if cand.dylib.is_none() {
                    cand.dylib = found.dylib.clone();
                }
            }
        }
    }
    Ok(resolved)
}

/// Solves a consistent single-provider link format assignment across `needed`.
fn solve_plan(
    needed: Vec<Linked>,
    resolved: &mut [Candidates],
    uses: &[u32],
    graph_len: usize,
    prefer_dynamic: bool,
) -> Result<LinkPlan, String> {
    let n = needed.len();
    let mut dep_formats = vec![DepLink::NotLinked; graph_len];
    // Fast path: all crates available statically and nothing asks for dynamic.
    if !prefer_dynamic && resolved.iter().all(|c| c.rlib.is_some()) {
        let mut inputs = Vec::with_capacity(n);
        let mut static_crates = Vec::with_capacity(n);
        let mut archives = Vec::with_capacity(n);
        for (i, (krate, cand)) in needed.iter().zip(resolved.iter()).enumerate() {
            let archive = cand.rlib.clone().expect("checked");
            archives.push(archive.clone());
            inputs.push(archive);
            static_crates.push(i);
            if (krate.at as usize) < dep_formats.len() {
                dep_formats[krate.at as usize] = DepLink::Static;
            }
        }
        return Ok(LinkPlan {
            needed,
            inputs,
            static_crates,
            archives,
            dep_formats,
        });
    }

    let id_to_idx: FxMap<&Identity, usize> = needed
        .iter()
        .enumerate()
        .map(|(i, krate)| (&krate.id, i))
        .collect();
    let at_to_idx: FxMap<u32, usize> = needed
        .iter()
        .enumerate()
        .map(|(i, krate)| (krate.at, i))
        .collect();

    let mut want_dynamic: Vec<bool> = (0..n)
        .map(|i| resolved[i].dylib.is_some() && (prefer_dynamic || resolved[i].rlib.is_none()))
        .collect();

    // Propagate dynamic requirements transitively across dylibs' recorded deps.
    loop {
        let mut changed = false;
        for d in 0..n {
            if !want_dynamic[d] {
                continue;
            }
            let Some(DylibCandidate {
                deps: Some(recorded),
                ..
            }) = &resolved[d].dylib
            else {
                return Err(format!(
                    "dylib `{}` is missing recorded dependency link metadata",
                    needed[d].id.name
                ));
            };
            for (dep_id, fmt) in recorded {
                if *fmt != DepLink::Dynamic {
                    continue;
                }
                let Some(&u) = id_to_idx.get(dep_id) else {
                    continue;
                };
                if resolved[u].dylib.is_none() {
                    return Err(format!(
                        "crate `{}` required to be available in dylib format, but was not found in this form",
                        needed[u].id.name
                    ));
                }
                if !want_dynamic[u] {
                    want_dynamic[u] = true;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Crates linked statically by this unit: direct non-dynamic uses and their
    // transitive non-dynamic dependencies.
    let mut local_static = vec![false; n];
    let mut stack = Vec::new();
    for &u in uses {
        if let Some(&i) = at_to_idx.get(&u)
            && !want_dynamic[i]
            && !local_static[i]
        {
            local_static[i] = true;
            stack.push(i);
        }
    }
    while let Some(i) = stack.pop() {
        for &dep_at in &needed[i].needs {
            if let Some(&j) = at_to_idx.get(&dep_at)
                && !want_dynamic[j]
                && !local_static[j]
            {
                local_static[j] = true;
                stack.push(j);
            }
        }
    }

    // Record which dynamic crates statically embedded each crate.
    let mut embedded_in: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut extra_embedded: FxMap<&Identity, Vec<usize>> = FxMap::default();
    for d in 0..n {
        if !want_dynamic[d] {
            continue;
        }
        let Some(DylibCandidate {
            deps: Some(recorded),
            ..
        }) = &resolved[d].dylib
        else {
            return Err(format!(
                "dylib `{}` is missing recorded dependency link metadata",
                needed[d].id.name
            ));
        };
        for (dep_id, fmt) in recorded {
            if *fmt != DepLink::Static {
                continue;
            }
            if let Some(&u) = id_to_idx.get(dep_id) {
                embedded_in[u].push(d);
            } else if !(dep_id.name == "panic_abort" && dep_id.disambiguator == HOSTED) {
                extra_embedded.entry(dep_id).or_default().push(d);
            }
        }
    }

    // Validate single-provider invariants (reporting user crates before sysroot).
    let is_sysroot = |id: &Identity| id.disambiguator == HOSTED || id.disambiguator == CORE;
    for sysroot_pass in [false, true] {
        for i in 0..n {
            if is_sysroot(&needed[i].id) != sysroot_pass {
                continue;
            }
            let name = &needed[i].id.name;
            if want_dynamic[i] && !embedded_in[i].is_empty() {
                let host = &needed[embedded_in[i][0]].id.name;
                return Err(format!(
                    "cannot satisfy dependencies so `{name}` only shows up once: `{host}` statically embeds it while it is also linked dynamically"
                ));
            }
            if local_static[i] && !embedded_in[i].is_empty() {
                let host = &needed[embedded_in[i][0]].id.name;
                return Err(format!(
                    "cannot satisfy dependencies so `{name}` only shows up once: `{host}` statically embeds it as a dylib"
                ));
            }
            if embedded_in[i].len() > 1 {
                let h1 = &needed[embedded_in[i][0]].id.name;
                let h2 = &needed[embedded_in[i][1]].id.name;
                return Err(format!(
                    "cannot satisfy dependencies so `{name}` only shows up once: statically embedded by both `{h1}` and `{h2}`"
                ));
            }
            if local_static[i] && resolved[i].rlib.is_none() {
                return Err(format!(
                    "crate `{name}` required to be available in rlib or dylib format, but was not found in either form"
                ));
            }
        }
    }
    for (dep_id, hosts) in extra_embedded {
        if hosts.len() > 1 {
            return Err(format!(
                "cannot satisfy dependencies so `{}` only shows up once: statically embedded by both `{}` and `{}`",
                dep_id.name, needed[hosts[0]].id.name, needed[hosts[1]].id.name
            ));
        }
    }

    let mut inputs = Vec::with_capacity(n);
    let mut static_crates = Vec::new();
    let mut archives = Vec::new();
    for i in 0..n {
        let at = needed[i].at as usize;
        if want_dynamic[i] {
            inputs.push(resolved[i].dylib.as_ref().expect("checked").path.clone());
            if at < dep_formats.len() {
                dep_formats[at] = DepLink::Dynamic;
            }
        } else if local_static[i] {
            let archive = resolved[i].rlib.clone().expect("checked");
            archives.push(archive.clone());
            inputs.push(archive);
            static_crates.push(i);
            if at < dep_formats.len() {
                dep_formats[at] = DepLink::Static;
            }
        } else if !embedded_in[i].is_empty() && at < dep_formats.len() {
            dep_formats[at] = DepLink::IncludedFromDylib;
        }
    }
    Ok(LinkPlan {
        needed,
        inputs,
        static_crates,
        archives,
        dep_formats,
    })
}

#[cfg(test)]
mod tests {
    use super::{Candidates, DepLink, DylibCandidate, Identity, Linked, needed, solve_plan};

    fn krate(at: u32, name: &str, needs: &[u32]) -> Linked {
        Linked {
            id: Identity {
                name: name.to_owned(),
                disambiguator: String::new(),
                interface: u128::from(at + 1),
            },
            build: 0,
            path: Default::default(),
            link: Default::default(),
            at,
            needs: needs.to_vec(),
            supplied: None,
        }
    }

    #[test]
    fn a_program_is_linked_with_the_crates_that_are_named() {
        let crates = [
            krate(4, "unused", &[3]),
            krate(3, "std", &[1, 0]),
            krate(2, "memchr", &[0]),
            krate(1, "alloc", &[0]),
            krate(0, "core", &[]),
        ];
        let names = |uses: &[u32]| {
            let needed = needed(&crates, uses).into_iter();
            needed.map(|krate| krate.id.name).collect::<Vec<_>>()
        };
        assert_eq!(names(&[2]), ["memchr", "core"]);
        assert_eq!(names(&[3, 2]), ["std", "memchr", "alloc", "core"]);
        assert!(names(&[]).is_empty());
    }

    #[test]
    fn duplicate_static_dependency_via_dylib_is_rejected() {
        let common = krate(0, "common", &[]);
        let dep = krate(1, "dep", &[0]);
        let mut resolved = vec![
            Candidates {
                rlib: None,
                dylib: Some(DylibCandidate {
                    path: "libdep.so".into(),
                    deps: Some(vec![(common.id.clone(), DepLink::Static)]),
                }),
            },
            Candidates {
                rlib: Some("libcommon.rlib".into()),
                dylib: None,
            },
        ];
        let err = solve_plan(vec![dep, common], &mut resolved, &[0, 1], 2, false)
            .err()
            .expect("conflicting duplicate static common must fail");
        assert!(
            err.contains("cannot satisfy dependencies so `common` only shows up once"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn a_crate_with_both_files_is_shared_only_as_asked() {
        for (prefer_dynamic, input) in [(false, "libdep.rlib"), (true, "libdep.so")] {
            let mut resolved = vec![Candidates {
                rlib: Some("libdep.rlib".into()),
                dylib: Some(DylibCandidate {
                    path: "libdep.so".into(),
                    deps: Some(Vec::new()),
                }),
            }];
            let needed = vec![krate(0, "dep", &[])];
            let plan = solve_plan(needed, &mut resolved, &[0], 1, prefer_dynamic);
            let inputs = plan.expect("either file will do").inputs;
            assert_eq!(inputs, [std::path::PathBuf::from(input)]);
        }
    }

    #[test]
    fn shared_dynamic_dependency_plan_succeeds_once() {
        let common = krate(0, "common", &[]);
        let dep = krate(1, "dep", &[0]);
        let mut resolved = vec![
            Candidates {
                rlib: None,
                dylib: Some(DylibCandidate {
                    path: "libdep.so".into(),
                    deps: Some(vec![(common.id.clone(), DepLink::Dynamic)]),
                }),
            },
            Candidates {
                rlib: Some("libcommon.rlib".into()),
                dylib: Some(DylibCandidate {
                    path: "libcommon.so".into(),
                    deps: Some(Vec::new()),
                }),
            },
        ];
        let plan = solve_plan(vec![dep, common], &mut resolved, &[0, 1], 2, false)
            .expect("shared dynamic dependency must resolve");
        assert_eq!(
            plan.inputs,
            vec![
                std::path::PathBuf::from("libdep.so"),
                std::path::PathBuf::from("libcommon.so"),
            ]
        );
        assert_eq!(plan.dep_formats, vec![DepLink::Dynamic, DepLink::Dynamic]);
    }
}
