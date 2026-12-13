//! The stencil files of the web app (of the stencils-on-demand design): what `cargo xtask site --web` puts in the app's folder `stencils/`, and what it holds
//! that folder and the module to.
//!
//! **Where the files come from.** A stencil outside the basic set is one pre-built `.diacraft-stencil` file, which the page fetches from `stencils/` beside it the first time the stencil is
//! opened (`apps/diacraft-web/src/stencils.rs`). The generator writes the files (`cargo xtask stencils`, `apps/diacraft-stencil-gen`): `site --web` runs it into a folder of the target, or takes
//! a folder it wrote with `--stencils DIR`, and copies into `stencils/` each file the committed stencil index names (`crates/engine/stencil-index`, which the module carries: the page asks for
//! the names, sizes and digests the module knows).
//!
//! **What the check holds** ([`check`]): every file the index names is in `stencils/`, of the size and the SHA-256 the index gives; no other file is there; and each is within the budget of a
//! file of the app ([`super::app::FILE_BUDGET`]). That `_headers` keeps them for a year is held by `cache.rs` (the names carry the first 16 digits of the SHA-256 of the file) and `headers.rs`
//! (the rule for `/stencils/*`).
//!
//! **The builders' code** ([`check_builders`], point 5). A shipped program leaves out the tables of the stencils outside the basic set and the code that builds masters from them:
//! they compile only with the engine's feature `stencil-tables`, and a crate that turned it on for the web build (cargo unites the features of a crate across a build) would put them back
//! without a word. The generator writes the list of those modules beside its files (`builders.txt`); the check reads the function names of the module as cargo built it, before
//! `wasm-bindgen` and `wasm-opt` (the web profile keeps the `name` section there, and `wasm-opt -Oz` takes it out of the module that is shipped), and refuses a module that holds a
//! function of one of them. A function's name is the mangled symbol (`_RNvNtNtCs..._15diacraft_engine7stencil13family_garden6finish`), or, from a tool that demangles,
//! `diacraft_engine::stencil::family_garden::finish`: both are matched.

use std::fs;
use std::path::Path;

use xtask::stencils::IndexFile;

use super::{app, parts};

/// The folder of the app's site that holds the stencil files: what the page fetches them from (`apps/diacraft-web/src/stencils.rs`, `STENCIL_DIR`).
pub(super) const DIR: &str = "stencils";

/// The list of the builders' modules that the generator writes beside its files (`apps/diacraft-stencil-gen`, `output::BUILDERS_NAME`).
pub(super) const BUILDERS: &str = "builders.txt";

/// The module as cargo builds it for the web, with its names: where Trunk's `cargo build --profile web --target wasm32-unknown-unknown` leaves it, under the target folder.
pub(super) const NAMED_MODULE: &str = "wasm32-unknown-unknown/web/diacraft-web.wasm";

/// The most bytes of the module with its names that is read (the web profile's cargo output is some 50 MB), the most of the list, and the most modules in it.
const MAX_NAMED_MODULE: u64 = 256 * 1024 * 1024;
const MAX_BUILDERS_TEXT: u64 = 64 * 1024;
const MAX_BUILDERS: usize = 256;
/// The most function names the check reads (the module has some 52 thousand), and the longest it reads of one.
const MAX_NAMES: u64 = 4_000_000;
const MAX_NAME: u64 = 64 * 1024;
/// The most names a refusal shows.
const SHOWN: usize = 5;

/// What [`check`] found: the stencil files and their bytes, and the largest.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Summary {
    pub(super) files: usize,
    pub(super) bytes: u64,
    pub(super) largest: u64,
}

impl Summary {
    /// The line `cargo xtask site --web` prints.
    pub(super) fn line(&self) -> String {
        format!(
            "site: app: {DIR}/ holds the {} stencil files the stencil index names, {} in all, the largest {} (each is held to {}), each of the size and the SHA-256 the index gives",
            self.files,
            app::size(self.bytes),
            app::size(self.largest),
            app::size(app::FILE_BUDGET)
        )
    }
}

/// What to say after a folder whose files are not the index's.
const FIX: &str = "the generator's files are not the ones the committed stencil index names: run `cargo xtask stencils` and commit crates/engine/stencil-index, or name the folder it wrote with --stencils";

/// Copies into `app/stencils/` each file of `wanted` (the files the index names) from the folder `from`, which the generator wrote. A file the index names and `from` does not hold is an error,
/// and so is a `stencils/` the build has already; a file of `from` that the index does not name is left where it is (the generator's table and index are beside the files).
pub(super) fn copy(from: &Path, app: &Path, wanted: &[IndexFile]) -> Result<(), String> {
    let into = app.join(DIR);
    if fs::symlink_metadata(&into).is_ok() {
        return Err(format!("{}: the build already has a file or folder of that name", into.display()));
    }
    if !from.is_dir() {
        return Err(format!("{}: no folder of stencil files there ({FIX})", from.display()));
    }
    fs::create_dir_all(&into).map_err(|e| format!("{}: {e}", into.display()))?;
    for file in wanted {
        if !xtask::stencils::is_file_name(&file.name) {
            return Err(format!("the stencil index names `{}`, which is no stencil file's name", file.name));
        }
        let source = from.join(&file.name);
        if fs::symlink_metadata(&source).is_err() {
            return Err(format!(
                "{}: the stencil index names this file of `{}`, and the folder does not hold it ({FIX})",
                source.display(),
                file.stencil
            ));
        }
        // The size is looked at before a byte is read; one over the budget is copied, and the check says so in its own words.
        let bytes = parts::read_bounded(&source, super::cache::MAX_READ)?;
        let target = into.join(&file.name);
        fs::write(&target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// Holds the stencil files of the app's folder `app` (`files`: its files with their sizes, by their paths from it) to `wanted`, the files the stencil index names: each is in `stencils/`, of the
/// size and the SHA-256 the index gives and within the budget of a file of the app, and no other file is there. An empty `wanted` holds the folder to having no stencil file at all.
pub(super) fn check(app: &Path, files: &[(String, u64)], wanted: &[IndexFile]) -> Result<Summary, String> {
    let prefix = format!("{DIR}/");
    let held: Vec<(&str, u64)> = files.iter().filter_map(|(name, bytes)| name.strip_prefix(&prefix).map(|rest| (rest, *bytes))).collect();
    for (name, _) in &held {
        if !wanted.iter().any(|file| file.name == *name) {
            return Err(format!(
                "{DIR}/{name}: in the app's folder, and the stencil index does not name it: the page fetches only the files the index names"
            ));
        }
    }
    let mut summary = Summary::default();
    for file in wanted {
        let Some((_, bytes)) = held.iter().find(|(name, _)| *name == file.name) else {
            return Err(format!(
                "{DIR}/{}: the stencil index names this file of {} (`{}`), and the app's folder does not hold it: the page could not open that stencil",
                file.name, file.title, file.stencil
            ));
        };
        if *bytes > app::FILE_BUDGET {
            return Err(format!(
                "{DIR}/{}: {} is over the budget of a file of the app, {}, which leaves room under the {} limit of Pages: see docs/website.md, \"The web app\", for what to do",
                file.name,
                app::size(*bytes),
                app::size(app::FILE_BUDGET),
                app::size(app::PAGES_FILE_LIMIT)
            ));
        }
        if *bytes != file.bytes {
            return Err(format!(
                "{DIR}/{}: {bytes} bytes, and the stencil index says {}: the page would refuse it as a file of another version",
                file.name, file.bytes
            ));
        }
        let content = parts::read_bounded(&app.join(DIR).join(&file.name), app::FILE_BUDGET)?;
        if parts::sha256(&content) != file.sha256 {
            return Err(format!(
                "{DIR}/{}: its bytes do not have the SHA-256 the stencil index gives: the page would refuse it as a file of another version",
                file.name
            ));
        }
        summary.files += 1;
        summary.bytes = summary.bytes.checked_add(*bytes).ok_or("the stencil files' size overflows")?;
        summary.largest = summary.largest.max(*bytes);
    }
    Ok(summary)
}

/// The modules of the list at `path` (`builders.txt`): each line that is not empty and not a comment (`#`) is `diacraft_engine::stencil::<module>`, the module's name of lower-case letters,
/// digits and `_`. A list with none, a line of another form, too long a file or too many lines are errors: a list that names nothing would let any module pass.
pub(super) fn read_builders(path: &Path) -> Result<Vec<String>, String> {
    let bytes = parts::read_bounded(path, MAX_BUILDERS_TEXT).map_err(|e| {
        format!(
            "{e} (the list of the builders' modules, which the generator writes beside its files: run it again, or name its folder with --stencils)"
        )
    })?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{}: not UTF-8", path.display()))?;
    let mut modules = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let module = line.strip_prefix("diacraft_engine::stencil::").filter(|module| {
            !module.is_empty()
                && module.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                && !module.starts_with(|c: char| c.is_ascii_digit())
        });
        let Some(module) = module else {
            return Err(format!("{}: line {}: `{line}` is not a module of diacraft_engine::stencil", path.display(), n + 1));
        };
        if modules.len() >= MAX_BUILDERS {
            return Err(format!("{}: more than {MAX_BUILDERS} modules", path.display()));
        }
        modules.push(module.to_owned());
    }
    if modules.is_empty() {
        return Err(format!("{}: names no module", path.display()));
    }
    Ok(modules)
}

/// The function names of the `name` section of a WebAssembly module (its subsection 1). A module with no `name` section is an error: the check would see nothing. Every size is checked
/// against what is left before it is used.
pub(super) fn function_names(bytes: &[u8]) -> Result<Vec<String>, String> {
    let cut = || "the module is cut off".to_owned();
    if bytes.get(..8) != Some(b"\0asm\x01\0\0\0".as_slice()) {
        return Err("it is not a WebAssembly module (version 1)".into());
    }
    let mut at = 8usize;
    while at < bytes.len() {
        let id = *bytes.get(at).ok_or_else(cut)?;
        at += 1;
        let size = usize::try_from(app::leb128(bytes, &mut at).ok_or_else(cut)?).map_err(|_| cut())?;
        let end = at.checked_add(size).filter(|end| *end <= bytes.len()).ok_or_else(cut)?;
        if id == 0 {
            let mut p = at;
            let len = usize::try_from(app::leb128(bytes, &mut p).ok_or_else(cut)?).map_err(|_| cut())?;
            let name_end = p.checked_add(len).filter(|e| *e <= end).ok_or_else(cut)?;
            if bytes.get(p..name_end) == Some(b"name".as_slice()) {
                return names_in(bytes, name_end, end);
            }
        }
        at = end;
    }
    Err("it has no `name` section: build it as Trunk does (`cargo build --profile web --target wasm32-unknown-unknown -p diacraft-web`), which keeps the names, and name that file".into())
}

/// The function names of the `name` section whose subsections are `bytes[from..end]`.
fn names_in(bytes: &[u8], from: usize, end: usize) -> Result<Vec<String>, String> {
    let cut = || "the name section is cut off".to_owned();
    let mut at = from;
    while at < end {
        let id = *bytes.get(at).ok_or_else(cut)?;
        at += 1;
        let size = usize::try_from(app::leb128(bytes, &mut at).ok_or_else(cut)?).map_err(|_| cut())?;
        let sub_end = at.checked_add(size).filter(|e| *e <= end).ok_or_else(cut)?;
        if id == 1 {
            let mut p = at;
            let count = app::leb128(bytes, &mut p).ok_or_else(cut)?;
            if count > MAX_NAMES {
                return Err(format!("the name section says {count} functions, and the check reads at most {MAX_NAMES}"));
            }
            let mut names = Vec::new();
            for _ in 0..count {
                app::leb128(bytes, &mut p).ok_or_else(cut)?;
                let len = app::leb128(bytes, &mut p).ok_or_else(cut)?;
                if len > MAX_NAME {
                    return Err(format!("a function's name of {len} bytes, and the check reads at most {MAX_NAME}"));
                }
                let len = usize::try_from(len).map_err(|_| cut())?;
                let name_end = p.checked_add(len).filter(|e| *e <= sub_end).ok_or_else(cut)?;
                names.push(String::from_utf8_lossy(bytes.get(p..name_end).ok_or_else(cut)?).into_owned());
                p = name_end;
            }
            return Ok(names);
        }
        at = sub_end;
    }
    Err("its name section has no function names".into())
}

/// Whether the function `name` is of the module `module` of `diacraft_engine::stencil` (or of a module inside it): its mangled path holds `15diacraft_engine7stencil` and the module's name with
/// its length (`13family_garden`), as both of Rust's manglings write a path, or its demangled path holds `diacraft_engine::stencil::<module>::` (the crate may carry a `[hash]`).
pub(super) fn is_of(name: &str, module: &str) -> bool {
    if name.contains(&format!("15diacraft_engine7stencil{}{module}", module.len())) {
        return true;
    }
    let path = format!("::stencil::{module}::");
    name.match_indices(&path).any(|(at, _)| {
        let before = name.get(..at).unwrap_or("");
        // A demangled crate may end in its disambiguator, `diacraft_engine[1a2b3c]`.
        let before = match before.strip_suffix(']').and_then(|rest| rest.rsplit_once('[')) {
            Some((crate_name, hash)) if hash.bytes().all(|b| b.is_ascii_hexdigit()) => crate_name,
            _ => before,
        };
        before.ends_with("diacraft_engine") && !before.ends_with("_diacraft_engine")
    })
}

/// Refuses a module whose `name` section holds a function of one of the `builders` (the modules of `diacraft_engine::stencil` a shipped program leaves out), naming a few. → how many function
/// names were read.
pub(super) fn check_builders(module: &[u8], builders: &[String]) -> Result<usize, String> {
    if builders.is_empty() {
        return Err("the list of the builders' modules is empty: it would let any module pass".into());
    }
    let names = function_names(module)?;
    let mut found: Vec<&str> = Vec::new();
    let mut count = 0usize;
    for name in &names {
        if builders.iter().any(|module| is_of(name, module)) {
            count += 1;
            if found.len() < SHOWN {
                found.push(name);
            }
        }
    }
    if count > 0 {
        return Err(format!(
            "the module holds {count} functions of the modules that build the stencils outside the basic set, which a shipped program leaves out: a crate of the web build turns on the engine's feature `stencil-tables` (or `test-support`, which implies it). The first: {}",
            found.join(", ")
        ));
    }
    Ok(names.len())
}

/// Reads the module at `path` (bounded) and holds it to the list at `builders`: [`check_builders`], with the file named in what is said.
pub(super) fn check_module(path: &Path, builders: &Path) -> Result<(usize, usize), String> {
    let modules = read_builders(builders)?;
    let bytes = parts::read_bounded(path, MAX_NAMED_MODULE).map_err(|e| {
        format!(
            "{e}: the module with its names, which Trunk's build leaves under the target folder ({NAMED_MODULE}); name another with --module FILE"
        )
    })?;
    let read = check_builders(&bytes, &modules).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((modules.len(), read))
}
