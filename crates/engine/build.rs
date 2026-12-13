//! Packs the stencil index (of the stencils-on-demand design): the files `stencil-index/*.tsv` that `cargo xtask stencils` writes, each checked with the reader the engine uses
//! (`src/stencil/index/format.rs`, compiled here by its path), joined in the order `_catalogue.tsv` gives and deflated into `$OUT_DIR/stencil-index.bin`.
//!
//! A file that is missing, one the order does not name and one that cannot be read (a merge conflict) stop the build, with the command that writes the index again. A build with the
//! `stencil-tables` feature, which the generator is built with, warns instead and packs nothing, so that the generator can be built to write the index.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

#[path = "src/stencil/index/format.rs"]
mod format;

use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

const FOLDER: &str = "stencil-index";
const COMMAND: &str = "run `cargo xtask stencils` and commit what it writes";

fn read(folder: &Path, name: &str) -> Result<String, String> {
    std::fs::read_to_string(folder.join(name)).map_err(|e| format!("{FOLDER}/{name}: {e}"))
}

/// The files of the folder, checked and in order.
fn files(folder: &Path) -> Result<Vec<(String, String)>, String> {
    let order = format::parse_order(&read(folder, format::ORDER_FILE)?).map_err(|why| format!("{FOLDER}/{}: {why}", format::ORDER_FILE))?;
    let mut names: HashSet<String> = HashSet::from([format::ORDER_FILE.to_owned()]);
    let mut found = Vec::with_capacity(order.len());
    for id in order {
        let name = format!("{id}{}", format::EXTENSION);
        let text = read(folder, &name)?;
        let stencil = format::parse(&text).map_err(|why| format!("{FOLDER}/{name}: {why}"))?;
        if stencil.id != id {
            return Err(format!("{FOLDER}/{name}: it holds the stencil `{}`", stencil.id));
        }
        names.insert(name);
        found.push((id, text));
    }
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{FOLDER}: {e}"))?;
    for entry in entries {
        let name = entry.map_err(|e| format!("{FOLDER}: {e}"))?.file_name().to_string_lossy().into_owned();
        if name.ends_with(format::EXTENSION) && !names.contains(&name) {
            return Err(format!("{FOLDER}/{name}: {} does not name it", format::ORDER_FILE));
        }
    }
    Ok(found)
}

fn packed(folder: &Path) -> Result<Vec<u8>, String> {
    let pack = format::pack(&files(folder)?);
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    out.write_all(pack.as_bytes()).and_then(|()| out.finish()).map_err(|e| format!("the pack could not be written: {e}"))
}

fn main() {
    println!("cargo::rerun-if-changed={FOLDER}");
    println!("cargo::rerun-if-changed=src/stencil/index/format.rs");
    println!("cargo::rerun-if-changed=build.rs");
    // OUT_DIR is always set by cargo for a build script; without it nothing can be written, which is an error to show.
    let Some(out) = std::env::var_os("OUT_DIR") else {
        println!("cargo::error=OUT_DIR is not set");
        return;
    };
    let generating = std::env::var_os("CARGO_FEATURE_STENCIL_TABLES").is_some();
    let bytes = packed(Path::new(FOLDER)).unwrap_or_else(|why| {
        // A newline would end the line early and let the rest be read as another directive.
        let why = why.replace(['\n', '\r'], " ");
        if generating {
            println!("cargo::warning=the stencil index cannot be read, so this build reads the tables instead; {COMMAND}: {why}");
        } else {
            println!("cargo::error=the stencil index cannot be read; {COMMAND}: {why}");
        }
        Vec::new()
    });
    let out = PathBuf::from(out).join("stencil-index.bin");
    if let Err(e) = std::fs::write(&out, bytes) {
        println!("cargo::error=writing {}: {e}", out.display());
    }
}
