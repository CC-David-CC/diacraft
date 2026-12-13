//! `cargo xtask previews [--check]`: the pictures of the templates on the New screen, drawn from their recipes by the generator
//! `apps/diacraft-stencil-gen` (`previews`), which this runs through cargo (xtask depends on no engine crate).
//!
//! * With no flag: **the one command that writes the pictures again**: each recipe of [`RECIPES`] drawn into `<template>.png` of [`PICTURES`], the pictures no
//!   recipe draws taken away, and the table the window reads them from, [`TABLE`], written. Run it after a change of a recipe, and commit the folder and the
//!   table. It refuses, writing nothing, when the pictures together pass the cap of the generator (600,000 bytes).
//! * `--check`: writes nothing, and fails, naming each, on a picture that is missing or stale (another picture than its recipe draws, within a shade of the
//!   renderer's soft edges), a picture no recipe draws, a table that is not the recipes' (a changed recipe has another digest), and pictures past the cap. A
//!   step of `ci`.
//!
//! The generator is built with no `CRAFT_FONTS_DIR`, as for `stencils`: the pictures draw no words, and nothing else of them depends on the machine's fonts.

use std::path::Path;

const USAGE: &str = "usage: cargo xtask previews [--check]";
/// The generator's package.
const GENERATOR: &str = "diacraft-stencil-gen";
/// The recipes, from the repository root: beside the template catalogue.
pub const RECIPES: &str = "crates/engine/src/template/previews.txt";
/// The folder of the pictures, from the repository root.
pub const PICTURES: &str = "crates/ui-egui/previews";
/// The table the window reads the pictures from, from the repository root.
pub const TABLE: &str = "crates/ui-egui/src/template_previews/table.rs";

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Write,
    Check,
}

/// The mode the arguments name.
pub fn parse(args: &[&str]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Write),
        ["--check"] => Ok(Mode::Check),
        _ => Err(USAGE.into()),
    }
}

/// The arguments the generator is run with for `mode`, the repository at `root`.
pub fn generator_args(root: &Path, mode: &Mode) -> Vec<String> {
    let at = |rel: &str| root.join(rel).display().to_string();
    let folder = match mode {
        Mode::Write => "--out",
        Mode::Check => "--check",
    };
    ["previews", "--recipes", &at(RECIPES), folder, &at(PICTURES), "--table", &at(TABLE)].iter().map(|s| (*s).to_owned()).collect()
}

pub fn run(args: &[&str]) -> Result<(), String> {
    let mode = parse(args)?;
    let mut command = crate::cargo();
    command.args(["run", "--locked", "-p", GENERATOR, "--"]).args(generator_args(&crate::root(), &mode)).env_remove("CRAFT_FONTS_DIR");
    let what = match mode {
        Mode::Write => format!("cargo run -p {GENERATOR} -- previews (writes {PICTURES} and {TABLE})"),
        Mode::Check => format!("cargo run -p {GENERATOR} -- previews --check {PICTURES}"),
    };
    crate::run(command, &what)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn the_arguments_ask_for_a_write_or_a_check() {
        assert_eq!(parse(&[]), Ok(Mode::Write));
        assert_eq!(parse(&["--check"]), Ok(Mode::Check));
        for wrong in [&["--out", "dir"][..], &["--check", "--check"], &["check"], &["--write"]] {
            assert_eq!(parse(wrong), Err(USAGE.into()), "{wrong:?}");
        }
    }

    #[test]
    fn the_generator_is_told_the_recipes_the_pictures_and_the_table() {
        let root = Path::new("/repo");
        assert_eq!(
            generator_args(root, &Mode::Write),
            [
                "previews",
                "--recipes",
                "/repo/crates/engine/src/template/previews.txt",
                "--out",
                "/repo/crates/ui-egui/previews",
                "--table",
                "/repo/crates/ui-egui/src/template_previews/table.rs"
            ]
        );
        assert_eq!(generator_args(root, &Mode::Check)[3], "--check");
    }

    /// The table sits two folders under the crate, so its `include_bytes!` paths start `../../previews/`: the paths of the constants must keep it so.
    #[test]
    fn the_table_is_two_folders_below_the_crate_that_holds_the_pictures() {
        let crate_dir = Path::new(PICTURES).parent().unwrap();
        assert_eq!(Path::new(TABLE).parent().unwrap().parent().unwrap().parent().unwrap(), crate_dir);
    }
}
