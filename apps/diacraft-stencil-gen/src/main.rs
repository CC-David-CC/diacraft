//! `diacraft-stencil-gen --out <DIR>`: writes the pre-built stencil files (of the stencils-on-demand design) and the table of them into a folder, the stencil index into
//! its folder `index`, and the list of the modules a shipped program leaves out (`builders.txt`), which `cargo xtask site --web` holds the web module to. Run by `cargo xtask stencils`, which copies the index into `crates/engine/stencil-index/`. It is no program of a person's and is never shipped.
//!
//! `diacraft-stencil-gen previews ...`: draws the pictures of the templates on the New screen from their recipes ([`previews`]), run by `cargo xtask previews`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod output;
mod previews;

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diacraft_engine::stencil::{files, index};

const USAGE: &str = "usage: diacraft-stencil-gen --out <DIR>";

/// The folder the arguments name: `--out <DIR>` and nothing else.
fn folder(args: &[OsString]) -> Result<PathBuf, String> {
    match args {
        [flag, dir] if flag == "--out" && !dir.is_empty() => Ok(PathBuf::from(dir)),
        _ => Err(USAGE.to_owned()),
    }
}

/// Writes into `dir` the files of the stencils `stencil_ids`, and into its folder [`output::INDEX_FOLDER`] the index of the stencils `index_ids`, which says each of those files.
fn generate(dir: &Path, stencil_ids: &[&str], index_ids: &[&str]) -> Result<output::Written, String> {
    let mut parts: HashMap<&'static str, Vec<files::Part>> = HashMap::new();
    let written = output::write_into(dir, stencil_ids, |id| {
        let file = files::build(id)?;
        parts.insert(file.id, file.parts);
        Ok(file.bytes)
    })?;
    let text = |id: &str| index::write::stencil_text(id, written.facts.get(id), parts.get(id).map_or(&[][..], Vec::as_slice));
    output::write_index(&dir.join(output::INDEX_FOLDER), index_ids, &index::write::order_text()?, text)?;
    output::write_builders(dir)?;
    Ok(written)
}

fn run(args: &[OsString]) -> Result<String, String> {
    let dir = folder(args)?;
    let ids = index::write::ids();
    let written = generate(&dir, &files::ids(), &ids)?;
    Ok(format!("{} stencil files, {} bytes, and the index of {} stencils, in {}", written.files, written.bytes, ids.len(), dir.display()))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let result = match args.split_first() {
        Some((first, rest)) if first == "previews" => previews::run(rest),
        _ => run(&args),
    };
    match result {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn the_index_says_each_file_by_its_name_size_and_digest_and_which_part_each_master_reads() {
        let dir = std::env::temp_dir().join(format!("diacraft-stencil-gen-{}-index-run", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let written = generate(&dir, &["arrows"], &["basic", "arrows"]).unwrap();
        let facts = &written.facts["arrows"];
        let index = dir.join(output::INDEX_FOLDER);
        let arrows = std::fs::read_to_string(index.join("arrows.tsv")).unwrap();
        assert!(arrows.contains(&format!("\nfile\t{}\t{}\t{}\n", facts.name, facts.bytes, facts.sha256)), "{arrows}");
        assert_eq!(std::fs::metadata(dir.join(&facts.name)).unwrap().len(), facts.bytes);
        assert!(arrows.contains("\npart\tarrows.simple\t"), "{arrows}");
        let basic = std::fs::read_to_string(index.join("basic.tsv")).unwrap();
        assert!(basic.starts_with("# ") && basic.contains("\nstencil\tbasic\t"), "{basic}");
        assert!(!basic.contains("\nfile\t") && !basic.contains("\npart\t"), "the basic set has no file");
        let order = std::fs::read_to_string(index.join("_catalogue.tsv")).unwrap();
        assert!(order.contains("\nbasic\n") && order.contains("\narrows\n"), "{order}");
        assert_eq!(
            std::fs::read_to_string(dir.join(output::BUILDERS_NAME)).unwrap(),
            output::builders_text(),
            "the list of the builders' modules is beside the files"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_arguments_name_one_folder_and_nothing_else() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(folder(&args(&["--out", "here"])).unwrap(), PathBuf::from("here"));
        for wrong in [&[][..], &["--out"], &["here"], &["--out", ""], &["--out", "a", "b"], &["--check", "a"]] {
            assert_eq!(folder(&args(wrong)).unwrap_err(), USAGE, "{wrong:?}");
        }
    }
}
