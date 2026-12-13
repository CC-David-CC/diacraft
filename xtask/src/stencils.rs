//! `cargo xtask stencils [--out <DIR> | --check]` (and 2, of the stencils-on-demand design): the pre-built stencil files and the stencil index, written
//! by the generator `apps/diacraft-stencil-gen`, which this runs through cargo (xtask depends on no engine crate).
//!
//! * With no flag: **the one command that writes the stencils again**. The files go into `<target>/stencils`, with a copy of the stencil files in `stencils/` of each profile folder that holds a
//!   built `diacraft`, where a development build of the program looks for them; and the committed index, [`INDEX`], is made what the run wrote. A merge conflict in a file of the index is
//!   fixed by this command: the generator builds with a broken index (`crates/engine/build.rs`).
//! * `--out <DIR>`: into `DIR`, the index in `DIR/index`; the committed index is left as it is.
//! * `--check`: two runs, each into a folder of its own, compared byte for byte (the same tree must give the same files); then the committed index is compared with what they wrote, and
//!   each stencil that is stale is named. A step of `ci`.
//!
//! The generator is built with no `CRAFT_FONTS_DIR`: text is then measured in the faces every build holds, so the files do not depend on the machine's fonts.
//! It is built with the dev profile: it writes the same bytes as a release build, which takes several times as long to compile.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: cargo xtask stencils [--out <DIR> | --check]";
/// The generator's package.
const GENERATOR: &str = "diacraft-stencil-gen";
/// The end of a stencil file's name.
const SUFFIX: &str = ".diacraft-stencil";
/// The committed stencil index, from the repository root (`crates/engine/build.rs` packs it).
pub const INDEX: &str = "crates/engine/stencil-index";
/// The folder of a run that holds its index.
const RUN_INDEX: &str = "index";
/// What writes the index again.
const FIX: &str = "run `cargo xtask stencils` and commit crates/engine/stencil-index";

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// Write the files: into the folder named, or into the target folder and beside the built programs.
    Write(Option<PathBuf>),
    Check,
}

/// The mode the arguments name.
pub fn parse(args: &[&str]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Write(None)),
        ["--out", dir] if !dir.is_empty() => Ok(Mode::Write(Some(PathBuf::from(dir)))),
        ["--check"] => Ok(Mode::Check),
        _ => Err(USAGE.into()),
    }
}

fn at(what: &str, path: &Path, e: std::io::Error) -> String {
    format!("{what} {}: {e}", path.display())
}

/// The folders directly under `dir`, sorted; none where `dir` is not there.
fn folders_in(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| at("reading", dir, e))? {
        let path = entry.map_err(|e| at("reading", dir, e))?.path();
        if path.is_dir() {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Whether `folder` holds a built `diacraft`.
fn holds_program(folder: &Path) -> bool {
    ["diacraft", "diacraft.exe"].iter().any(|name| folder.join(name).is_file())
}

/// The folders under `target` that hold a built `diacraft`: a profile's (`debug`, `release`) and a target triple's profile's, sorted.
pub fn profile_folders(target: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    for folder in folders_in(target)? {
        if holds_program(&folder) {
            found.push(folder);
        } else {
            found.extend(folders_in(&folder)?.into_iter().filter(|inner| holds_program(inner)));
        }
    }
    found.sort();
    Ok(found)
}

/// The names of the files of `dir`, sorted.
fn file_names(dir: &Path) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir).map_err(|e| at("reading", dir, e))? {
        let entry = entry.map_err(|e| at("reading", dir, e))?;
        if entry.file_type().map_err(|e| at("reading", &entry.path(), e))?.is_file() {
            names.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(names)
}

/// Puts the stencil files of the folder `from` into `stencils/` of each of `folders`, and takes away the stencil files there that `from` does not hold.
pub fn install(from: &Path, folders: &[PathBuf]) -> Result<(), String> {
    let wanted: BTreeSet<String> = file_names(from)?.into_iter().filter(|name| name.ends_with(SUFFIX)).collect();
    for folder in folders {
        let into = folder.join("stencils");
        fs::create_dir_all(&into).map_err(|e| at("making the folder", &into, e))?;
        for name in file_names(&into)?.into_iter().filter(|name| name.ends_with(SUFFIX) && !wanted.contains(name)) {
            let path = into.join(name);
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
        for name in &wanted {
            let path = into.join(name);
            fs::copy(from.join(name), &path).map_err(|e| at("copying to", &path, e))?;
        }
    }
    Ok(())
}

/// Fails, naming each, when a file is in one folder and not the other, or holds other bytes.
pub fn same_files(first: &Path, second: &Path) -> Result<(), String> {
    let (a, b) = (file_names(first)?, file_names(second)?);
    if a.is_empty() && b.is_empty() {
        return Err("neither run wrote a file".into());
    }
    let mut differ = Vec::new();
    for name in a.union(&b) {
        match (a.contains(name), b.contains(name)) {
            (true, true) => {
                let read = |dir: &Path| fs::read(dir.join(name)).map_err(|e| at("reading", &dir.join(name), e));
                if read(first)? != read(second)? {
                    differ.push(format!("{name}: other bytes"));
                }
            }
            (true, false) => differ.push(format!("{name}: only in the first run")),
            _ => differ.push(format!("{name}: only in the second run")),
        }
    }
    if differ.is_empty() { Ok(()) } else { Err(format!("two runs gave other files:\n{}", differ.join("\n"))) }
}

/// The names of the `.tsv` files of `dir`, sorted; none where `dir` is not there.
fn index_names(dir: &Path) -> Result<BTreeSet<String>, String> {
    if !dir.is_dir() {
        return Ok(BTreeSet::new());
    }
    Ok(file_names(dir)?.into_iter().filter(|name| name.ends_with(".tsv")).collect())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| at("reading", path, e))
}

/// The stencil a file of the index is of, as a message names it.
fn named(file: &str) -> String {
    match file.strip_suffix(".tsv") {
        Some("_catalogue") => format!("the order of the stencils ({file})"),
        Some(id) => format!("stencil `{id}`"),
        None => file.to_owned(),
    }
}

/// Fails, naming each stencil, when the committed index `committed` is not the one a run wrote, `generated`.
pub fn check_index(generated: &Path, committed: &Path) -> Result<(), String> {
    let (wanted, held) = (index_names(generated)?, index_names(committed)?);
    if wanted.is_empty() {
        return Err("the run wrote no index".into());
    }
    let mut stale = Vec::new();
    for name in wanted.union(&held) {
        match (wanted.contains(name), held.contains(name)) {
            (true, true) => {
                if read(&generated.join(name))? != read(&committed.join(name))? {
                    stale.push(format!("{} is stale", named(name)));
                }
            }
            (true, false) => stale.push(format!("{} is not in the committed index", named(name))),
            _ => stale.push(format!("{} is committed, and the tables give no such file", named(name))),
        }
    }
    if stale.is_empty() {
        return Ok(());
    }
    Err(format!("the committed stencil index is not what the tables give:\n{}\nTo fix it, {FIX}.", stale.join("\n")))
}

/// Makes the index `committed` the one a run wrote, `generated`: each file that differs is written and each the run did not write is taken away. → how many files changed.
pub fn sync_index(generated: &Path, committed: &Path) -> Result<usize, String> {
    let wanted = index_names(generated)?;
    if wanted.is_empty() {
        return Err("the run wrote no index".into());
    }
    fs::create_dir_all(committed).map_err(|e| at("making the folder", committed, e))?;
    let mut changed = 0_usize;
    for name in index_names(committed)?.difference(&wanted) {
        let path = committed.join(name);
        fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        changed += 1;
    }
    for name in &wanted {
        let bytes = read(&generated.join(name))?;
        let path = committed.join(name);
        if fs::read(&path).ok().as_ref() != Some(&bytes) {
            fs::write(&path, &bytes).map_err(|e| at("writing", &path, e))?;
            changed += 1;
        }
    }
    Ok(changed)
}

/// One stencil file the index names: the `file` line of a stencil's `.tsv`, with the stencil's id and title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexFile {
    /// The stencil's id: the name of its `.tsv` without the extension.
    pub stencil: String,
    /// The stencil's title (`title=` of its `stencil` or `bundled` line), or its id where the line has none: what a message names.
    pub title: String,
    /// `<id>.<the first 16 hex digits of its SHA-256>.diacraft-stencil`.
    pub name: String,
    pub bytes: u64,
    /// 64 lower-case hexadecimal digits.
    pub sha256: String,
}

/// The most `.tsv` files [`index_files`] reads, and the most bytes of one (the largest file of the index is some tens of kilobytes).
const MAX_INDEX_FILES: usize = 4096;
const MAX_INDEX_TEXT: u64 = 8 * 1024 * 1024;
/// The longest name of a stencil file: what the browser's fetch takes (`apps/diacraft-web/src/stencils.rs`, `is_stencil_file`).
const MAX_FILE_NAME: usize = 128;

fn is_lower_hex(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `name` is a stencil file's name as the generator makes it: `<id>.<16 lower-case hexadecimal digits>.diacraft-stencil`, of lower-case letters, digits, `.`, `-` and `_`, at most
/// 128 characters, not starting with a dot, and with no `..` (nothing that could leave a folder or name another site).
pub fn is_file_name(name: &str) -> bool {
    let plain = name.len() <= MAX_FILE_NAME
        && !name.starts_with('.')
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_'));
    let shaped = name
        .strip_suffix(SUFFIX)
        .and_then(|stem| stem.rsplit_once('.'))
        .is_some_and(|(id, digits)| !id.is_empty() && digits.len() == 16 && is_lower_hex(digits));
    plain && shaped
}

/// The stencil files the index in `dir` names, sorted by name: each `file` line of its `.tsv` files (`file`, the name, the size, the SHA-256, divided by tabs). A line that is not of that
/// form, a name that is not the stencil's own (`<id>.<the first 16 digits of the SHA-256>.diacraft-stencil`, where `<id>` is the `.tsv`'s name), a stencil with two files, a name named
/// twice, a folder that is not there and an index that names no file are errors, in words. What is read is bounded: at most 4096 files of at most 8 MiB each.
pub fn index_files(dir: &Path) -> Result<Vec<IndexFile>, String> {
    if !dir.is_dir() {
        return Err(format!("there is no stencil index: {} is not a folder", dir.display()));
    }
    let names = index_names(dir)?;
    if names.len() > MAX_INDEX_FILES {
        return Err(format!("{}: more than {MAX_INDEX_FILES} files of the index", dir.display()));
    }
    let mut files: Vec<IndexFile> = Vec::new();
    for tsv in &names {
        let path = dir.join(tsv);
        let meta = fs::symlink_metadata(&path).map_err(|e| at("reading", &path, e))?;
        if !meta.is_file() || meta.len() > MAX_INDEX_TEXT {
            return Err(format!("{}: not a regular file of at most {MAX_INDEX_TEXT} bytes", path.display()));
        }
        let text = String::from_utf8(read(&path)?).map_err(|_| format!("{}: not UTF-8", path.display()))?;
        let stencil = tsv.strip_suffix(".tsv").unwrap_or(tsv);
        let mut title = stencil.to_owned();
        let mut found: Option<IndexFile> = None;
        for (n, line) in text.lines().enumerate() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.first() {
                // A stencil's line, or a bundled clip art file's: the title is on either.
                Some(&"stencil" | &"bundled") => {
                    if let Some(said) = fields.iter().find_map(|field| field.strip_prefix("title=")) {
                        title = said.to_owned();
                    }
                }
                Some(&"file") => {
                    let bad = || {
                        format!("{}: line {}: a `file` line is `file`, the name, the size and the SHA-256, divided by tabs", path.display(), n + 1)
                    };
                    let [_, name, bytes, sha256] = fields.as_slice() else { return Err(bad()) };
                    let bytes: u64 = if bytes.bytes().all(|b| b.is_ascii_digit()) { bytes.parse().map_err(|_| bad())? } else { return Err(bad()) };
                    if sha256.len() != 64 || !is_lower_hex(sha256) || bytes == 0 {
                        return Err(bad());
                    }
                    let own = format!("{stencil}.{}{SUFFIX}", sha256.get(..16).unwrap_or(sha256));
                    if !is_file_name(name) || *name != own {
                        return Err(format!(
                            "{}: line {}: the file `{name}` is not named `{own}`, as the generator names the file of `{stencil}`",
                            path.display(),
                            n + 1
                        ));
                    }
                    if found.is_some() {
                        return Err(format!("{}: line {}: a second file of `{stencil}`: a stencil has one", path.display(), n + 1));
                    }
                    found = Some(IndexFile {
                        stencil: stencil.to_owned(),
                        title: String::new(),
                        name: (*name).to_owned(),
                        bytes,
                        sha256: (*sha256).to_owned(),
                    });
                }
                _ => {}
            }
        }
        if let Some(mut file) = found {
            file.title = title;
            files.push(file);
        }
    }
    if files.is_empty() {
        return Err(format!("the stencil index in {} names no file", dir.display()));
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(pair) = files.windows(2).find(|pair| pair.first().map(|f| &f.name) == pair.get(1).map(|f| &f.name)) {
        let name = pair.first().map_or("", |f| f.name.as_str());
        return Err(format!("the stencil index in {} names `{name}` twice", dir.display()));
    }
    Ok(files)
}

/// The workspace's target folder, as cargo says it (`CARGO_TARGET_DIR` and the configuration count).
pub fn target_folder() -> Result<PathBuf, String> {
    crate::metadata()?.get("target_directory").and_then(|t| t.as_str()).map(PathBuf::from).ok_or_else(|| "cargo names no target folder".into())
}

/// Runs the generator, which writes the stencil files, their index and the list of its builders' modules into `dir` (`cargo xtask site --web` runs it too, for the app's `stencils/`).
pub fn generate(dir: &Path) -> Result<(), String> {
    let mut command = crate::cargo();
    command.args(["run", "--locked", "-p", GENERATOR, "--", "--out"]).arg(dir).env_remove("CRAFT_FONTS_DIR");
    crate::run(command, &format!("cargo run -p {GENERATOR} -- --out {}", dir.display()))
}

pub fn run(args: &[&str]) -> Result<(), String> {
    match parse(args)? {
        Mode::Write(Some(dir)) => {
            // The generator runs in the workspace's folder, so a folder named from another one is made whole first.
            let dir = std::path::absolute(&dir).map_err(|e| at("naming", &dir, e))?;
            generate(&dir)
        }
        Mode::Write(None) => {
            let target = target_folder()?;
            let dir = target.join("stencils");
            generate(&dir)?;
            let changed = sync_index(&dir.join(RUN_INDEX), &crate::root().join(INDEX))?;
            println!("stencils: {changed} files of {INDEX} changed");
            let folders = profile_folders(&target)?;
            install(&dir, &folders)?;
            for folder in folders {
                println!("stencils: copied into {}", folder.join("stencils").display());
            }
            Ok(())
        }
        Mode::Check => {
            let scratch = target_folder()?.join("stencils-check");
            let clear = || if scratch.exists() { fs::remove_dir_all(&scratch).map_err(|e| at("removing", &scratch, e)) } else { Ok(()) };
            clear()?;
            let (first, second) = (scratch.join("first"), scratch.join("second"));
            generate(&first)?;
            generate(&second)?;
            same_files(&first, &second)?;
            same_files(&first.join(RUN_INDEX), &second.join(RUN_INDEX))?;
            check_index(&first.join(RUN_INDEX), &crate::root().join(INDEX))?;
            println!("stencils: two runs gave the same {} files, and the committed index is what they wrote", file_names(&first)?.len());
            clear()
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;
    use std::fs;

    use super::*;

    /// An empty folder of the test's own under the temporary folder.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-stencils-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(dir: &Path, rel: &str, text: &str) {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn names(dir: &Path) -> BTreeSet<String> {
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }

    #[test]
    fn the_arguments_ask_for_a_write_or_a_check() {
        assert_eq!(parse(&[]), Ok(Mode::Write(None)));
        assert_eq!(parse(&["--out", "dist/stencils"]), Ok(Mode::Write(Some(PathBuf::from("dist/stencils")))));
        assert_eq!(parse(&["--check"]), Ok(Mode::Check));
        for wrong in [&["--out"][..], &["--out", ""], &["--check", "--out", "a"], &["--out", "a", "--check"], &["dir"]] {
            assert_eq!(parse(wrong), Err(USAGE.into()), "{wrong:?}");
        }
    }

    #[test]
    fn a_profile_folder_is_one_that_holds_a_built_program() {
        let target = scratch("profiles");
        for rel in ["debug/diacraft", "release/diacraft.exe", "x86_64-unknown-linux-gnu/release/diacraft"] {
            put(&target, rel, "program");
        }
        // No program: the command line's binary alone, a dependency's artefact, a folder called diacraft, and a file where a folder would be.
        put(&target, "web/diacraft-cli", "program");
        put(&target, "dist/deps/diacraft-0123", "artefact");
        put(&target, "other/diacraft/keep", "a folder, not a program");
        put(&target, "readme.txt", "a file, not a folder");
        let found = profile_folders(&target).unwrap();
        assert_eq!(found, [target.join("debug"), target.join("release"), target.join("x86_64-unknown-linux-gnu/release")]);
        assert_eq!(profile_folders(&target.join("nothing")).unwrap(), Vec::<PathBuf>::new(), "a target folder that is not there holds none");
        fs::remove_dir_all(&target).unwrap();
    }

    #[test]
    fn the_stencil_files_go_beside_each_program_and_no_older_one_stays() {
        let root = scratch("install");
        let from = root.join("stencils");
        put(&from, "arrows.1111111111111111.diacraft-stencil", "new");
        put(&from, "files.tsv", "the table is not a stencil file");
        let debug = root.join("debug");
        put(&debug, "stencils/arrows.0000000000000000.diacraft-stencil", "old");
        put(&debug, "stencils/readme.txt", "not ours");
        install(&from, std::slice::from_ref(&debug)).unwrap();
        assert_eq!(names(&debug.join("stencils")), BTreeSet::from(["arrows.1111111111111111.diacraft-stencil".into(), "readme.txt".into()]));
        assert_eq!(fs::read_to_string(debug.join("stencils/arrows.1111111111111111.diacraft-stencil")).unwrap(), "new");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_stale_index_is_refused_naming_each_stencil_and_the_command_that_fixes_it() {
        let root = scratch("index-check");
        let (made, held) = (root.join("made"), root.join("held"));
        for dir in [&made, &held] {
            put(dir, "_catalogue.tsv", "arrows\n");
            put(dir, "arrows.tsv", "same");
            put(dir, "basic.tsv", "same");
        }
        put(&held, "readme.md", "not a file of the index");
        assert_eq!(check_index(&made, &held), Ok(()));
        put(&held, "arrows.tsv", "<<<<<<< a merge conflict");
        put(&made, "bpmn.tsv", "new");
        put(&held, "gone.tsv", "old");
        put(&held, "_catalogue.tsv", "other");
        let why = check_index(&made, &held).unwrap_err();
        for said in [
            "stencil `arrows` is stale",
            "stencil `bpmn` is not in the committed index",
            "stencil `gone` is committed, and the tables give no such file",
            "the order of the stencils (_catalogue.tsv) is stale",
            "run `cargo xtask stencils` and commit crates/engine/stencil-index",
        ] {
            assert!(why.contains(said), "{said}: {why}");
        }
        assert!(!why.contains("`basic`"), "{why}");
        assert!(check_index(&made, &root.join("none")).unwrap_err().contains("`basic` is not in the committed index"));
        assert!(check_index(&root.join("none"), &held).unwrap_err().contains("wrote no index"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn writing_the_stencils_again_makes_the_committed_index_what_the_run_wrote() {
        let root = scratch("index-sync");
        let (made, held) = (root.join("made"), root.join("held"));
        put(&made, "_catalogue.tsv", "arrows\n");
        put(&made, "arrows.tsv", "new");
        put(&made, "basic.tsv", "same");
        put(&held, "arrows.tsv", "<<<<<<< a merge conflict");
        put(&held, "basic.tsv", "same");
        put(&held, "gone.tsv", "old");
        put(&held, "readme.md", "kept");
        assert_eq!(sync_index(&made, &held), Ok(3), "arrows written, the order written, gone taken away");
        assert_eq!(check_index(&made, &held), Ok(()));
        assert!(held.join("readme.md").is_file() && !held.join("gone.tsv").exists());
        assert_eq!(sync_index(&made, &held), Ok(0), "a second run changes nothing");
        assert!(sync_index(&root.join("none"), &held).is_err(), "a run that wrote no index takes nothing away");
        assert!(held.join("arrows.tsv").is_file());
        fs::remove_dir_all(&root).unwrap();
    }

    /// A `file` line of the stencil `id` for `bytes`, and the name it gives.
    fn file_line(id: &str, bytes: &[u8]) -> (String, String) {
        let digest = crate::sha256(bytes);
        let name = format!("{id}.{}.diacraft-stencil", &digest[..16]);
        (format!("file\t{name}\t{}\t{digest}\n", bytes.len()), name)
    }

    #[test]
    fn the_index_names_each_stencil_file_by_its_name_size_and_digest_with_its_stencils_title() {
        let root = scratch("index-files");
        let (arrows, arrows_name) = file_line("arrows", b"arrow file");
        let (crops, crops_name) = file_line("crops-flowers", b"flowers file");
        let (audit, audit_name) = file_line("audit", b"audit file");
        put(&root, "arrows.tsv", &format!("# the index\nstencil\tarrows\ttitle=Arrow Shapes\tfolder=flowchart\n{arrows}part\tarrows.right\t1\t1\n"));
        put(&root, "crops-flowers.tsv", &format!("# the index\nbundled\tcrops-flowers\ttitle=Flowers\tshown=13\n{crops}"));
        put(&root, "audit.tsv", &format!("# the index\nstencil\taudit\n{audit}"));
        put(&root, "basic.tsv", "# the index\nstencil\tbasic\ttitle=Basic Shapes\n");
        put(&root, "_catalogue.tsv", "# the order\narrows\nbasic\ncrops-flowers\n");
        put(&root, "readme.md", "file\tnot.0123456789abcdef.diacraft-stencil\t1\tnot read: not a .tsv\n");
        let files = index_files(&root).unwrap();
        assert_eq!(files.len(), 3, "the basic set has no file: {files:?}");
        assert_eq!(
            files[0],
            IndexFile { stencil: "arrows".into(), title: "Arrow Shapes".into(), name: arrows_name, bytes: 10, sha256: crate::sha256(b"arrow file") }
        );
        assert_eq!(
            (files[1].stencil.as_str(), files[1].title.as_str(), files[1].name.as_str()),
            ("audit", "audit", audit_name.as_str()),
            "no title: the id"
        );
        assert_eq!(
            (files[2].stencil.as_str(), files[2].title.as_str(), files[2].name.as_str()),
            ("crops-flowers", "Flowers", crops_name.as_str()),
            "a bundled clip art file's title is on its `bundled` line"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_index_with_a_line_that_is_no_file_a_name_that_is_not_the_stencils_or_no_file_is_refused_in_words() {
        let good = file_line("arrows", b"arrow file").0;
        let digest = crate::sha256(b"arrow file");
        for (text, said) in [
            (format!("file\tarrows.{}.diacraft-stencil\t10\n", &digest[..16]), "a `file` line is `file`, the name, the size and the SHA-256"),
            (format!("file\tarrows.{}.diacraft-stencil\tten\t{digest}\n", &digest[..16]), "a `file` line is"),
            (format!("file\tarrows.{}.diacraft-stencil\t0\t{digest}\n", &digest[..16]), "a `file` line is"),
            (format!("file\tarrows.{}.diacraft-stencil\t10\t{}\n", &digest[..16], digest.to_uppercase()), "a `file` line is"),
            (format!("file\tarrows.0000000000000000.diacraft-stencil\t10\t{digest}\n"), "is not named `arrows."),
            (format!("file\tother.{}.diacraft-stencil\t10\t{digest}\n", &digest[..16]), "is not named `arrows."),
            (format!("file\t../arrows.{}.diacraft-stencil\t10\t{digest}\n", &digest[..16]), "is not named"),
            (format!("{good}{good}"), "a second file of `arrows`"),
        ] {
            let root = scratch("index-bad");
            put(&root, "arrows.tsv", &format!("stencil\tarrows\n{text}"));
            let why = index_files(&root).unwrap_err();
            assert!(why.contains(said), "{text:?}: {why}");
            fs::remove_dir_all(&root).unwrap();
        }
        let root = scratch("index-none");
        put(&root, "basic.tsv", "stencil\tbasic\n");
        assert!(index_files(&root).unwrap_err().contains("names no file"));
        assert!(index_files(&root.join("gone")).unwrap_err().contains("is not a folder"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_stencil_file_name_is_the_generators_shape_and_nothing_that_could_leave_a_folder() {
        for good in [
            "arrows.0123456789abcdef.diacraft-stencil",
            "crops-flowers.0123456789abcdef.diacraft-stencil",
            "uml_class.0123456789abcdef.diacraft-stencil",
        ] {
            assert!(is_file_name(good), "{good}");
        }
        for bad in [
            "arrows.diacraft-stencil",
            "arrows.0123456789ABCDEF.diacraft-stencil",
            "arrows.0123456789abcde.diacraft-stencil",
            ".0123456789abcdef.diacraft-stencil",
            "../a.0123456789abcdef.diacraft-stencil",
            "a/b.0123456789abcdef.diacraft-stencil",
            "Arrows.0123456789abcdef.diacraft-stencil",
            "arrows.0123456789abcdef.vssx",
        ] {
            assert!(!is_file_name(bad), "{bad}");
        }
        assert!(!is_file_name(&format!("{}.0123456789abcdef.diacraft-stencil", "a".repeat(120))), "too long for the browser's fetch");
    }

    #[test]
    fn the_repositorys_index_names_more_than_two_hundred_and_fifty_files() {
        let files = index_files(&crate::root().join(INDEX)).unwrap();
        assert!(files.len() > 250, "{}", files.len());
        assert!(files.iter().all(|f| f.title != f.stencil), "every stencil of the index has a title of its own, the bundled clip art files too");
    }

    #[test]
    fn two_folders_are_the_same_only_with_the_same_files_and_bytes() {
        let root = scratch("same");
        let (a, b) = (root.join("a"), root.join("b"));
        for dir in [&a, &b] {
            put(dir, "one", "1");
            put(dir, "two", "2");
        }
        assert_eq!(same_files(&a, &b), Ok(()));
        put(&b, "two", "other");
        put(&b, "three", "3");
        put(&a, "four", "4");
        let why = same_files(&a, &b).unwrap_err();
        assert!(
            why.contains("two: other bytes") && why.contains("three: only in the second run") && why.contains("four: only in the first run"),
            "{why}"
        );
        assert!(!why.contains("one:"), "{why}");
        assert!(same_files(&a, &root.join("none")).is_err(), "a folder that is not there is not the same");
        let empty = root.join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(same_files(&empty, &empty).is_err(), "a run that wrote nothing proves nothing");
        fs::remove_dir_all(&root).unwrap();
    }
}
