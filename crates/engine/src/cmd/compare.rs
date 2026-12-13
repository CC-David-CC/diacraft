//! Compare Drawings: `drawing.compare` lists the changes between the drawing on view and another drawing file.
//! The walk is [`crate::diff`]; the rules are named there and in `docs/editing-commands.md`, "Compare Drawings".
//!
//! **A query: it changes nothing.** The other file is read by `file.open` in a session of its own that the person never sees (on the same memory budget, under the same folder roots), and
//! the session is dropped when the answer is made. No undo step is recorded and nothing is marked unsaved. **The one file it may write is the results file** (`results`): the listed items
//! as CSV through the writer of `diacraft_data`, judged before the comparison (`.csv` only, no link, the folder roots in force) and written whole or not at all.

use std::path::{Path, PathBuf};

use diacraft_data::{Separator, write_table};
use serde_json::{Value, json};

use super::{CommandSpec, has_document, optional_text, required_text};
use crate::Session;
use crate::diff::{self, Item, Kind, MOST_ITEMS, Request};
use crate::error::{Result, bad, failed, shown};
use crate::file::{FileFormat, save_target, write_target};

/// The header of the results file.
const RESULTS_HEADER: [&str; 8] = ["Page", "Shape ID", "Shape name", "Shape text", "Kind", "Item", "Was", "Now"];

/// The most bytes a results file has: 64 MiB. A longer list is refused, and no file is written.
const RESULTS_BYTES: usize = 64 * 1024 * 1024;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "drawing.compare",
        "Compare Drawings",
        ["Review", "Compare"],
        None,
        "other: text, the path of the other drawing, any file that file.open reads, which is read in a session of its own and is never changed; \
         this_is: text, optional, newer (the default: this drawing is the newer of the two and the answer says what was changed in it) or older (it is the older one and the answer says what was changed in the other); \
         pages: array of whole numbers, optional, the ids of the pages of this drawing to compare (default: every page); \
         kinds: array of text, optional, the ids of the kinds of change to keep, such as moved, text or shape_added (default: every kind); \
         formulas: true or false, optional, whether a formula that gives the same value is a change of the kind formula (default false); \
         limit: whole number, optional, from 1 to 10000, the most items to list (default 10000, and counts holds every change that was found); \
         scope: text, optional, drawing (the default) or org, where only the positions of an organization chart are compared, with the kinds position_added, position_removed, name, title, data, reports_to and position_type; \
         results: text, optional, the path of a file that ends in .csv, which the listed items are also written to as CSV, with the header Page, Shape ID, Shape name, Shape text, Kind, Item, Was, Now (Was is always the older drawing's value), \
         whole or not at all, and never over a link, a folder or a file the folder rules do not let a program write. \
         Answers {this, other, this_is, same, total, counts, items, cut, notes}: this and other are {name, pages, shapes}, same is true when nothing differs, total is the number of changes found, \
         counts the number of each kind, items at most limit of {kind, words, page, shape, other, item, was, now} in the page order and the shape order of this drawing, then the shapes only the other drawing holds, \
         was the older drawing's value and now the newer one's as plain text, cut whether the walk or the list stopped at a limit, and notes what a person is told besides. \
         It changes nothing in either drawing, records no undo step and opens no dialog",
        has_document,
        run
    )]
}

/// The whole number `p` gives for `key` in `low..=high`, if it gives one.
fn bounded(p: &Value, key: &str, low: u64, high: u64) -> Result<Option<usize>> {
    const ID: &str = "drawing.compare";
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(n) if (low..=high).contains(&n) => Ok(usize::try_from(n).ok()),
            _ => Err(bad(ID, format!("`{key}` must be a whole number from {low} to {high}"))),
        },
    }
}

/// The ids of the pages the call names: at most 100,000, each a whole number.
fn page_ids(p: &Value) -> Result<Option<Vec<u32>>> {
    const ID: &str = "drawing.compare";
    match p.get("pages") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            if items.len() > 100_000 {
                return Err(bad(ID, "`pages` names more than 100000 pages"));
            }
            items
                .iter()
                .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`pages` must hold whole numbers")))
                .collect::<Result<Vec<u32>>>()
                .map(Some)
        }
        Some(_) => Err(bad(ID, "`pages` must be an array of whole numbers")),
    }
}

/// The kinds the call names, each by its id.
fn kind_ids(p: &Value) -> Result<Option<Vec<Kind>>> {
    const ID: &str = "drawing.compare";
    match p.get("kinds") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            if items.len() > 1_000 {
                return Err(bad(ID, "`kinds` names more than 1000 kinds"));
            }
            let mut out = Vec::new();
            for item in items {
                let id = item.as_str().ok_or_else(|| bad(ID, "`kinds` must hold the ids of kinds of change, as text"))?;
                out.push(Kind::of_id(id).ok_or_else(|| bad(ID, format!("there is no kind of change `{}`", shown(id))))?);
            }
            Ok(Some(out))
        }
        Some(_) => Err(bad(ID, "`kinds` must be an array of text")),
    }
}

/// The name a drawing is told by in the answer: its file's name, else its title.
fn name_of(path: Option<&std::path::Path>, title: &str) -> String {
    let name = path.and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = if name.is_empty() { title.to_owned() } else { name };
    if name.is_empty() { "Drawing".to_owned() } else { name.chars().take(160).collect() }
}

/// The request a call makes.
fn request(p: &Value) -> Result<Request> {
    const ID: &str = "drawing.compare";
    let this_is_newer = match optional_text(p, "this_is", ID)? {
        None | Some("newer") => true,
        Some("older") => false,
        Some(other) => return Err(bad(ID, format!("`this_is` is newer or older, not `{}`", shown(other)))),
    };
    let org = match optional_text(p, "scope", ID)? {
        None | Some("drawing") => false,
        Some("org") => true,
        Some(other) => return Err(bad(ID, format!("`scope` is drawing or org, not `{}`", shown(other)))),
    };
    let formulas = match p.get("formulas") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(bad(ID, "`formulas` must be true or false")),
    };
    let limit = bounded(p, "limit", 1, MOST_ITEMS as u64)?.unwrap_or(MOST_ITEMS);
    Ok(Request { this_is_newer, pages: page_ids(p)?, kinds: kind_ids(p)?, formulas, limit, org })
}

/// The file `results` names, judged before anything is compared: its name ends in `.csv`, no link stands at it, and the folder roots in force let it be written. `None` when the
/// call has no `results`.
fn results_target(p: &Value) -> Result<Option<PathBuf>> {
    const ID: &str = "drawing.compare";
    let Some(path) = optional_text(p, "results", ID)? else { return Ok(None) };
    if !path.to_ascii_lowercase().ends_with(".csv") {
        return Err(bad(ID, "`results` must name a file that ends in .csv"));
    }
    // No drawing file ends in `.csv`, so the results file is never this drawing's own file or the other one; a link there is refused, whatever it leads to.
    save_target(Path::new(path), None).map(Some).map_err(|e| failed(ID, format!("the results could not be saved: {e}")))
}

/// One record of the results file: the item as the list shows it, `Was` the older drawing's value and `Now` the newer one's.
fn results_record(item: &Item) -> Vec<String> {
    let page = item.page.as_ref().map(|page| page.name.clone()).unwrap_or_default();
    let (id, name, text) = item.shape.as_ref().map_or_else(Default::default, |shape| (shape.id.to_string(), shape.name.clone(), shape.text.clone()));
    vec![
        page,
        id,
        name,
        text,
        item.words.clone(),
        item.item.clone().unwrap_or_default(),
        item.was.clone().unwrap_or_default(),
        item.now.clone().unwrap_or_default(),
    ]
}

/// Writes the listed items to `target` as CSV and tells what was written, as a sentence for the answer's notes. The file is made whole in memory first and written whole
/// (`write_target`): a list that would pass [`RESULTS_BYTES`] is refused and no file is written.
fn write_results(target: &Path, items: &[Item]) -> Result<Vec<String>> {
    const ID: &str = "drawing.compare";
    let rows: Vec<Vec<String>> = items.iter().map(results_record).collect();
    let made = write_table(&RESULTS_HEADER, &rows, Separator::Comma, RESULTS_BYTES).map_err(|e| match e {
        diacraft_data::Error::Limit(_) => {
            failed(ID, "the results are longer than 64 MiB, so no file was written: list fewer items with `limit`, `pages` or `kinds`")
        }
        _ => failed(ID, "the results could not be made"),
    })?;
    write_target(target, &made.bytes).map_err(|e| failed(ID, format!("the results could not be saved: {e}")))?;
    let name = target.file_name().map_or_else(|| "the results".to_owned(), |n| n.to_string_lossy().into_owned());
    let mut notes = vec![format!("Saved {} as {name}.", plural(items.len(), "change"))];
    if made.guarded > 0 {
        notes.push(format!(
            "{} began with a character a spreadsheet would run as a formula, so the file has a quote before it.",
            plural(made.guarded, "value")
        ));
    }
    if made.cut > 0 {
        notes.push(format!("{} had to be cut at 32,767 characters, the most a spreadsheet cell holds.", plural(made.cut, "value")));
    }
    Ok(notes)
}

/// `n` and the noun, in the plural when it is not one.
fn plural(n: usize, noun: &str) -> String {
    if n == 1 { format!("1 {noun}") } else { format!("{n} {noun}s") }
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "drawing.compare";
    let other_path = required_text(p, "other", ID)?;
    let request = request(p)?;
    // The results file is judged before the other drawing is read, so that a path that cannot be written is told at once.
    let results = results_target(p)?;
    // The other drawing is read first, so that a file that does not open says so before anything is compared.
    let mut other = Session::with_budget(s.budget().clone());
    other
        .execute("file.open", &json!({ "path": other_path, "edit_template": true }))
        .map_err(|e| failed(ID, format!("the other drawing did not open: {e}")))?;
    let (Some(this_doc), Some(other_doc)) = (s.document(), other.document()) else {
        return Err(failed(ID, "no drawing to compare"));
    };
    let names = (name_of(s.path(), &this_doc.title), name_of(Some(std::path::Path::new(other_path)), &other_doc.title));
    let answer = diff::compare(this_doc, other_doc, (&names.0, &names.1), &request);
    let mut out = answer.to_json();
    if let Some(target) = &results {
        let told = write_results(target, &answer.items)?;
        if let Some(notes) = out.get_mut("notes").and_then(Value::as_array_mut) {
            notes.extend(told.into_iter().map(Value::from));
        }
    }
    // A drawing read from an `.odg` numbers its shapes by their place, so shapes of two such files are paired by place in effect.
    let formats = (s.source().and_then(|f| f.format()), other.source().and_then(|f| f.format()));
    if formats.0 == Some(FileFormat::Odg) || formats.1 == Some(FileFormat::Odg) {
        let note = "A shape of an OpenDocument drawing is numbered by its place in the file, so shapes are paired by place with it.";
        if let Some(notes) = out.get_mut("notes").and_then(Value::as_array_mut) {
            notes.push(json!(note));
        }
    }
    Ok(out)
}
