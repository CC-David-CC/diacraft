//! `diacraft-stencil-gen previews ...`: the pictures of the templates on the New screen, drawn once when they are made and kept as
//! files, from the recipes of `crates/engine/src/template/previews.txt`. Run by `cargo xtask previews`, which names the folders.
//!
//! * `previews --recipes <FILE> --out <DIR> --table <FILE>`: draws every recipe ([`draw`]), writes each template's picture as `<DIR>/<template>.png`
//!   ([`picture`]), takes away the other `.png` files of `DIR`, and writes the table the window reads them from (`<FILE>`, Rust: the template, the digest of
//!   its recipe and the file). Refuses, writing nothing, when the files together pass [`MAX_TOTAL_BYTES`].
//! * `... --only <id>[,<id>...]` draws only those recipes and writes only their pictures (no table, nothing taken away): for the author of a recipe.
//! * `... --sheet <FILE>` also writes the pictures drawn side by side into one PNG, to look at; `... --pages <DIR>` writes, for each recipe drawn, the page
//!   whole with its words and a line every inch (`<template>-page.png`), `document.inspect` of it (`<template>-inspect.json`) and the masters of the
//!   template's stencils (`<template>-masters.txt`): what the author of a recipe works from.
//! * `previews --recipes <FILE> --check <DIR> --table <FILE>` writes nothing and fails, naming each, on a picture that is missing, one that is not the picture
//!   its recipe draws (within a shade: `picture::same_picture`), a `.png` of `DIR` that is no recipe's, a table that is not the one the recipes make (a recipe
//!   whose text changed has another digest), and files past the cap.

mod draw;
mod picture;
mod recipe;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use picture::FILE;

const USAGE: &str = "usage: diacraft-stencil-gen previews --recipes <FILE> (--out <DIR> --table <FILE> [--only <ID>[,<ID>...]] [--sheet <FILE>] [--pages <DIR>] | --check <DIR> --table <FILE>)";

/// The most bytes all the pictures may take together: the browser downloads them with the program (owner's cap).
pub const MAX_TOTAL_BYTES: usize = 600_000;

/// What changes every picture when it changes, and so is part of each recipe's digest: the generator's way of drawing and its sizes.
const DRAWN_BY: &str = "previews 1: words left out, 112x70 and 224x140 on #EFE9DC, 64 colours";

/// How many hex digits of a recipe's SHA-256 the table keeps.
const DIGEST_DIGITS: usize = 16;

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
enum Mode {
    Write { out: PathBuf, only: Option<Vec<String>>, sheet: Option<PathBuf>, pages: Option<PathBuf> },
    Check { dir: PathBuf },
}

#[derive(Debug, PartialEq, Eq)]
struct Args {
    recipes: PathBuf,
    table: PathBuf,
    mode: Mode,
}

fn parse_args(args: &[OsString]) -> Result<Args, String> {
    let (mut recipes, mut table, mut out, mut check, mut only, mut sheet, mut pages) = (None, None, None, None, None, None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().filter(|v| !v.is_empty()).ok_or(USAGE)?;
        let slot = match flag.to_str() {
            Some("--recipes") => &mut recipes,
            Some("--table") => &mut table,
            Some("--out") => &mut out,
            Some("--check") => &mut check,
            Some("--only") => &mut only,
            Some("--sheet") => &mut sheet,
            Some("--pages") => &mut pages,
            _ => return Err(USAGE.to_owned()),
        };
        if slot.replace(PathBuf::from(value)).is_some() {
            return Err(USAGE.to_owned());
        }
    }
    let (Some(recipes), Some(table)) = (recipes, table) else { return Err(USAGE.to_owned()) };
    let mode = match (out, check) {
        (Some(out), None) => {
            let only = only.map(|ids| ids.to_string_lossy().split(',').map(str::to_owned).filter(|id| !id.is_empty()).collect());
            Mode::Write { out, only, sheet, pages }
        }
        (None, Some(dir)) if only.is_none() && sheet.is_none() && pages.is_none() => Mode::Check { dir },
        _ => return Err(USAGE.to_owned()),
    };
    Ok(Args { recipes, table, mode })
}

/// One template's picture as made: the template, the digest of its recipe and the PNG.
struct Made {
    template: String,
    digest: String,
    png: Vec<u8>,
}

/// The digest the table keeps of a recipe: its template, its text and [`DRAWN_BY`].
fn digest_of(recipe: &recipe::Recipe) -> String {
    let bytes = Sha256::digest(format!("{DRAWN_BY}\n{}\n{}", recipe.template, recipe.text));
    bytes.iter().map(|b| format!("{b:02x}")).collect::<String>().chars().take(DIGEST_DIGITS).collect()
}

/// Draws one recipe into its file.
fn make(recipe: &recipe::Recipe) -> Result<Made, String> {
    let drawing = draw::make(recipe)?;
    let pictures = draw::pictures(&drawing).map_err(|e| format!("{}: {e}", recipe.template))?;
    let png = picture::encode(&pictures).map_err(|e| format!("{}: {e}", recipe.template))?;
    Ok(Made { template: recipe.template.clone(), digest: digest_of(recipe), png })
}

/// The table the window reads the pictures from: Rust, generated, one row for each picture in the order of the recipes. `folder` is how the table's own
/// folder names the pictures' folder.
fn table_text(made: &[Made], folder: &str) -> String {
    let mut text = String::from(
        "//! The pictures of the templates on the New screen, by template: generated by `cargo xtask previews` from the recipes of\n\
         //! `crates/engine/src/template/previews.txt`. Do not edit: change a recipe and run `cargo xtask previews` again.\n\
         \n\
         /// Each template's picture: the template's id, the digest of the recipe it was drawn from (which `cargo xtask previews --check` compares) and its PNG.\n\
         #[rustfmt::skip]\n\
         pub(super) const PREVIEWS: &[(&str, &str, &[u8])] = &[\n",
    );
    for m in made {
        text.push_str(&format!("    (\"{0}\", \"{1}\", include_bytes!(\"{folder}/{0}.png\")),\n", m.template, m.digest));
    }
    text.push_str("];\n");
    text
}

/// How the table's folder names the pictures' folder: the path from one to the other, through their nearest common folder.
fn relative(from_folder: &Path, to: &Path) -> Result<String, String> {
    let absolute = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
    let (from, to) = (absolute(from_folder)?, absolute(to)?);
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = std::iter::repeat_n("..".to_owned(), a.len() - common).collect();
    parts.extend(b.iter().skip(common).map(|c| c.as_os_str().to_string_lossy().into_owned()));
    Ok(parts.join("/"))
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(());
    }
    craft_atomic::atomic_write(path, bytes).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// The names of the `.png` files of `dir`, sorted; none where there is no such folder.
fn pngs_in(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("reading {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("reading {}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".png") && entry.path().is_file() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

fn total(made: &[Made]) -> usize {
    made.iter().map(|m| m.png.len()).sum()
}

/// Fails when the pictures together pass the cap, naming the largest.
fn within_cap(made: &[Made]) -> Result<(), String> {
    let all = total(made);
    if all <= MAX_TOTAL_BYTES {
        return Ok(());
    }
    let largest =
        made.iter().max_by_key(|m| m.png.len()).map(|m| format!(" (the largest: {}, {} bytes)", m.template, m.png.len())).unwrap_or_default();
    Err(format!("the pictures take {all} bytes together, past the cap of {MAX_TOTAL_BYTES}{largest}"))
}

/// The pictures in `made` compared with the files of `dir` and the table `table` holds: each fault in words, in the order of the recipes, then the files no
/// recipe made. Empty when the folder and the table are what the recipes make.
fn faults(made: &[Made], dir: &Path, table: &str, table_wanted: &str) -> Result<Vec<String>, String> {
    let mut faults = Vec::new();
    for m in made {
        let path = dir.join(format!("{}.png", m.template));
        if !path.is_file() {
            faults.push(format!("`{}`: no picture ({} is missing)", m.template, path.display()));
            continue;
        }
        if let Err(why) = picture::same_picture(&read(&path)?, &m.png) {
            faults.push(format!("`{}`: the picture is stale: {why}", m.template));
        }
    }
    for name in pngs_in(dir)? {
        if !made.iter().any(|m| format!("{}.png", m.template) == name) {
            faults.push(format!("{name} is no recipe's picture"));
        }
    }
    if table != table_wanted {
        let stale: Vec<&str> =
            made.iter().filter(|m| !table.contains(&format!("(\"{}\", \"{}\",", m.template, m.digest))).map(|m| m.template.as_str()).collect();
        if stale.is_empty() {
            faults.push("the table is not the one the recipes make".to_owned());
        } else {
            faults.push(format!("the table is not the one the recipes make: the recipe of {} is not the one drawn", stale.join(", ")));
        }
    }
    if let Err(why) = within_cap(made) {
        faults.push(why);
    }
    Ok(faults)
}

/// A sheet of the pictures side by side, four to a row, each picture at twice the tile's size over the one at the tile's size, on grey: for a person to look at.
fn sheet(made: &[Made]) -> Result<Vec<u8>, String> {
    const GAP: u32 = 12;
    const COLUMNS: u32 = 4;
    let rows = u32::try_from(made.len().div_ceil(COLUMNS as usize)).map_err(|_| "too many pictures")?.max(1);
    let mut whole = picture::Rgb::filled(COLUMNS * (FILE.0 + GAP) + GAP, rows * (FILE.1 + GAP) + GAP, [0x80, 0x80, 0x80]);
    for (n, m) in made.iter().enumerate() {
        let one = picture::decode(&m.png).ok_or_else(|| format!("{}: the picture does not read", m.template))?;
        let n = u32::try_from(n).map_err(|_| "too many pictures")?;
        whole.put(&one, GAP + (n % COLUMNS) * (FILE.0 + GAP), GAP + (n / COLUMNS) * (FILE.1 + GAP));
    }
    rgb_png(&whole)
}

/// A PNG of all the colours of `picture`, for a person to look at.
fn rgb_png(picture: &picture::Rgb) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&picture.pixels.concat()).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub fn run(args: &[OsString]) -> Result<String, String> {
    let args = parse_args(args)?;
    let text = String::from_utf8(read(&args.recipes)?).map_err(|_| format!("{} is not UTF-8", args.recipes.display()))?;
    let recipes = recipe::parse(&text).map_err(|e| format!("{}: {e}", args.recipes.display()))?;
    let table_folder = args.table.parent().unwrap_or(Path::new("."));
    match args.mode {
        Mode::Write { out, only, sheet: sheet_path, pages } => {
            let chosen: Vec<&recipe::Recipe> = match &only {
                Some(ids) => {
                    if let Some(missing) = ids.iter().find(|id| !recipes.iter().any(|r| &r.template == *id)) {
                        return Err(format!("no recipe for `{missing}`"));
                    }
                    recipes.iter().filter(|r| ids.contains(&r.template)).collect()
                }
                None => recipes.iter().collect(),
            };
            if let Some(dir) = &pages {
                fs::create_dir_all(dir).map_err(|e| format!("making {}: {e}", dir.display()))?;
                for r in &chosen {
                    let (page, inspect, masters) = draw::pages(r)?;
                    write(&dir.join(format!("{}-page.png", r.template)), &rgb_png(&page)?)?;
                    write(&dir.join(format!("{}-inspect.json", r.template)), inspect.as_bytes())?;
                    write(&dir.join(format!("{}-masters.txt", r.template)), masters.as_bytes())?;
                }
            }
            let made = chosen.into_iter().map(make).collect::<Result<Vec<_>, _>>()?;
            fs::create_dir_all(&out).map_err(|e| format!("making {}: {e}", out.display()))?;
            if only.is_none() {
                within_cap(&made)?;
                for name in pngs_in(&out)? {
                    if !made.iter().any(|m| format!("{}.png", m.template) == name) {
                        let path = out.join(&name);
                        fs::remove_file(&path).map_err(|e| format!("removing {}: {e}", path.display()))?;
                    }
                }
            }
            for m in &made {
                write(&out.join(format!("{}.png", m.template)), &m.png)?;
            }
            if only.is_none() {
                write(&args.table, table_text(&made, &relative(table_folder, &out)?).as_bytes())?;
            }
            if let Some(path) = sheet_path {
                write(&path, &sheet(&made)?)?;
            }
            let sizes: Vec<String> = made.iter().map(|m| format!("{} {}", m.template, m.png.len())).collect();
            Ok(format!("{} pictures, {} bytes in all, in {}: {}", made.len(), total(&made), out.display(), sizes.join(", ")))
        }
        Mode::Check { dir } => {
            let made = recipes.iter().map(make).collect::<Result<Vec<_>, _>>()?;
            let table = fs::read_to_string(&args.table).unwrap_or_default();
            let wanted = table_text(&made, &relative(table_folder, &dir)?);
            let faults = faults(&made, &dir, &table, &wanted)?;
            if faults.is_empty() {
                return Ok(format!("previews: the {} pictures ({} bytes) and their table are what the recipes draw", made.len(), total(&made)));
            }
            Err(format!(
                "the templates' pictures are not what their recipes draw:\n{}\nTo fix it, run `cargo xtask previews` and commit the pictures and the table.",
                faults.join("\n")
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// An empty folder of the test's own under the temporary folder.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("diacraft-previews-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    /// The recipes of the repository.
    fn committed() -> Vec<recipe::Recipe> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/engine/src/template/previews.txt");
        recipe::parse(&fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn the_arguments_ask_for_a_write_or_a_check() {
        let write = parse_args(&os(&["--recipes", "r.txt", "--out", "p", "--table", "t.rs"])).unwrap();
        assert_eq!(write.mode, Mode::Write { out: "p".into(), only: None, sheet: None, pages: None });
        let some = parse_args(&os(&["--recipes", "r.txt", "--out", "p", "--table", "t.rs", "--only", "a,b", "--sheet", "s.png", "--pages", "look"]))
            .unwrap();
        assert_eq!(
            some.mode,
            Mode::Write { out: "p".into(), only: Some(vec!["a".into(), "b".into()]), sheet: Some("s.png".into()), pages: Some("look".into()) }
        );
        let check = parse_args(&os(&["--check", "p", "--table", "t.rs", "--recipes", "r.txt"])).unwrap();
        assert_eq!((check.mode, check.recipes, check.table), (Mode::Check { dir: "p".into() }, "r.txt".into(), "t.rs".into()));
        for wrong in [
            &["--recipes", "r", "--table", "t"][..],
            &["--recipes", "r", "--out", "p"],
            &["--recipes", "r", "--out", "p", "--check", "p", "--table", "t"],
            &["--recipes", "r", "--check", "p", "--table", "t", "--only", "a"],
            &["--recipes", "r", "--check", "p", "--table", "t", "--pages", "a"],
            &["--recipes", "r", "--out", "p", "--table", "t", "--out", "q"],
            &["--recipes", "r", "--out", "", "--table", "t"],
            &["--recipes", "r", "--out", "p", "--table"],
            &["--other", "x"],
        ] {
            assert_eq!(parse_args(&os(wrong)), Err(USAGE.to_owned()), "{wrong:?}");
        }
    }

    /// A drawing of a template with words in its shapes is drawn with none: the renderer lays out no text, where the same drawing drawn with its words lays out
    /// some, and the picture is the template's own paper and shapes.
    #[test]
    fn a_recipe_is_drawn_with_no_words() {
        let recipes = recipe::parse(
            "template basic_flowchart\ndrop start terminator 2 7\ndrop step process 2 5.5\nlink start step\n\
             run shape.set_text {\"id\": \"@step\", \"text\": \"Words that are not drawn\"}\n",
        )
        .unwrap();
        let drawing = draw::make(&recipes[0]).unwrap();
        let mut with_words = draw::renderer();
        with_words.set_words(true);
        let ink = draw::ink_box(&mut with_words, &drawing.doc, drawing.page).unwrap();
        draw::picture(&mut with_words, &drawing.doc, drawing.page, ink, picture::TWICE, 8).unwrap();
        assert!(with_words.texts_laid_out() > 0, "the control: the drawing has words");
        let file = draw::pictures(&drawing).unwrap();
        assert_eq!((file.width, file.height), FILE);
        let mut silent = draw::renderer();
        let ink = draw::ink_box(&mut silent, &drawing.doc, drawing.page).unwrap();
        let twice = draw::picture(&mut silent, &drawing.doc, drawing.page, ink, picture::TWICE, 8).unwrap();
        assert_eq!(silent.texts_laid_out(), 0, "no text is laid out");
        assert_eq!(twice.pixels[0], draw::PAPER, "the corner is the frame's paper");
        let drawn = twice.pixels.iter().filter(|p| **p != draw::PAPER).count();
        assert!(drawn > twice.pixels.len() / 20, "the shapes are drawn: {drawn} pixels");
    }

    /// A calendar dropped takes today's date from the session's clock, which the generator pins: the month it shows is the one of [`draw::MADE_AT`] whatever
    /// day the picture is made on.
    #[test]
    fn the_drawings_are_made_on_a_pinned_day() {
        let recipes = recipe::parse("template calendar\ndrop month calendar.month 4 4\n").unwrap();
        let drawing = draw::make(&recipes[0]).unwrap();
        let units = diacraft_engine::template::find("calendar").unwrap().first.units.word();
        let mut s = diacraft_engine::Session::new();
        s.pin_clock(Some(draw::MADE_AT));
        s.execute("file.new", &serde_json::json!({ "template": "calendar", "units": units })).unwrap();
        s.execute("shape.drop", &serde_json::json!({ "master": "calendar.month", "stencil": "calendar", "page": 1, "x": 4, "y": 4 })).unwrap();
        // Drawn with its words, the month's name and days are those of the day the drawing was made on.
        let shown = |doc: &diacraft_engine::doc::Document| {
            let mut renderer = diacraft_render::Renderer::new();
            let view = diacraft_render::View::fit_page(doc, 1, 10.0).unwrap();
            renderer.render(doc, 1, &view).rgba_premul
        };
        assert!(shown(&drawing.doc) == shown(s.document().unwrap()), "the recipe's month is the month of the pinned day");
    }

    #[test]
    fn a_master_of_another_stencil_and_a_template_not_listed_are_refused() {
        let other = recipe::parse("template basic_flowchart\ndrop a crows-foot.entity 2 2\n").unwrap();
        assert!(draw::make(&other[0]).err().unwrap().contains("is no master of the template's stencils"));
        let unknown = recipe::parse("template no_such_template\ndrop a process 2 2\n").unwrap();
        assert!(draw::make(&unknown[0]).err().unwrap().contains("is not a template the catalogue lists"));
        let refused = recipe::parse("template basic_flowchart\ndrop a process 2 2\nrun shape.size {\"ids\": [\"@b\"]}\n").unwrap();
        assert!(draw::make(&refused[0]).err().unwrap().contains("step 2: `\"@b\"]}` names no shape"));
    }

    /// Every recipe of the repository is for a template the catalogue lists, places between one and twelve masters (a Gantt chart's frame builds its own
    /// rows and bars), all of its own stencils, and makes its drawing.
    #[test]
    fn every_committed_recipe_makes_its_drawing_from_its_own_masters() {
        let recipes = committed();
        assert!(!recipes.is_empty());
        for r in &recipes {
            let masters = draw::masters_of(r);
            assert!((1..=12).contains(&masters.len()), "{}: {} masters", r.template, masters.len());
            draw::make(r).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    /// The check fails on a picture that is missing, one that is stale, a file that is no recipe's and a table whose digest is another recipe's; it passes on
    /// the folder a write made.
    #[test]
    fn the_check_names_a_missing_a_stale_and_a_left_over_picture_and_a_stale_table() {
        let dir = scratch("check");
        let paper = picture::encode(&picture::Rgb::filled(FILE.0, FILE.1, draw::PAPER)).unwrap();
        let mut boxed = picture::Rgb::filled(FILE.0, FILE.1, draw::PAPER);
        boxed.put(&picture::Rgb::filled(80, 60, [0x33, 0x66, 0x99]), 20, 20);
        let boxed = picture::encode(&boxed).unwrap();
        let made = vec![
            Made { template: "alpha".into(), digest: "0123456789abcdef".into(), png: paper.clone() },
            Made { template: "beta".into(), digest: "fedcba9876543210".into(), png: boxed.clone() },
        ];
        let table = table_text(&made, "../previews");
        fs::write(dir.join("alpha.png"), &paper).unwrap();
        fs::write(dir.join("beta.png"), &boxed).unwrap();
        assert_eq!(faults(&made, &dir, &table, &table).unwrap(), Vec::<String>::new(), "what a write made");

        fs::remove_file(dir.join("alpha.png")).unwrap();
        fs::write(dir.join("beta.png"), &paper).unwrap();
        fs::write(dir.join("gamma.png"), &paper).unwrap();
        let old = table.replace("fedcba9876543210", "1111111111111111");
        let said = faults(&made, &dir, &old, &table).unwrap().join("\n");
        for words in [
            "`alpha`: no picture",
            "`beta`: the picture is stale",
            "gamma.png is no recipe's picture",
            "the table is not the one the recipes make: the recipe of beta is not the one drawn",
        ] {
            assert!(said.contains(words), "{words}: {said}");
        }
        assert!(!said.contains("`alpha`: the picture is stale"), "{said}");
        let heavy: Vec<Made> = (0..3).map(|n| Made { template: format!("t{n}"), digest: String::new(), png: vec![0; MAX_TOTAL_BYTES / 2] }).collect();
        assert!(within_cap(&heavy).unwrap_err().contains("past the cap of 600000"));
        assert!(within_cap(&heavy[..2]).is_ok(), "the cap itself is allowed");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_table_names_each_picture_from_its_own_folder() {
        let made = vec![Made { template: "basic_flowchart".into(), digest: "0123456789abcdef".into(), png: Vec::new() }];
        let text = table_text(&made, "../../previews");
        assert!(
            text.contains("    (\"basic_flowchart\", \"0123456789abcdef\", include_bytes!(\"../../previews/basic_flowchart.png\")),\n"),
            "{text}"
        );
        assert!(text.contains("#[rustfmt::skip]") && text.ends_with("];\n"));
        let root = scratch("relative");
        assert_eq!(relative(&root.join("crates/ui-egui/src/template_previews"), &root.join("crates/ui-egui/previews")).unwrap(), "../../previews");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_digest_changes_with_the_recipe_and_not_with_its_comments() {
        let a = recipe::parse("template t\ndrop a process 1 1\n").unwrap();
        let b = recipe::parse("template t\n# a note\ndrop a  process 1 1\n").unwrap();
        let c = recipe::parse("template t\ndrop a process 1 1.5\n").unwrap();
        assert_eq!(digest_of(&a[0]), digest_of(&b[0]));
        assert_ne!(digest_of(&a[0]), digest_of(&c[0]));
        assert_eq!(digest_of(&a[0]).len(), DIGEST_DIGITS);
    }
}
