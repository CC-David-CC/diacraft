//! Shape reports: `report.list` gives the ten definitions, and `report.run` reads a page for one and, when asked, places its table
//! there as one undo step. Inventory's rows are kinds of shape with their counts, the nine's one row for each shape. A drop of a report master runs the same code ([`run_dropped`]). `report.export` reads as `report.run`
//! reads and writes a CSV file. The rules are named in `crate::report` and `docs/editing-commands.md`, "Shape reports".

use std::path::Path;

use diacraft_data::Separator;
use serde_json::{Value, json};

use super::file::is_the_open_drawing;
use super::params::{optional_whole, page_for, units_per_inch};
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::Session;
use crate::error::{Result, bad, failed, shown};
use crate::file::{save_target, write_target};
use crate::report::{self, Report, Scanned, Scope};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "report.list",
            "List Shape Reports",
            ["Review", "Reports"],
            None,
            "none",
            super::always,
            list
        ),
        cmd!(
            "report.run",
            "Run Shape Report",
            ["Review", "Reports"],
            None,
            "report: text, the id of a report that report.list gives (inventory, door-schedule, window-schedule, space-report, asset-report, move-report, equipment-list, \
             pipeline-list, valve-list or instrument-list) or its name in any letter case; \
             page: whole number, optional, the id of the page read (default: the first page that is not a background); \
             place: true or false, optional, whether the table is placed on the page as well, as one undo step (default false); \
             at: array of two numbers, optional, with place: where the table's centre goes, in inches from the page's left edge and from its bottom edge (default: the page's centre). \
             Answers {report, name, page, matched, columns, rows, read, cut, notes, message, id, width, height}: matched the shapes of the report's class, columns {key, label} in order \
             (each list's first column, Displayed Text, is always there, and in the equipment, pipeline and instrument lists it holds the shape's tag where the shape has no text), \
             rows the cells of each match as plain text (for inventory one row for each master's name with how many shapes of it the page holds, in name order, the shapes \
             with no master's name last with an empty name, and matched the shapes counted), at most 500 rows of at most 16 columns and 160 characters a cell, read the shapes the scan read (at most 20000, top-level \
             shapes and members), cut whether a cap stopped it, and with place the table's id and its size in inches. A run that matches nothing answers matched 0 and message, \
             places nothing and records no undo step",
            has_document,
            run
        ),
        cmd!(
            "report.export",
            "Export Shape Report to CSV",
            ["Review", "Reports"],
            None,
            "report: text, the id of a report that report.list gives or its name in any letter case, as report.run reads it; \
             path: text, the file to write, whose name must end in .csv in any letter case (another type is refused before anything is read, and so is the drawing's own file), \
             written whole or not at all; \
             scope: text, optional, page (the default) reads one page, all reads every foreground page in order with a Page column first and no background page; \
             page: whole number, optional, only with scope page, the id of the page read (default: the first page that is not a background); \
             separator: text, optional, comma (the default), semicolon or tab. \
             Answers {report, name, path, bytes, scope, pages, matched, rows, read, cut, notes, message}: bytes the file's size, pages the pages read, matched the shapes of the report's class, \
             rows the records written under a heading record (for inventory one for each kind of shape, and with scope all one for each page and kind), read the shapes the scan read, cut whether a cap stopped it (at most 20000 shapes read on a page and 200000 in all, 100000 records and 64 MiB), \
             notes the caps met, the fields that got a quote before them because a spreadsheet would run them and the fields cut at 32767 characters, never written into the file. \
             The columns are report.run's, so the heading of a process list's file starts with Displayed Text. \
             A run that matches nothing answers matched 0 and message and writes no file. It changes nothing in the drawing and records no undo step",
            has_document,
            export
        ),
    ]
}

/// Columns as a listing and an answer give them.
fn columns(columns: &[report::Column]) -> Value {
    Value::Array(columns.iter().map(|c| json!({"key": c.key, "label": c.label})).collect())
}

/// → `{reports: [{id, name, description, provisional, columns}], caps: {shapes, rows, columns, cell_chars}}`: the ten, in the Reports dialog's order.
fn list(_: &mut Session, _: &Value) -> Result<Value> {
    let reports: Vec<Value> = report::REPORTS
        .iter()
        .map(|r| json!({"id": r.id, "name": r.name, "description": r.description, "provisional": r.provisional, "columns": columns(r.columns)}))
        .collect();
    Ok(json!({
        "reports": reports,
        "caps": {
            "shapes": report::MAX_REPORT_SHAPES,
            "rows": report::MAX_REPORT_ROWS,
            "columns": report::MAX_REPORT_COLUMNS,
            "cell_chars": report::MAX_CELL_CHARS,
        },
    }))
}

fn optional_flag(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// `at`: two finite numbers, paper inches.
fn optional_point(p: &Value, key: &str, cmd: &str) -> Result<Option<(f64, f64)>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => match items.as_slice() {
            [x, y] => match (x.as_f64(), y.as_f64()) {
                (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok(Some((x, y))),
                _ => Err(bad(cmd, format!("`{key}` must hold two numbers"))),
            },
            _ => Err(bad(cmd, format!("`{key}` must be an array of two numbers"))),
        },
        Some(_) => Err(bad(cmd, format!("`{key}` must be an array of two numbers"))),
    }
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "report.run";
    let key = required_text(p, "report", ID)?;
    let report = report::find(key).ok_or_else(|| bad(ID, format!("there is no report `{}`; report.list names them", shown(key))))?;
    let named = optional_whole(p, "page", ID)?;
    let place = optional_flag(p, "place", ID)?.unwrap_or(false);
    let at = optional_point(p, "at", ID)?;
    if at.is_some() && !place {
        return Err(bad(ID, "`at` goes with `place`: true"));
    }
    let page = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let page = page_for(doc, named, &[], ID)?;
        doc.page(page).ok_or_else(|| bad(ID, format!("there is no page {page}")))?;
        page
    };
    run_report(s, report, page, place.then_some(at), ID)
}

/// Whether `path` names a file that ends in `.csv`, in any letter case.
fn is_csv_name(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("csv"))
}

/// What `scope` and `page` say a run reads.
fn scope_of(s: &Session, p: &Value, cmd: &str) -> Result<Scope> {
    let page = optional_whole(p, "page", cmd)?;
    match optional_text(p, "scope", cmd)? {
        None | Some("page") => {
            let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
            let page = page_for(doc, page, &[], cmd)?;
            doc.page(page).ok_or_else(|| bad(cmd, format!("there is no page {page}")))?;
            Ok(Scope::Page(page))
        }
        Some("all") if page.is_some() => Err(bad(cmd, "`page` goes with `scope` page: `scope` all reads every page")),
        Some("all") => Ok(Scope::AllPages),
        Some(_) => Err(bad(cmd, "`scope` must be page or all")),
    }
}

/// `report.export`: runs `report` as `report.run` does and writes the rows as one CSV file at `path`, whole or not at all.
/// It changes nothing in the drawing and records no undo step. A run that matches nothing writes no file.
fn export(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "report.export";
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let key = required_text(p, "report", ID)?;
    let report = report::find(key).ok_or_else(|| bad(ID, format!("there is no report `{}`; report.list names them", shown(key))))?;
    let text = required_text(p, "path", ID)?;
    let path = Path::new(text);
    // The type is judged before anything is read.
    if !is_csv_name(path) {
        return Err(bad(ID, "`path` must name a file that ends in .csv: a report is written as CSV, and no other type"));
    }
    let separator = match optional_text(p, "separator", ID)? {
        None => Separator::Comma,
        Some(word) => Separator::from_word(word).ok_or_else(|| bad(ID, "`separator` must be comma, semicolon or tab"))?,
    };
    let scope = scope_of(s, p, ID)?;
    // The file that would be written, judged before it is read: a link is refused unless it leads to the drawing's own file, and then the drawing is.
    let target = save_target(path, s.path()).map_err(|e| failed(ID, format!("the report could not be saved: {e}")))?;
    if !is_csv_name(&target) {
        return Err(bad(ID, "`path` must name a file that ends in .csv: a report is written as CSV, and no other type"));
    }
    if is_the_open_drawing(&target, s.path()) {
        return Err(failed(ID, "the report could not be saved: that is the drawing's own file, which an export never writes"));
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let made = report::export(doc, scope, report, separator, report::Limits::STANDARD).map_err(|e| e.into_engine(ID))?;
    let mut out = json!({
        "report": report.id,
        "name": report.name,
        "path": text,
        "bytes": 0,
        "scope": if matches!(scope, Scope::AllPages) { "all" } else { "page" },
        "pages": made.pages,
        "matched": made.matched,
        "rows": made.rows,
        "read": made.read,
        "cut": made.cut,
        "notes": made.notes,
    });
    if made.rows == 0 {
        out["message"] = json!(report::nothing_exported(report, scope));
        return Ok(out);
    }
    write_target(&target, &made.bytes).map_err(|e| failed(ID, format!("the report could not be saved: {e}")))?;
    out["bytes"] = json!(made.bytes.len());
    Ok(out)
}

/// The paper inches of the centre of page `page`.
pub(super) fn page_centre(doc: &diacraft_doc::Document, page: u32) -> (f64, f64) {
    let reader = crate::draw::Reader::new(doc);
    let sheet = diacraft_doc::SheetRef::Page(page);
    let k = units_per_inch(doc, page);
    let (w, h) = (reader.number(&sheet, "PageWidth") / k, reader.number(&sheet, "PageHeight") / k);
    let half = |n: f64| if n.is_finite() && n > 0.0 { n * 0.5 } else { 0.0 };
    (half(w), half(h))
}

/// Runs `report` on page `page`; with `place`, places its table there, centred at the point given in paper inches or at the
/// page's centre, as one undo step. A run that matches nothing changes nothing and answers the words of [`report::nothing_matched`].
pub(super) fn run_report(s: &mut Session, report: &'static Report, page: u32, place: Option<Option<(f64, f64)>>, cmd: &str) -> Result<Value> {
    let (scanned, k, centre) = {
        let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
        let scanned = report::scan(doc, page, report).map_err(|e| e.into_engine(cmd))?;
        (scanned, units_per_inch(doc, page), page_centre(doc, page))
    };
    let mut out = answer(report, page, &scanned);
    if scanned.matched == 0 {
        out["message"] = json!(report::nothing_matched(report));
        return Ok(out);
    }
    if let Some(at) = place {
        let (x, y) = at.unwrap_or(centre);
        let above = s.id_floor(page);
        let placed =
            s.edit("Shape report", |doc| report::place(doc, page, report, &scanned, (x * k, y * k), k, above).map_err(|e| e.into_engine(cmd)))?;
        s.note_id(page, placed.highest);
        out["id"] = json!(placed.id);
        out["width"] = json!(placed.width);
        out["height"] = json!(placed.height);
    }
    Ok(out)
}

fn answer(report: &Report, page: u32, scanned: &Scanned) -> Value {
    let mut out = json!({
        "report": report.id,
        "name": report.name,
        "page": page,
        "matched": scanned.matched,
        "columns": columns(&scanned.columns),
        "rows": scanned.kept,
        "read": scanned.read,
        "cut": scanned.cut,
    });
    if !scanned.notes.is_empty() {
        out["notes"] = json!(scanned.notes);
    }
    out
}

/// A drop of a master that declares `report`: the report runs on the page and its table is placed centred at the drop point
/// (`x`, `y` paper inches); nothing else is placed, and a run that matches nothing changes nothing. The answer is the run's, with `master` null.
pub(super) fn run_dropped(s: &mut Session, report: &'static Report, page: u32, (x, y): (f64, f64)) -> Result<Value> {
    const ID: &str = "shape.drop";
    if s.document().and_then(|doc| doc.page(page)).is_none() {
        return Err(bad(ID, format!("there is no page {page}")));
    }
    let mut out = run_report(s, report, page, Some(Some((x, y))), ID)?;
    out["master"] = Value::Null;
    Ok(out)
}
