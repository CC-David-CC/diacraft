//! **The garden and panel parts in files** (0.2.6): every bundled master dropped, saved and reopened as `.diacraft`, `.vsdx` and `.odg`; a garden and a panel saved, reopened and
//! edited; the connector ends; the PDF of a panel directory and of a planting key; and the released example drawings, which open with every stencil they name.
//!
//! A save is held to two things. It says no class of the save check and no warning but the ones expected of these parts (a note for a field written as plain text). And the file read
//! again holds what the session held, cell by cell and picture by picture: a save that only returns Ok proves nothing.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, CellName, Document, Owner, Resolver, RowKey, Shape, ShapeType, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_frame, shown_text_view};
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::native_common::{Dir, opened, pinned};
use crate::run;

// The PDF reader of `diacraft-pdf`'s tests, which `clip_picture` includes too: a module of this binary twice, on purpose.
#[path = "../../../pdf/tests/it/readback.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod readback;

/// The bundled stencils, by their ids. `PLANTS` is the crop stencil that holds the crops the garden tests name; the sweeps take every crop stencil of the bundled table.
const PLANTS: &str = "crops-vegetables";
const CLIPART: &str = "residential-electrical-clipart";
/// The built-in stencils of the parts.
const EQUIPMENT: &str = "residential-equipment";
const PLANNING: &str = "garden-planning";
const FORMATS: [&str; 3] = ["diacraft", "vsdx", "odg"];
/// The most masters on a page of a sweep.
const PER_PAGE: usize = 32;

// ------------------------------------------------------------------------------------------------------------------ the session

fn repository(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

/// Opens the bundled stencil `id` → its masters' ids and names, in the stencil's order.
fn open_bundled(s: &mut Session, id: &str) -> Vec<(Value, String)> {
    run(s, "stencil.open", json!({ "id": id }));
    let listed = run(s, "stencil.list", json!({}));
    let stencil = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is open: {listed}"));
    stencil["masters"].as_array().unwrap().iter().map(|m| (m["id"].clone(), m["name"].as_str().unwrap().to_owned())).collect()
}

fn page_id(s: &Session, at: usize) -> u32 {
    s.document().unwrap().pages.get(at).unwrap().id
}

fn id_in(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))).unwrap()
}

/// Drops a master of the stencil `stencil` at (x, y) inches of the paper of the page at `at`.
fn drop_on(s: &mut Session, at: usize, stencil: &str, master: &Value, (x, y): (f64, f64)) -> u32 {
    let page = page_id(s, at);
    id_in(&run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "page": page, "x": x, "y": y })))
}

fn drop_named(s: &mut Session, at: usize, stencil: &str, master: &str, to: (f64, f64)) -> u32 {
    drop_on(s, at, stencil, &json!(master), to)
}

/// Sets Shape Data values of a shape in one edit; the answer of the command.
fn set_data(s: &mut Session, at: usize, id: u32, values: &[(&str, &str)]) -> Value {
    let page = page_id(s, at);
    let list: Vec<Value> = values.iter().map(|(row, value)| json!({ "row": row, "value": value })).collect();
    run(s, "shapedata.set", json!({ "id": id, "page": page, "values": list }))
}

fn move_by(s: &mut Session, at: usize, id: u32, (dx, dy): (f64, f64)) -> Value {
    let page = page_id(s, at);
    run(s, "shape.move", json!({ "ids": [id], "page": page, "dx": dx, "dy": dy }))
}

fn notes(answer: &Value) -> Vec<String> {
    answer["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
}

fn pin(s: &Session, at: usize, id: u32) -> (f64, f64) {
    let frame = shape_frame(s.document().unwrap(), page_id(s, at), id).unwrap();
    (frame.pin_x, frame.pin_y)
}

fn shown(s: &Session, at: usize, id: u32) -> String {
    text_of(s.document().unwrap(), page_id(s, at), id)
}

/// The text a shape shows, each field's words in their place: its own, else its master's.
fn text_of(doc: &Document, page: u32, id: u32) -> String {
    let Some(view) = shown_text_view(doc, page, id) else { return String::new() };
    let mut chars = view.chars.chars();
    let (mut out, mut done) = (String::new(), 0);
    for field in &view.fields {
        out.extend(chars.by_ref().take(field.at - done));
        done = field.at;
        out.push_str(&field.text);
    }
    out.extend(chars);
    out
}

// ------------------------------------------------------------------------------------------------------------------ what a drawing holds

/// The text of the cell of the shape `id` of the page at `at`, found through its master.
fn cell_of(doc: &Document, at: usize, id: u32, addr: &CellAddr) -> Option<String> {
    let page = doc.pages.get(at)?.id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    let found = Resolver::new(doc).resolve(&sheet, addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn direct(doc: &Document, at: usize, id: u32, cell: &str) -> Option<String> {
    cell_of(doc, at, id, &CellAddr::direct(cell))
}

fn number_of(s: &Session, at: usize, id: u32, cell: &str) -> f64 {
    direct(s.document().unwrap(), at, id, cell).and_then(|v| v.parse().ok()).unwrap_or(f64::NAN)
}

fn user(s: &Session, at: usize, id: u32, row: &str) -> String {
    cell_of(s.document().unwrap(), at, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value")).unwrap_or_default()
}

fn prop(s: &Session, at: usize, id: u32, row: &str) -> String {
    cell_of(s.document().unwrap(), at, id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).unwrap_or_default()
}

/// A number held to four places, other text as it is: a length read back at the precision a file holds is the same length.
fn rounded(text: &str) -> String {
    match text.trim().parse::<f64>() {
        Ok(n) if n.is_finite() => {
            let said = format!("{n:.4}");
            if said == "-0.0000" { "0.0000".to_owned() } else { said }
        }
        _ => text.to_ascii_lowercase(),
    }
}

/// The cell as a reader that draws takes it (a cell with no stored value on the way is the root style's).
fn drawn_cell(doc: &Document, at: usize, id: u32, cell: &str) -> Option<String> {
    let page = doc.pages.get(at)?.id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    let found = Resolver::new(doc).resolve_or_root(&sheet, &CellAddr::direct(cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// A colour written as the palette's index, as its RGB: 0 is black and 1 white.
fn colour(value: String) -> String {
    match value.as_str() {
        "0.0000" => "#000000".to_owned(),
        "1.0000" => "#ffffff".to_owned(),
        _ => value,
    }
}

/// The master a shape is linked to, by what survives a file: the name and the GUID.
fn master_of(doc: &Document, shape: &Shape) -> String {
    match shape.master {
        None => "-".to_owned(),
        Some(id) => doc
            .masters
            .iter()
            .find(|m| m.id == id)
            .map_or_else(|| format!("missing {id}"), |m| format!("{}/{}", m.name_u.as_deref().unwrap_or("?"), m.unique_id.as_deref().unwrap_or("?"))),
    }
}

const FRAME_CELLS: [&str; 7] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"];
const LOOK_CELLS: [&str; 9] =
    ["FillForegnd", "FillPattern", "LineColor", "LinePattern", "LineWeight", "LockAspect", "LockRotate", "LockTextEdit", "ObjType"];

/// A formula with the `ID` of each `Sheet.<ID>!` it names left out: `.odg` gives the shapes `ID`s anew, and a member that inherits its master's formula names the master's
/// group where the file's copy of it names the instance's (the cells it reads are compared by their values).
fn without_sheet_ids(formula: &str) -> String {
    let mut out = String::with_capacity(formula.len());
    let mut rest = formula;
    while let Some(at) = rest.find("Sheet.") {
        let (before, after) = rest.split_at(at + "Sheet.".len());
        out.push_str(before);
        let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
        if digits > 0 && after[digits..].starts_with('!') {
            out.push('#');
        } else {
            out.push_str(&after[..digits]);
        }
        rest = &after[digits..];
    }
    out.push_str(rest);
    out
}

/// What the shapes of the page at `at` hold, one line for each thing, each shape before its members, so that a difference names itself. Values are what the engine reads through the master;
/// a shape is named by its place in the drawing's order and not by its `ID`, which `.odg` gives anew.
fn held(doc: &Document, at: usize) -> Vec<String> {
    let page = doc.pages.get(at).unwrap();
    let resolver = Resolver::new(doc);
    let mut out = Vec::new();
    let mut paths: BTreeMap<u32, String> = BTreeMap::new();
    let mut stack: Vec<(String, &Shape)> = page.shapes.iter().enumerate().map(|(k, s)| (k.to_string(), &**s)).collect();
    stack.reverse();
    while let Some((path, shape)) = stack.pop() {
        paths.insert(shape.id, path.clone());
        let group = shape.kind == ShapeType::Group;
        out.push(format!("{path}: group={group} master={} members={}", master_of(doc, shape), shape.children.len()));
        for (k, member) in shape.children.iter().enumerate().rev() {
            stack.push((format!("{path}.{k}"), &**member));
        }
        let Some(found) = doc.find_shape(Owner::Page(page.id), shape.id) else {
            out.push(format!("{path}: not found by its ID"));
            continue;
        };
        let sheet = SheetRef::Shape(found);
        for name in FRAME_CELLS.iter().chain(LOOK_CELLS.iter()) {
            let value = drawn_cell(doc, at, shape.id, name).map(|v| rounded(&v));
            let value = if ["FillForegnd", "LineColor"].contains(name) { value.map(colour) } else { value };
            out.push(format!("{path}: {name}={value:?}"));
        }
        for section in ["User", "Property", "Actions"] {
            for key in resolver.effective_sections(&sheet, section).unwrap_or_default() {
                for row in resolver.effective_rows(&sheet, &key).unwrap_or_default() {
                    for (name, resolved) in &row.cells {
                        let value = resolved.value.cell.and_then(|c| c.value.as_ref()).map(|v| rounded(v.text()));
                        out.push(format!("{path}: {section}.{:?}.{name:?}={value:?}", row.key));
                    }
                }
            }
        }
        // The formulas of the text's rows are kept verbatim, as every formula is (the values of a run may be said another way by a file).
        for section in ["Character", "Paragraph"] {
            for key in resolver.effective_sections(&sheet, section).unwrap_or_default() {
                for row in resolver.effective_rows(&sheet, &key).unwrap_or_default() {
                    for (name, resolved) in &row.cells {
                        if let Some(formula) = resolved.formula.cell.and_then(|c| c.formula.text()) {
                            let formula = without_sheet_ids(formula);
                            out.push(format!("{path}: {section}.{:?}.{name:?} formula={formula}", row.key));
                        }
                    }
                }
            }
        }
        let mut points = 0_usize;
        for key in resolver.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            for row in resolver.effective_rows(&sheet, &key).unwrap_or_default() {
                let cells: Vec<String> = row
                    .cells
                    .iter()
                    .filter(|(name, _)| ["X", "Y", "A"].iter().any(|n| *name == CellName::new(n)))
                    .map(|(name, r)| format!("{name:?}={:?}", r.value.cell.and_then(|c| c.value.as_ref()).map(|v| rounded(v.text()))))
                    .collect();
                points = points.saturating_add(1);
                out.push(format!("{path}: Geometry{:?} {:?} {:?} {}", key.ix, row.key, row.row_type, cells.join(" ")));
            }
        }
        let text = text_of(doc, page.id, shape.id);
        let connection_rows: usize = resolver
            .effective_sections(&sheet, "Connection")
            .unwrap_or_default()
            .iter()
            .map(|key| resolver.effective_rows(&sheet, key).unwrap_or_default().len())
            .sum();
        out.push(format!("{path}: text={text:?} geometry-rows={points} connection-points={connection_rows}"));
    }
    let name = |id: u32| paths.get(&id).cloned().unwrap_or_else(|| format!("?{id}"));
    let mut glue: Vec<String> =
        page.connects.iter().map(|c| format!("connect {}:{:?} to {}:{:?}", name(c.from_sheet), c.from_cell, name(c.to_sheet), c.to_cell)).collect();
    glue.sort();
    out.append(&mut glue);
    out
}

/// How many times each line is in the list.
fn counted(lines: &[String]) -> BTreeMap<&str, i64> {
    let mut map: BTreeMap<&str, i64> = BTreeMap::new();
    for line in lines {
        *map.entry(line.as_str()).or_default() += 1;
    }
    map
}

/// A line with each number in it taken out, and the numbers. A run of digits with a leading zero is text, not a number, so that `020 A` is not `20 A`.
fn words_and_numbers(text: &str) -> (String, Vec<f64>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut words, mut numbers) = (String::new(), Vec::new());
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c.is_ascii_digit() {
            let start = at;
            at += 1;
            while at < chars.len() && (chars[at].is_ascii_digit() || chars[at] == '.') {
                at += 1;
            }
            let token: String = chars[start..at].iter().collect();
            if token.starts_with('0') && token.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
                words.push_str(&token);
            } else {
                numbers.push(token.parse().unwrap_or(f64::NAN));
                words.push('#');
            }
        } else {
            words.push(c);
            at += 1;
        }
    }
    (words, numbers)
}

/// Whether two lines say the same: the same shape and words, and every number within a thousandth (a file in millimetres holds hundredths of one).
fn near(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (Some((ap, ar)), Some((bp, br))) = (a.split_once(": "), b.split_once(": ")) else { return false };
    let ((aw, an), (bw, bn)) = (words_and_numbers(ar), words_and_numbers(br));
    ap == bp && aw == bw && an.len() == bn.len() && an.iter().zip(&bn).all(|(x, y)| (x - y).abs() <= 1e-3)
}

#[test]
fn a_number_written_with_a_leading_zero_is_text() {
    assert!(!near("1: text=\"20 A\"", "1: text=\"020 A\""), "the old numeric tolerance equates the two texts");
}

/// The first differences of two lists of lines, short enough to read.
fn differences(made: &[String], read: &[String]) -> Vec<String> {
    if made.len() == read.len() && made.iter().zip(read).all(|(a, b)| near(a, b)) {
        return Vec::new();
    }
    let (a, b) = (counted(made), counted(read));
    let short = |line: &str| line.chars().take(220).collect::<String>();
    let mut out = Vec::new();
    for (line, n) in &a {
        if b.get(line).copied().unwrap_or(0) < *n {
            out.push(format!("only in the session: {}", short(line)));
        }
    }
    for (line, n) in &b {
        if a.get(line).copied().unwrap_or(0) < *n {
            out.push(format!("only in the file: {}", short(line)));
        }
    }
    if out.is_empty() && made != read {
        out.push("the same lines in another order".to_owned());
    }
    out
}

/// Where a person asked for every difference, in full (`DIACRAFT_GP_DIFFS`).
fn keep_diffs(what: &str, at: usize, found: &[String]) {
    if let Some(dir) = std::env::var_os("DIACRAFT_GP_DIFFS") {
        let name: String = what.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        std::fs::write(PathBuf::from(dir).join(format!("{name}-p{at}.txt")), found.join("\n")).unwrap();
    }
}

/// The most the pixels of two drawings may differ by, in one channel.
const PIXEL_SLACK: i32 = 2;

/// The page at `at` drawn at 50 pixels to the inch on white paper.
fn picture(doc: &Document, at: usize) -> (u32, u32, Vec<u8>) {
    let page = doc.pages.get(at).unwrap().id;
    let view = View::fit_page(doc, page, 50.0).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    (frame.width, frame.height, frame.rgba_premul)
}

/// How many pixel channels of the two pictures differ by more than [`PIXEL_SLACK`], and the worst difference; `None` when their sizes differ.
fn pictures_differ(made: &Document, read: &Document, at: usize) -> Option<(usize, i32)> {
    let (a, b) = (picture(made, at), picture(read, at));
    if (a.0, a.1) != (b.0, b.1) {
        return None;
    }
    let deltas = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs());
    Some(deltas.fold((0, 0), |(n, worst), d| (n + usize::from(d > PIXEL_SLACK), worst.max(d))))
}

/// Holds the drawing `read` from a file to the one the session `made` has: every page's shapes and picture. What differs is appended to `faults`, in words.
fn compare(faults: &mut Vec<String>, made: &Document, read: &Document, what: &str) {
    if made.pages.len() != read.pages.len() {
        faults.push(format!("{what}: {} pages in the session, {} in the file", made.pages.len(), read.pages.len()));
        return;
    }
    for at in 0..made.pages.len() {
        let (a, b) = (held(made, at), held(read, at));
        let found = differences(&a, &b);
        if !found.is_empty() {
            keep_diffs(what, at, &found);
            faults.push(format!("{what}: page {at}: {} differences, such as\n    {}", found.len(), found[..found.len().min(8)].join("\n    ")));
        }
        match pictures_differ(made, read, at) {
            None => faults.push(format!("{what}: page {at}: the pictures differ in size")),
            Some((0, _)) => {}
            Some((n, worst)) => faults.push(format!("{what}: page {at}: {n} pixel channels differ, by up to {worst}")),
        }
        assert!(picture(made, at).2.iter().any(|v| *v != 255), "{what}: page {at} is not blank");
    }
}

// ------------------------------------------------------------------------------------------------------------------ the saves

/// A figure of `/proc/self/status` in KiB: nextest runs each test in a process of its own, so the peak is the test's.
fn status_kib(key: &str) -> Option<u64> {
    std::fs::read_to_string("/proc/self/status").ok()?.lines().find(|l| l.starts_with(key))?.split_whitespace().nth(1)?.parse().ok()
}

/// `file.save_as` to `path`, which must succeed: the answer. The time it takes and the most memory it holds beyond what the session held are printed (`--success-output immediate`).
fn save_as(s: &mut Session, path: &str, what: &str) -> Value {
    // Writing 5 to `clear_refs` starts the peak again (`/proc/PID/status`, `VmHWM`).
    let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
    let held_before = status_kib("VmRSS:");
    let started = Instant::now();
    let said = run(s, "file.save_as", json!({ "path": path }));
    let spent = started.elapsed();
    let peak = status_kib("VmHWM:");
    let grew = held_before.zip(peak).filter(|_| reset).map(|(a, b)| b.saturating_sub(a));
    eprintln!(
        "SAVE {what}: {} ms, {} bytes, peak {:?} KiB ({:?} KiB beyond the session)",
        spent.as_millis(),
        std::fs::metadata(path).map_or(0, |m| m.len()),
        peak,
        grew
    );
    said
}

/// The words of the note a save as `.odg` gives for a shape whose text holds a field the file has no element for: a bed's two lengths, a breaker's circuit name. The file
/// holds the characters as plain text and DiaCraft's data holds the field, so DiaCraft reads it back as the field it is.
const FIELD_AS_TEXT: &str = "no element in an .odg that is read back as a field";

/// How many such notes a save of `ext` gives for a drawing with `shapes` shapes of that kind: one each in `.odg`, none in the other formats.
fn field_notes(ext: &str, shapes: usize) -> usize {
    if ext == "odg" { shapes } else { 0 }
}

/// Appends to `faults` what the save said that the design does not allow: a class of the save check, a warning that is not the note of a field written as text, or another number of those
/// notes than `fields`.
fn judge(faults: &mut Vec<String>, said: &Value, fields: usize, what: &str) {
    if let Some(classes) = said["checked"]["classes"].as_array()
        && !classes.is_empty()
    {
        let words: Vec<String> = classes.iter().map(|c| c["words"].to_string()).collect();
        faults.push(format!("{what}: the save check says {}", words.join("; ")));
    }
    let warnings: Vec<&str> = said["warnings"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
    let odd: Vec<&&str> = warnings.iter().filter(|w| !w.contains(FIELD_AS_TEXT)).collect();
    if !odd.is_empty() {
        faults.push(format!("{what}: {} warnings, such as {:?}", odd.len(), &odd[..odd.len().min(3)]));
    }
    let found = warnings.len() - odd.len();
    if found != fields {
        faults.push(format!("{what}: {found} notes of a field written as text, and {fields} shapes hold one"));
    }
}

/// Saves the session as `name` of `dir`, judges the save, reads the file again and compares. → the session that read it.
fn save_and_reopen(faults: &mut Vec<String>, s: &mut Session, dir: &Dir, name: &str, fields: usize, what: &str) -> Session {
    let path = dir.path(name);
    let said = save_as(s, &path, what);
    judge(faults, &said, fields, what);
    let again = opened(&path);
    compare(faults, s.document().unwrap(), again.document().unwrap(), what);
    again
}

/// A save with no edit since the file was read writes nothing.
fn resave_is_no_edit(faults: &mut Vec<String>, s: &mut Session, what: &str) {
    let said = run(s, "file.save", json!({}));
    if said["edited"] == json!(true) {
        faults.push(format!("{what}: a save of the file as read is an edit: {said}"));
    }
}

#[track_caller]
fn assert_no_faults(faults: &[String]) {
    assert!(faults.is_empty(), "{} faults:\n  {}", faults.len(), faults[..faults.len().min(24)].join("\n  "));
}

// ------------------------------------------------------------------------------------------------------------------ the stencil files

/// Drops every master of the bundled stencil `name`, at most [`PER_PAGE`] to a drawing, and saves each drawing as `ext`, reads it again and compares.
fn sweep(name: &str, masters_in_file: usize, ext: &str) {
    let mut faults = Vec::new();
    let all = open_bundled(&mut pinned(), name);
    assert_eq!(all.len(), masters_in_file, "{name}: every master of the stencil is listed");
    for (page, chunk) in all.chunks(PER_PAGE).enumerate() {
        let what = format!("{name} page {page} as {ext} ({} masters)", chunk.len());
        let mut s = pinned();
        open_bundled(&mut s, name);
        for (k, (master, master_name)) in chunk.iter().enumerate() {
            let to = (1.1 + 2.0 * (k % 4) as f64, 10.2 - 1.3 * (k / 4) as f64);
            let page = page_id(&s, 0);
            s.execute("shape.drop", &json!({ "stencil": name, "master": master, "page": page, "x": to.0, "y": to.1 }))
                .unwrap_or_else(|e| panic!("{what}: {master_name}: {e}"));
        }
        assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.len(), chunk.len(), "{what}: each drop is one shape");
        let dir = Dir::new();
        let mut again = save_and_reopen(&mut faults, &mut s, &dir, &format!("page.{ext}"), 0, &what);
        resave_is_no_edit(&mut faults, &mut again, &what);
    }
    assert_no_faults(&faults);
}

/// The sweep over every crop stencil of the bundled table: 250 crops in all.
fn sweep_crops(ext: &str) {
    let rows: Vec<(&str, usize)> =
        diacraft_engine::stencil::bundled_rows::rows().iter().filter(|row| row.id.starts_with("crops-")).map(|row| (row.id, row.masters)).collect();
    assert_eq!(rows.iter().map(|row| row.1).sum::<usize>(), 250, "the crops of the table: {rows:?}");
    for (id, masters) in rows {
        sweep(id, masters, ext);
    }
}

/// **Every bundled master drops, saves and reopens** (P5, C12): the 250 crops of the five crop stencils and the 11 clipart masters, at most 32 to a page.
mod every_bundled_master_drops_saves_and_reopens {
    use super::{CLIPART, sweep, sweep_crops};

    #[test]
    fn the_plants_as_diacraft() {
        sweep_crops("diacraft");
    }

    #[test]
    fn the_plants_as_vsdx() {
        sweep_crops("vsdx");
    }

    #[test]
    fn the_plants_as_odg() {
        sweep_crops("odg");
    }

    #[test]
    fn the_clipart_as_diacraft() {
        sweep(CLIPART, 11, "diacraft");
    }

    #[test]
    fn the_clipart_as_vsdx() {
        sweep(CLIPART, 11, "vsdx");
    }

    #[test]
    fn the_clipart_as_odg() {
        sweep(CLIPART, 11, "odg");
    }
}

// ------------------------------------------------------------------------------------------------------------------ the panel

/// The middle of the enclosure of the panel tests, in paper inches (the page is at 1 to 1).
const ENCLOSURE_AT: (f64, f64) = (2.3, 4.5);

/// The middle of space `n` of the 12-space enclosure at [`ENCLOSURE_AT`]: odd spaces on the left, numbered from the top.
fn space(n: u32) -> (f64, f64) {
    let (left, top) = (ENCLOSURE_AT.0 - 1.7, ENCLOSURE_AT.1 + (1.2 + 0.52 * 6.0) / 2.0);
    (left + if n % 2 == 1 { 1.06 } else { 2.34 }, top - (1.06 + 0.52 * f64::from((n - 1) / 2)))
}

/// The middle of the spaces `n` and `n + 2`, a tied breaker's.
fn pair(n: u32) -> (f64, f64) {
    let (a, b) = (space(n), space(n + 2));
    (a.0, (a.1 + b.1) / 2.0)
}

struct Panel {
    s: Session,
    studio: u32,
    directory: u32,
}

/// A drawing from the Residential Electrical Panel template, made with the program's own commands: page 1 has a 12-space enclosure with two single-pole breakers, a double-pole one, a
/// filler, the directory and a load wired to the kitchen breaker; page 2 has the symbols of two circuits, each wired to a named load.
fn panel() -> Panel {
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "residential_electrical_panel", "units": "us" }));
    let master = |name: &str| format!("{EQUIPMENT}.{name}");
    drop_named(&mut s, 0, EQUIPMENT, &master("enclosure-12"), ENCLOSURE_AT);
    let studio = drop_named(&mut s, 0, EQUIPMENT, &master("breaker"), space(1));
    set_data(&mut s, 0, studio, &[("Circuit", "Studio equipment"), ("Rating", "20 A"), ("Load", "Studio lamps")]);
    let kitchen = drop_named(&mut s, 0, EQUIPMENT, &master("test-button-breaker"), space(2));
    set_data(&mut s, 0, kitchen, &[("Circuit", "Kitchen outlets"), ("Rating", "20 A"), ("Load", "Counter")]);
    let heater = drop_named(&mut s, 0, EQUIPMENT, &master("double-pole-breaker"), pair(5));
    set_data(&mut s, 0, heater, &[("Circuit", "Water heater"), ("Rating", "30 A")]);
    drop_named(&mut s, 0, EQUIPMENT, &master("filler-plate"), space(12));
    let directory = drop_named(&mut s, 0, EQUIPMENT, &master("panel-directory"), (8.4, 4.5));
    let load = drop_named(&mut s, 0, EQUIPMENT, &master("load"), (5.3, 1.2));
    let first = page_id(&s, 0);
    run(&mut s, "connector.add", json!({ "from": { "id": kitchen }, "to": { "id": load }, "page": first }));

    run(&mut s, "page.add", json!({ "name": "Schematic" }));
    for (symbol, circuit, load_name, y) in
        [("single-pole-symbol", "Studio equipment", "Studio lamps", 6.5), ("double-pole-symbol", "Water heater", "Tank", 4.0)]
    {
        let symbol = drop_named(&mut s, 1, EQUIPMENT, &master(symbol), (2.0, y));
        set_data(&mut s, 1, symbol, &[("Circuit", circuit)]);
        let named = drop_named(&mut s, 1, EQUIPMENT, &master("load"), (6.0, y));
        let schematic = page_id(&s, 1);
        run(&mut s, "shape.set_text", json!({ "id": named, "page": schematic, "text": load_name }));
        run(&mut s, "connector.add", json!({ "from": { "id": symbol }, "to": { "id": named }, "page": schematic }));
    }
    Panel { s, studio, directory }
}

/// What `panel.inspect` says of the drawing, with a part named by its circuit and not by its `ID`, which `.odg` gives anew.
fn inspected(s: &mut Session) -> Value {
    let mut answer = run(s, "panel.inspect", json!({}));
    for enclosure in answer["enclosures"].as_array_mut().unwrap() {
        enclosure.as_object_mut().unwrap().remove("id");
        for used in enclosure["used"].as_array_mut().unwrap() {
            used.as_object_mut().unwrap().remove("part");
        }
    }
    for symbol in answer["symbols"].as_array_mut().unwrap() {
        symbol.as_object_mut().unwrap().remove("id");
    }
    answer["conflicts"] = json!(answer["conflicts"].as_array().unwrap().len());
    answer
}

/// The shape of the page at `at` of the word `word` whose `Circuit` is `circuit`.
fn part(s: &Session, at: usize, word: &str, circuit: &str) -> u32 {
    let doc = s.document().unwrap();
    doc.pages
        .get(at)
        .unwrap()
        .shapes
        .iter()
        .map(|shape| shape.id)
        .find(|id| user(s, at, *id, "DiaCraftPart") == word && (circuit.is_empty() || prop(s, at, *id, "Circuit") == circuit))
        .unwrap_or_else(|| panic!("no {word} named {circuit} on page {at}"))
}

/// The text of the directory.
fn directory_text(s: &Session) -> String {
    shown(s, 0, part(s, 0, "directory", ""))
}

const DIRECTORY_AS_BUILT: &str = "Panel (12 spaces)\n1\tStudio equipment\n2\tKitchen outlets\n3\tSpare\n4\tSpare\n5\tWater heater\n6\tSpare\n7\ttied to 5\n8\tSpare\n9\tSpare\n10\tSpare\n11\tSpare\n12\tFiller";

/// A panel saved, read again and edited keeps its spaces, names, connections, symbol labels and directory in each format, and its rules still work on what was read.
#[test]
fn a_panel_saves_and_opens_with_spaces_names_and_connections() {
    let mut faults = Vec::new();
    for ext in FORMATS {
        let Panel { mut s, directory, .. } = panel();
        let what = format!("a panel as {ext}");
        assert_eq!(shown(&s, 0, directory), DIRECTORY_AS_BUILT, "{what}: the directory of the drawing that is saved");
        let (inspection, labels) =
            (inspected(&mut s), [shown(&s, 1, part(&s, 1, "symbol-1", "Studio equipment")), shown(&s, 1, part(&s, 1, "symbol-2", "Water heater"))]);
        assert_eq!(labels, ["Space 1 \u{b7} Studio equipment", "Spaces 5 and 7 \u{b7} Water heater"], "{what}");
        let dir = Dir::new();
        // Three breakers have a circuit's name, and each holds it as a field.
        let mut again = save_and_reopen(&mut faults, &mut s, &dir, &format!("panel.{ext}"), field_notes(ext, 3), &what);
        assert_eq!(inspected(&mut again), inspection, "{what}: spaces and names");
        assert_eq!(directory_text(&again), DIRECTORY_AS_BUILT, "{what}");
        assert_eq!(
            [shown(&again, 1, part(&again, 1, "symbol-1", "Studio equipment")), shown(&again, 1, part(&again, 1, "symbol-2", "Water heater"))],
            labels,
            "{what}: the symbols' labels"
        );
        for (word, circuit, expected) in [("breaker-1", "Studio equipment", "Studio equipment"), ("breaker-2", "Water heater", "Water heater")] {
            assert_eq!(shown(&again, 0, part(&again, 0, word, circuit)), expected, "{what}: the breaker's own text");
        }
        resave_is_no_edit(&mut faults, &mut again, &what);

        // The rules work on what was read: a breaker put on a taken space goes to the nearest free one, the notice names both, and the directory follows.
        let studio = part(&again, 0, "breaker-1", "Studio equipment");
        let from = pin(&again, 0, studio);
        let to = space(2);
        let said = notes(&move_by(&mut again, 0, studio, (to.0 - from.0, to.1 - from.1)));
        assert_eq!(said, ["Space 2 is taken by Kitchen outlets. The breaker went to space 4."], "{what}");
        let at = space(4);
        let now = pin(&again, 0, studio);
        assert!((now.0 - at.0).abs() < 1e-3 && (now.1 - at.1).abs() < 1e-3, "{what}: {now:?} is not {at:?}");
        assert!(
            directory_text(&again).contains("\n1\tSpare") && directory_text(&again).contains("\n4\tStudio equipment"),
            "{what}: {}",
            directory_text(&again)
        );
        assert_eq!(shown(&again, 1, part(&again, 1, "symbol-1", "Studio equipment")), "Space 4 \u{b7} Studio equipment", "{what}");
        // A renamed circuit renames its symbol.
        set_data(&mut again, 0, studio, &[("Circuit", "Studio gear")]);
        assert_eq!(shown(&again, 1, part(&again, 1, "symbol-1", "Studio gear")), "Space 4 \u{b7} Studio gear", "{what}");
        assert!(directory_text(&again).contains("\n4\tStudio gear"), "{what}");
        assert_eq!(
            shown(&again, 0, part(&again, 0, "breaker-1", "Studio gear")),
            "Studio gear",
            "{what}: the breaker's own words follow its name after the reopen"
        );

        // And the edit saves into the file it came from and comes back.
        let saved = run(&mut again, "file.save", json!({}));
        // A save into the file says nothing of a field whose words are plain text in it already.
        judge(&mut faults, &saved, 0, &format!("{what}, saved in place"));
        let mut last = opened(&dir.path(&format!("panel.{ext}")));
        compare(&mut faults, again.document().unwrap(), last.document().unwrap(), &format!("{what}, edited and saved again"));
        // The breaker's words are still the field of its circuit after the second opening.
        let studio = part(&last, 0, "breaker-1", "Studio gear");
        set_data(&mut last, 0, studio, &[("Circuit", "Studio rig")]);
        assert_eq!(shown(&last, 0, studio), "Studio rig", "{what}: the field follows the name");
    }
    assert_no_faults(&faults);
}

/// The ends of every connector of the page at `at`, to four places.
fn ends(s: &Session, at: usize) -> Vec<[String; 4]> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(at).unwrap();
    page.shapes
        .iter()
        .filter(|x| x.sheet.cell("BeginX").is_some() || direct(doc, at, x.id, "BeginX").is_some())
        .map(|x| ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| rounded(&direct(doc, at, x.id, cell).unwrap_or_default())))
        .collect()
}

fn glued(s: &Session, at: usize) -> usize {
    s.document().unwrap().pages.get(at).unwrap().connects.len()
}

/// **C7:** a connector glued to a breaker, to a symbol and to a load keeps its ends through a save and a reopen, and is still glued: a moved load takes its end along.
#[test]
fn connector_ends_survive_a_save_and_reopen() {
    let mut faults = Vec::new();
    for ext in FORMATS {
        let Panel { mut s, .. } = panel();
        let what = format!("connectors as {ext}");
        assert_eq!((glued(&s, 0), glued(&s, 1)), (2, 4), "{what}: each connector is glued at both ends");
        let before = [ends(&s, 0), ends(&s, 1)];
        let dir = Dir::new();
        let mut again = save_and_reopen(&mut faults, &mut s, &dir, &format!("wired.{ext}"), field_notes(ext, 3), &what);
        assert_eq!((glued(&again, 0), glued(&again, 1)), (2, 4), "{what}: the glue is read back");
        assert_eq!([ends(&again, 0), ends(&again, 1)], before, "{what}: the ends");
        // Still glued: the load goes, and its end goes with it. The other end stays.
        let load = part(&again, 0, "load", "");
        move_by(&mut again, 0, load, (0.5, -0.25));
        let moved = ends(&again, 0);
        assert_eq!(moved.len(), 1, "{what}");
        let shift = |cell: usize| moved[0][cell].parse::<f64>().unwrap() - before[0][0][cell].parse::<f64>().unwrap();
        assert!((shift(0)).abs() < 1e-3 && (shift(1)).abs() < 1e-3, "{what}: the end at the breaker stays: {moved:?} {before:?}");
        assert!((shift(2) - 0.5).abs() < 1e-3 && (shift(3) + 0.25).abs() < 1e-3, "{what}: the end at the load moved with it: {moved:?} {before:?}");
    }
    assert_no_faults(&faults);
}

/// The two commands whose follow rules write are one undo step each: undo puts the drawing back, redo brings the move and the rule's writes again.
#[test]
fn a_panel_move_is_one_undo_step() {
    let Panel { mut s, studio, .. } = panel();
    let steps = s.history().unwrap().undo_len();
    let before = s.document().unwrap().clone();
    let (from, to) = (pin(&s, 0, studio), space(2));
    move_by(&mut s, 0, studio, (to.0 - from.0, to.1 - from.1));
    let after = s.document().unwrap().clone();
    assert_ne!(before, after);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "the move and the rule's writes are one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*s.document().unwrap(), before, "undo takes both back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(*s.document().unwrap(), after, "redo brings both");
}

// ------------------------------------------------------------------------------------------------------------------ the PDF

/// The lines of the glyphs of page 1 of `bytes` whose origin is in `inside` (device points from the top left), top to bottom, each left to right, and the origin of each line's first glyph.
fn pdf_lines(bytes: &[u8], inside: impl Fn(f64, f64) -> bool) -> Vec<(String, f64, f64)> {
    let seen = readback::read(bytes);
    let mut rows: BTreeMap<i64, Vec<(f64, f64, String)>> = BTreeMap::new();
    for g in seen.glyphs.iter().filter(|g| inside(g.origin.x, g.origin.y)) {
        rows.entry((g.origin.y * 4.0).round() as i64).or_default().push((g.origin.x, g.origin.y, g.text.clone()));
    }
    rows.into_values()
        .map(|mut row| {
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            let at = row[0].clone();
            (row.into_iter().map(|g| g.2).collect(), at.0, at.1)
        })
        .collect()
}

/// A line with its spaces taken out: a tab is a gap and no glyph.
fn closed_up(line: &str) -> String {
    line.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Where the test writes what a person looks at, when it is told where.
fn keep(name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os("DIACRAFT_GP_SHOTS") {
        std::fs::write(PathBuf::from(dir).join(name), bytes).unwrap();
    }
}

fn export(s: &mut Session, at: usize, dir: &Dir, name: &str) -> Vec<u8> {
    let page = page_id(s, at);
    let path = dir.path(name);
    run(s, "file.export", json!({ "path": path, "page": page }));
    let bytes = std::fs::read(path).unwrap();
    keep(name, &bytes);
    bytes
}

/// The PDF of the panel holds the directory, a line for each space with its number and what is in it, and the schematic holds the symbols' labels and the loads' names.
#[test]
fn the_panel_pdf_has_the_directory() {
    let Panel { mut s, directory, .. } = panel();
    let dir = Dir::new();
    let bytes = export(&mut s, 0, &dir, "panel.pdf");
    // The directory's card, in device points: 3 by 5 inches about its pin.
    let (x, y) = pin(&s, 0, directory);
    let page_height = number_of_page(&s, 0, "PageHeight");
    let lines: Vec<String> = pdf_lines(&bytes, |gx, gy| {
        gx >= (x - 1.5) * 72.0 && gx <= (x + 1.5) * 72.0 && gy >= (page_height - y - 2.5) * 72.0 && gy <= (page_height - y + 2.5) * 72.0
    })
    .into_iter()
    .map(|(line, ..)| closed_up(&line))
    .collect();
    let expected: Vec<String> = DIRECTORY_AS_BUILT.split('\n').map(closed_up).collect();
    assert_eq!(lines, expected, "the directory as the PDF holds it");

    let schematic = export(&mut s, 1, &dir, "schematic.pdf");
    let all: String = pdf_lines(&schematic, |_, _| true).into_iter().map(|(line, ..)| closed_up(&line)).collect::<Vec<_>>().join("|");
    for words in ["Space1\u{b7}Studioequipment", "Spaces5and7\u{b7}Waterheater", "Studiolamps", "Tank"] {
        assert!(all.contains(words), "{words} is not in {all}");
    }
}

fn number_of_page(s: &Session, at: usize, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let page = doc.pages.get(at).unwrap();
    page.sheet.cell(cell).and_then(|c| c.value.as_ref().and_then(diacraft_doc::Value::number)).unwrap()
}

// ------------------------------------------------------------------------------------------------------------------ the garden

/// The Raised Bed and the two crops of the garden tests, which the program names; their spacing, dates and days are set by the test, as the full stencil holds none.
const LETTUCE: &str = "Bibb Lettuce";
const RADISH: &str = "Cherry Bell Radish";

struct Garden {
    s: Session,
    bed: u32,
    lettuce: u32,
    radish: u32,
    key: u32,
    /// The ids of the whole of each block, the first plant first.
    lettuces: Vec<u32>,
    radishes: Vec<u32>,
}

fn master_named<'m>(masters: &'m [(Value, String)], name: &str) -> &'m Value {
    &masters.iter().find(|(_, n)| n == name).unwrap_or_else(|| panic!("no master {name}")).0
}

/// The copies `garden.repeat` made.
fn repeated(s: &mut Session, id: u32, rows: u32, columns: u32) -> Vec<u32> {
    let page = page_id(s, 0);
    let answer = run(s, "garden.repeat", json!({ "id": id, "rows": rows, "columns": columns, "page": page }));
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// A garden from the Raised Bed Garden template at 1 inch to 1 foot, made with the program's own commands: an 8 ft by 4 ft bed, a block of 2 by 3 lettuces at 12 in sown on May 1 (7 to 10
/// days) and a block of 2 by 4 radishes at 6 in sown on May 7 (4 to 7 days), and the planting key.
fn garden() -> Garden {
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": "us" }));
    let masters = open_bundled(&mut s, PLANTS);
    let bed = drop_named(&mut s, 0, PLANNING, &format!("{PLANNING}.raised-bed"), (4.4, 5.0));
    set_data(&mut s, 0, bed, &[("BedLength", "8 ft"), ("BedWidth", "4 ft")]);
    let lettuce = drop_on(&mut s, 0, PLANTS, master_named(&masters, LETTUCE), (1.4, 6.2));
    set_data(&mut s, 0, lettuce, &[("Spacing", "12 in"), ("Sown", "2027-05-01"), ("GermMin", "7"), ("GermMax", "10")]);
    let mut lettuces = vec![lettuce];
    lettuces.extend(repeated(&mut s, lettuce, 2, 3));
    let radish = drop_on(&mut s, 0, PLANTS, master_named(&masters, RADISH), (5.6, 6.2));
    set_data(&mut s, 0, radish, &[("Spacing", "6 in"), ("Sown", "2027-05-07"), ("GermMin", "4"), ("GermMax", "7")]);
    let mut radishes = vec![radish];
    radishes.extend(repeated(&mut s, radish, 2, 4));
    let page = page_id(&s, 0);
    let key = id_in(&run(
        &mut s,
        "shape.drop",
        json!({ "stencil": PLANNING, "master": format!("{PLANNING}.planting-key"), "page": page, "x": 9.7, "y": 6.0 }),
    ));
    Garden { s, bed, lettuce, radish, key, lettuces, radishes }
}

/// The `Dates` member of a plant.
fn dates_member(s: &Session, id: u32) -> u32 {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = doc.find_shape(Owner::Page(page.id), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let master = shape.master.and_then(|m| doc.masters.iter().find(|x| x.id == m));
    // A member that holds no name of its own takes its master's.
    shape
        .children
        .iter()
        .find(|member| {
            member.name_u.as_deref().or_else(|| {
                master
                    .and_then(|m| m.shapes.iter().flat_map(|top| top.children.iter()).find(|k| Some(k.id) == member.master_shape))?
                    .name_u
                    .as_deref()
            }) == Some("Dates")
        })
        .or_else(|| shape.children.iter().next_back())
        .map(|member| member.id)
        .unwrap()
}

fn dates_of(s: &Session, id: u32) -> String {
    shown(s, 0, dates_member(s, id))
}

/// The words of every member of the key.
fn key_words(s: &Session, key: u32) -> String {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = doc.find_shape(Owner::Page(page.id), key).unwrap();
    let mut out = shown(s, 0, key);
    let members: Vec<u32> = doc.shape(&at).unwrap().children.iter().map(|c| c.id).collect();
    for member in members {
        out.push('\n');
        out.push_str(&shown(s, 0, member));
    }
    out
}

/// The plants of the drawing's page as the rules read them: each one's variety, spacing, block, place, size and dates, by its place in the order.
fn plants(s: &Session) -> Vec<String> {
    let doc = s.document().unwrap();
    doc.pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .map(|shape| shape.id)
        .filter(|id| user(s, 0, *id, "DiaCraftPart") == "plant")
        .map(|id| {
            let (x, y) = pin(s, 0, id);
            format!(
                "{} spacing={} block={} row={} column={} at ({:.3}, {:.3}) size {:.3} dates {:?}",
                prop(s, 0, id, "Variety"),
                rounded(&prop(s, 0, id, "Spacing")),
                user(s, 0, id, "Block"),
                user(s, 0, id, "BlockRow"),
                user(s, 0, id, "BlockColumn"),
                x,
                y,
                number_of(s, 0, id, "Width"),
                dates_of(s, id),
            )
        })
        .collect()
}

/// The one shape of the page that is a part of the word `word`.
fn one(s: &Session, word: &str) -> u32 {
    let doc = s.document().unwrap();
    let found: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|x| x.id).filter(|id| user(s, 0, *id, "DiaCraftPart") == word).collect();
    assert_eq!(found.len(), 1, "one {word}: {found:?}");
    found[0]
}

fn first_of(s: &Session, variety: &str) -> u32 {
    let doc = s.document().unwrap();
    doc.pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .map(|x| x.id)
        .find(|id| user(s, 0, *id, "DiaCraftPart") == "plant" && prop(s, 0, *id, "Variety") == variety)
        .unwrap_or_else(|| panic!("no plant of {variety}"))
}

/// **P4, C5, C1:** a garden saved, read again and edited keeps its bed, spacing, variety names, blocks, dates and key in each format, and its rules work on what was read.
#[test]
fn a_garden_saves_and_opens_with_bed_spacing_names_and_dates() {
    let mut faults = Vec::new();
    for ext in FORMATS {
        let Garden { mut s, bed, lettuce, radish, key, .. } = garden();
        let what = format!("a garden as {ext}");
        assert_eq!(dates_of(&s, lettuce), "May 8\u{2013}11", "{what}: the dates of the drawing that is saved");
        assert_eq!(dates_of(&s, radish), "May 11\u{2013}14", "{what}");
        assert_eq!((number_of(&s, 0, bed, "Width"), number_of(&s, 0, bed, "Height")), (96.0, 48.0), "{what}: the bed in drawing inches");
        let (listed, words) = (plants(&s), key_words(&s, key));
        let bed_words = shown(&s, 0, bed);
        let dir = Dir::new();
        // The bed's words are its two lengths, fields of its Shape Data.
        let mut again = save_and_reopen(&mut faults, &mut s, &dir, &format!("garden.{ext}"), field_notes(ext, 1), &what);
        let bed = one(&again, "bed");
        let key = one(&again, "planting-key");
        assert_eq!(plants(&again), listed, "{what}: the plants");
        assert_eq!(key_words(&again, key), words, "{what}: the key");
        assert_eq!(shown(&again, 0, bed), bed_words, "{what}: the bed's words");
        assert_eq!((number_of(&again, 0, bed, "Width"), number_of(&again, 0, bed, "Height")), (96.0, 48.0), "{what}: the bed");
        resave_is_no_edit(&mut faults, &mut again, &what);

        // The rules work on what was read: a new sowing date moves the window under every plant of the variety and in the key, and the other variety keeps its own.
        let lettuce = first_of(&again, LETTUCE);
        set_data(&mut again, 0, lettuce, &[("Sown", "2027-05-04")]);
        assert_eq!(dates_of(&again, lettuce), "May 11\u{2013}14", "{what}: the window after the new date");
        assert_eq!(dates_of(&again, first_of(&again, RADISH)), "May 11\u{2013}14", "{what}: the radish's own window");
        let now = key_words(&again, key);
        assert!(now.contains("May 4, 2027") && now.contains("May 7, 2027"), "{what}: both sowing dates are in the key: {now}");
        let saved = run(&mut again, "file.save", json!({}));
        // Nothing of the bed changed, so its words are not written again.
        judge(&mut faults, &saved, 0, &format!("{what}, saved in place"));
        let last = opened(&dir.path(&format!("garden.{ext}")));
        compare(&mut faults, again.document().unwrap(), last.document().unwrap(), &format!("{what}, edited and saved again"));
    }
    assert_no_faults(&faults);
}

/// **STENCILFILE:** after an `.odg` reopen, a change of a plant builds the Planting Key again, and Save still saves the drawing.
#[test]
fn a_plant_changed_after_an_odg_reopen_saves() {
    let Garden { mut s, .. } = garden();
    let dir = Dir::new();
    let path = dir.path("garden.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = opened(&path);
    let lettuce = first_of(&again, LETTUCE);
    set_data(&mut again, 0, lettuce, &[("Sown", "2027-05-04")]);
    let saved = again.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
    let key = one(&opened(&path), "planting-key");
    assert!(key_words(&opened(&path), key).contains("May 4, 2027"), "the key of the saved drawing holds the new date");
}

/// The frames of a plant and of its members, in drawing inches: the footprint fills the box, the art is at its centre and the dates in the lower band.
#[track_caller]
fn assert_plant_frames(s: &Session, id: u32, size: f64, what: &str) {
    let close = |found: f64, wanted: f64, cell: &str| assert!((found - wanted).abs() < 1e-3, "{what}: {cell} is {found}, not {wanted}");
    close(number_of(s, 0, id, "Width"), size, "Width");
    close(number_of(s, 0, id, "Height"), size, "Height");
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = doc.find_shape(Owner::Page(page.id), id).unwrap();
    let members: Vec<u32> = doc.shape(&at).unwrap().children.iter().map(|c| c.id).collect();
    let frame = |member: u32, name: &str| number_of(s, 0, member, name);
    let (footprint, dates) = (members[0], *members.last().unwrap());
    for (member, name, w, h, x, y) in [(footprint, "footprint", 1.0, 1.0, 0.5, 0.5), (dates, "dates", 1.0, 0.4, 0.5, 0.2)]
        .into_iter()
        .chain(members[1..members.len() - 1].iter().map(|m| (*m, "art", 0.6, 0.6, 0.5, 0.5)))
    {
        close(frame(member, "Width"), size * w, &format!("{name} Width"));
        close(frame(member, "Height"), size * h, &format!("{name} Height"));
        close(frame(member, "PinX"), size * x, &format!("{name} PinX"));
        close(frame(member, "PinY"), size * y, &format!("{name} PinY"));
    }
}

/// After an `.odg` reopen, where the sizes are numbers, a new spacing sizes the plant and its members again, and moves the block it is in; and the drawing then shows what one
/// that was never saved shows.
#[test]
fn a_spacing_change_after_an_odg_reopen_resizes_the_plant_and_its_members() {
    let Garden { mut s, .. } = garden();
    let Garden { s: mut never, lettuce: never_lettuce, .. } = garden();
    let dir = Dir::new();
    let mut faults = Vec::new();
    let mut again = save_and_reopen(&mut faults, &mut s, &dir, "garden.odg", 1, "a garden before a spacing change");
    assert_no_faults(&faults);
    let first = first_of(&again, LETTUCE);
    assert_plant_frames(&again, first, 12.0, "as read");
    set_data(&mut again, 0, first, &[("Spacing", "9 in")]);
    set_data(&mut never, 0, never_lettuce, &[("Spacing", "9 in")]);
    assert_plant_frames(&again, first, 9.0, "after the change");
    assert_plant_frames(&never, never_lettuce, 9.0, "never saved");
    assert_eq!(plants(&again), plants(&never), "the plants and the blocks are where a drawing never saved has them");
    let differ = pictures_differ(never.document().unwrap(), again.document().unwrap(), 0);
    assert_eq!(differ.map(|(channels, _)| channels), Some(0), "the same picture, but for the pixels' own noise: {differ:?}");
    // And again a second reopen holds it.
    let saved = run(&mut again, "file.save", json!({}));
    judge(&mut faults, &saved, 0, "the change saved in place");
    let last = opened(&dir.path("garden.odg"));
    assert_plant_frames(&last, first_of(&last, LETTUCE), 9.0, "read a second time");
    assert_no_faults(&faults);
}

/// The sizes a new spacing gives are saved in place and read back, for the plant, its block and a bed beside them, with no Planting Key on the page.
#[test]
fn a_spacing_changed_after_an_odg_reopen_saves_and_reads_back() {
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": "us" }));
    let masters = open_bundled(&mut s, PLANTS);
    let bed = drop_named(&mut s, 0, PLANNING, &format!("{PLANNING}.raised-bed"), (4.4, 5.0));
    set_data(&mut s, 0, bed, &[("BedLength", "8 ft"), ("BedWidth", "4 ft")]);
    let lettuce = drop_on(&mut s, 0, PLANTS, master_named(&masters, LETTUCE), (1.4, 6.2));
    set_data(&mut s, 0, lettuce, &[("Spacing", "12 in")]);
    let mut block = vec![lettuce];
    block.extend(repeated(&mut s, lettuce, 2, 2));
    let dir = Dir::new();
    let path = dir.path("block.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = opened(&path);
    for target in [&mut s, &mut again] {
        set_data(target, 0, lettuce, &[("Spacing", "9 in")]);
        let bed = one(target, "bed");
        set_data(target, 0, bed, &[("BedLength", "10 ft")]);
    }
    let saved = run(&mut again, "file.save", json!({}));
    let mut faults = Vec::new();
    judge(&mut faults, &saved, 0, "saved in place");
    let last = opened(&path);
    for (what, drawing) in [("in the session", &again), ("read again", &last)] {
        assert_plant_frames(drawing, lettuce, 9.0, what);
        for id in &block {
            assert!(
                (pin(drawing, 0, *id).0 - pin(&s, 0, *id).0).abs() < 1e-3 && (pin(drawing, 0, *id).1 - pin(&s, 0, *id).1).abs() < 1e-3,
                "{what}: {id} is where a drawing never saved has it"
            );
        }
        let bed = one(drawing, "bed");
        assert_eq!((number_of(drawing, 0, bed, "Width"), number_of(drawing, 0, bed, "Height")), (120.0, 48.0), "{what}: the bed");
    }
    // And once more after the second reopen.
    let mut third = opened(&path);
    set_data(&mut third, 0, lettuce, &[("Spacing", "12 in")]);
    let saved = run(&mut third, "file.save", json!({}));
    judge(&mut faults, &saved, 0, "saved in place a second time");
    assert_plant_frames(&opened(&path), lettuce, 12.0, "read a third time");
    assert_no_faults(&faults);
}

/// After an `.odg` reopen, a new bed length sizes the bed again.
#[test]
fn a_bed_length_change_after_an_odg_reopen_resizes_the_bed() {
    let Garden { mut s, .. } = garden();
    let dir = Dir::new();
    let mut faults = Vec::new();
    let mut again = save_and_reopen(&mut faults, &mut s, &dir, "garden.odg", 1, "a garden before a bed change");
    assert_no_faults(&faults);
    let bed = one(&again, "bed");
    assert_eq!((number_of(&again, 0, bed, "Width"), number_of(&again, 0, bed, "Height")), (96.0, 48.0), "as read");
    set_data(&mut again, 0, bed, &[("BedLength", "10 ft")]);
    assert_eq!((number_of(&again, 0, bed, "Width"), number_of(&again, 0, bed, "Height")), (120.0, 48.0), "the box follows the length");
    let saved = run(&mut again, "file.save", json!({}));
    judge(&mut faults, &saved, 0, "the change saved in place");
    let last = opened(&dir.path("garden.odg"));
    let bed = one(&last, "bed");
    assert_eq!((number_of(&last, 0, bed, "Width"), number_of(&last, 0, bed, "Height")), (120.0, 48.0), "read a second time");
    assert_no_faults(&faults);
}

/// The members of the Planting Key as the session holds them.
fn key_members(s: &Session, key: u32) -> Vec<std::sync::Arc<Shape>> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = doc.find_shape(Owner::Page(page.id), key).unwrap();
    doc.shape(&at).unwrap().children.iter().cloned().collect()
}

/// Drops the crop `name` at (`x`, `y`) of the first page, opening its stencil in the session first.
fn drop_crop(s: &mut Session, name: &str, to: (f64, f64)) -> u32 {
    let masters = open_bundled(s, PLANTS);
    let id = drop_on(s, 0, PLANTS, master_named(&masters, name), to);
    set_data(s, 0, id, &[("Spacing", "3 in"), ("Sown", "2027-05-03"), ("GermMin", "6"), ("GermMax", "9")]);
    id
}

type Edit = fn(&mut Session);

/// What a person does to the plants of a garden, by the effect it has on the Planting Key.
const KEY_EDITS: [(&str, Edit); 7] = [
    ("a plant moved, which changes nothing the key shows", |s| {
        let id = first_of(s, LETTUCE);
        move_by(s, 0, id, (0.1, 0.0));
    }),
    ("a plant deleted", |s| {
        let id = first_of(s, LETTUCE);
        let page = page_id(s, 0);
        run(s, "shape.delete", json!({ "ids": [id], "page": page }));
    }),
    ("a block repeated", |s| {
        let id = first_of(s, RADISH);
        repeated(s, id, 1, 2);
    }),
    ("a new sowing date, which changes words", |s| {
        let id = first_of(s, LETTUCE);
        set_data(s, 0, id, &[("Sown", "2027-05-04")]);
    }),
    ("a variety added before the others", |s| {
        let id = drop_crop(s, "Carrot", (7.5, 2.0));
        let page = page_id(s, 0);
        run(s, "shape.order", json!({ "ids": [id], "page": page, "to": "back" }));
        let words = key_words(s, one(s, "planting-key"));
        assert!(
            words.find("Carrot").zip(words.find(LETTUCE)).is_some_and(|(carrot, lettuce)| carrot < lettuce),
            "Carrot is the first entry: {words}"
        );
    }),
    ("a variety added after the others", |s| {
        drop_crop(s, "Beet", (7.5, 2.0));
    }),
    ("a variety removed, so that the key has fewer entries", |s| {
        let page = page_id(s, 0);
        let doc = s.document().unwrap();
        let ids: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|x| x.id).filter(|id| prop(s, 0, *id, "Variety") == LETTUCE).collect();
        run(s, "shape.delete", json!({ "ids": ids, "page": page }));
    }),
];

/// **STENCILFILE:** whatever a person does to the plants of a garden saved as `.odg`, before or after a reopen, Save saves it and the file read again holds the key of the new
/// state, outline for outline.
#[test]
fn an_edit_of_the_plants_of_an_odg_garden_saves_the_key_of_the_new_state() {
    let mut faults = Vec::new();
    for reopen in [true, false] {
        for (what, edit) in KEY_EDITS {
            let what = format!("{what}, {}", if reopen { "after a reopen" } else { "in the session that saved it" });
            let Garden { mut s, .. } = garden();
            let Garden { s: mut fresh, key: fresh_key, .. } = garden();
            let dir = Dir::new();
            let path = dir.path("garden.odg");
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut again = if reopen { opened(&path) } else { s };
            edit(&mut again);
            edit(&mut fresh);
            match again.execute("file.save", &json!({})) {
                Ok(_) => {
                    let last = opened(&path);
                    let key_read = one(&last, "planting-key");
                    assert_eq!(key_words(&last, key_read), key_words(&fresh, fresh_key), "{what}: the words of the key");
                    assert_eq!(key_members(&last, key_read).len(), key_members(&fresh, fresh_key).len(), "{what}: the members of the key");
                    compare(&mut faults, again.document().unwrap(), last.document().unwrap(), &what);
                }
                Err(e) => faults.push(format!("{what}: {e}")),
            }
        }
    }
    assert_no_faults(&faults);
}

/// A key that would say and show what it holds is left as it is, after a reopen too: an edit that moves a plant writes nothing in it.
#[test]
fn a_moved_plant_leaves_the_key_of_a_reopened_drawing_as_it_was() {
    for ext in FORMATS {
        let Garden { mut s, .. } = garden();
        let dir = Dir::new();
        let path = dir.path(&format!("garden.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = opened(&path);
        let key = one(&again, "planting-key");
        let before = key_members(&again, key);
        let id = first_of(&again, LETTUCE);
        move_by(&mut again, 0, id, (0.1, 0.0));
        let after = key_members(&again, key);
        let same = before.len() == after.len() && before.iter().zip(&after).all(|(a, b)| std::sync::Arc::ptr_eq(a, b));
        assert!(same, "{ext}: the key was built again");
    }
}

/// The time of a plant's move on a page with 64 varieties, as made and as read from an `.odg` (`--run-ignored all --success-output immediate`).
#[test]
#[ignore = "a measurement"]
fn measure_a_plant_move_beside_a_key_of_64_varieties() {
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": "us" }));
    let masters = open_bundled(&mut s, PLANTS);
    let mut first = None;
    for (n, (master, _)) in masters.iter().take(64).enumerate() {
        let n = f64::from(u32::try_from(n).unwrap());
        let id = drop_on(&mut s, 0, PLANTS, master, (1.0 + (n % 8.0) * 0.6, 1.0 + (n / 8.0).floor() * 0.6));
        first.get_or_insert(id);
    }
    let page = page_id(&s, 0);
    let key = id_in(&run(
        &mut s,
        "shape.drop",
        json!({ "stencil": PLANNING, "master": format!("{PLANNING}.planting-key"), "x": 9.0, "y": 8.0, "page": page }),
    ));
    let first = first.unwrap();
    let dir = Dir::new();
    let path = dir.path("many.odg");
    let moves = |s: &mut Session, what: &str| {
        let mut times: Vec<u128> = (0..7)
            .map(|k| {
                let started = Instant::now();
                move_by(s, 0, first, (if k % 2 == 0 { 0.05 } else { -0.05 }, 0.0));
                started.elapsed().as_micros()
            })
            .collect();
        let first_move = times[0];
        times.sort_unstable();
        eprintln!("MOVE {what}: first {first_move} us, median {} us, fastest {} us", times[3], times[0]);
    };
    run(&mut s, "file.save_as", json!({ "path": path }));
    eprintln!("MOVE members of the key: {}", key_members(&s, key).len());
    moves(&mut s, "as made");
    let mut again = opened(&path);
    moves(&mut again, "read from .odg");
}

/// A drawing made by `make`, saved as `.odg`, opened, changed by `change` and saved: what the save said, or its refusal.
fn changed_after_an_odg_reopen(make: Edit, change: Edit) -> Result<Value, String> {
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    make(&mut s);
    let dir = Dir::new();
    let path = dir.path("one.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = opened(&path);
    change(&mut again);
    again.execute("file.save", &json!({})).map_err(|e| e.to_string())
}

fn a_container(s: &mut Session) {
    run(s, "container.add", json!({ "heading": "Beds", "x": 4.0, "y": 5.0 }));
}

fn two_positions(s: &mut Session) {
    run(s, "shape.drop", json!({ "master": "executive", "page": 1, "x": 3.0, "y": 7.0 }));
    run(s, "shape.drop", json!({ "master": "manager", "page": 1, "x": 3.0, "y": 5.0 }));
}

/// **The other groups a command writes into**, after an `.odg` reopen: a container's style and heading, which make the heading's members again, and an organisation chart's style and a
/// position's data, which write into its members. Save saves each.
#[test]
fn a_container_and_a_position_changed_after_an_odg_reopen_save() {
    let cases: [(&str, Edit, Edit); 4] = [
        ("a container's style", a_container, |s| {
            let page = page_id(s, 0);
            run(s, "container.style", json!({ "ids": [1], "style": "frame", "page": page }));
        }),
        ("a container's heading", a_container, |s| {
            let page = page_id(s, 0);
            run(s, "container.heading", json!({ "ids": [1], "side": "left", "page": page }));
        }),
        ("a chart's style", two_positions, |s| {
            let id = run(s, "orgchart.styles", json!({}))["styles"][0]["id"].clone();
            run(s, "orgchart.change_style", json!({ "style": id }));
        }),
        ("a position's name", two_positions, |s| {
            set_data(s, 0, 1, &[("Name", "Ana")]);
        }),
    ];
    for (what, make, change) in cases {
        let saved = changed_after_an_odg_reopen(make, change).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(saved["edited"], json!(true), "{what}: {saved}");
    }
}

/// **A chart's family changed after an `.odg` reopen saves**: every position's members are made again, the writer writes each position anew, and the engine names it.
#[test]
fn a_family_changed_after_an_odg_reopen_saves() {
    let saved = changed_after_an_odg_reopen(two_positions, |s| {
        run(s, "orgchart.change_family", json!({ "family": "shaded", "layout": false }));
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(saved["edited"], json!(true), "{saved}");
}

/// **A swimlane lane inserted after an `.odg` reopen saves**: a formula of the new lane names a shape of the file, which is given its `ID`.
#[test]
fn a_lane_inserted_after_an_odg_reopen_saves() {
    let lane = changed_after_an_odg_reopen(
        |s| {
            run(s, "swimlane.create", json!({}));
        },
        |s| {
            run(s, "swimlane.insert", json!({}));
        },
    );
    assert!(lane.is_ok(), "the lane: {lane:?}");
}

/// A page with `plants` of Curly Endive, the crop with the most outline points, in rows of 20.
fn curly_endive(plants: u32) -> Session {
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let masters = open_bundled(&mut s, PLANTS);
    for i in 0..plants {
        drop_on(&mut s, 0, PLANTS, master_named(&masters, "Curly Endive"), (1.0 + f64::from(i % 20) * 0.4, 1.0 + f64::from(i / 20) * 0.4));
    }
    s
}

/// What a save said of outlines: the number of the one note that says how many are rectangles (0 for none), and how many warnings it gave beside that note.
fn outline_notes(said: &Value) -> (u64, u64) {
    let all = said["warning_count"].as_u64().unwrap_or_else(|| said["warnings"].as_array().map_or(0, |a| a.len() as u64));
    let summary = said["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|w| w.contains("written as rectangles"));
    let over = summary.and_then(|w| w.split_whitespace().next()).and_then(|n| n.parse().ok()).unwrap_or(0);
    (over, all - u64::from(summary.is_some()))
}

/// **On a real crop drawing:** 128 plants of Curly Endive are saved as `.odg` with every outline a path. With 150 the later plants are rectangles for other programs: one note
/// says how many and each has its own, and DiaCraft reads every plant back as it was.
#[test]
#[ignore = "about a minute and 1.1 GB"]
fn a_crop_drawing_past_the_outline_room_says_which_outlines_are_rectangles() {
    let mut faults = Vec::new();
    for (plants, past) in [(128_u32, false), (150, true)] {
        let mut s = curly_endive(plants);
        let dir = Dir::new();
        let path = dir.path("endive.odg");
        let said = save_as(&mut s, &path, &format!("{plants} Curly Endive as odg"));
        let (over, each) = outline_notes(&said);
        eprintln!("OUTLINES {plants} plants: {over} rectangles, {each} notes beside the summary");
        assert_eq!(over, each, "{plants}: one note for each rectangle: {:.600}", said.to_string());
        assert_eq!(over > 0, past, "{plants}: {over} rectangles");
        let again = opened(&path);
        compare(&mut faults, s.document().unwrap(), again.document().unwrap(), &format!("{plants} Curly Endive"));
    }
    assert_no_faults(&faults);
}

/// The time and memory of the save of 300 plants of Curly Endive as `.odg` (`--run-ignored all --success-output immediate`).
#[test]
#[ignore = "a measurement: about two minutes and 2 GB"]
fn measure_the_save_of_300_curly_endive() {
    let mut s = curly_endive(300);
    let dir = Dir::new();
    let said = save_as(&mut s, &dir.path("endive.odg"), "300 Curly Endive as odg");
    let (over, each) = outline_notes(&said);
    eprintln!("OUTLINES 300 plants: {over} rectangles, {each} notes beside the summary");
}

mod odg_anew_comments;
mod odg_anew_glue;
mod odg_group_anew;

/// The warnings of a `file.open` answer, which are the file's.
fn open_warnings(answer: &Value) -> Vec<&str> {
    answer["file"]["warnings"].as_array().unwrap_or_else(|| panic!("an open says its warnings: {answer}")).iter().filter_map(Value::as_str).collect()
}

/// A saved drawing opens again with every bundled stencil it listed, and saving it as read is no edit, which would take the stencil off its list.
#[test]
fn a_drawing_opens_again_with_every_stencil_it_listed() {
    let mut faults = Vec::new();
    for row in diacraft_engine::stencil::bundled_rows::rows() {
        for ext in FORMATS {
            let what = format!("{} as {ext}", row.id);
            let mut s = pinned();
            run(&mut s, "file.new", json!({}));
            let masters = open_bundled(&mut s, row.id);
            drop_on(&mut s, 0, row.id, &masters[0].0, (3.0, 3.0));
            let dir = Dir::new();
            let path = dir.path(&format!("one.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut again = Session::isolated();
            again.pin_clock(Some(crate::native_common::PINNED));
            let answer = run(&mut again, "file.open", json!({ "path": path }));
            for words in open_warnings(&answer) {
                faults.push(format!("{what}: {}", words.chars().take(200).collect::<String>()));
            }
            if !again.stencils().open_builtins().contains(&row.id) {
                faults.push(format!("{what}: the stencil is not open"));
            }
            resave_is_no_edit(&mut faults, &mut again, &what);
        }
    }
    assert_no_faults(&faults);
}

/// **P4, C5:** the PDF of the garden holds the key and, under each plant, its dates; at the template's scale a plant of 6 inches is 36 points wide, and the widest line the design tried
/// stands clear of its neighbour. The widths are those of the program's own faces: an export is otherwise set in the machine's, and a machine's default sans face decides how wide a line is.
#[test]
fn the_garden_pdf_has_the_key_and_the_dates() {
    diacraft_engine::measure::use_bundled_fonts();
    let Garden { mut s, radishes, lettuces, .. } = garden();
    let dir = Dir::new();
    let bytes = export(&mut s, 0, &dir, "garden.pdf");
    let lines = pdf_lines(&bytes, |_, _| true);
    let all: String = lines.iter().map(|(line, ..)| closed_up(line)).collect::<Vec<_>>().join("|");
    for words in
        [closed_up(LETTUCE), closed_up(RADISH), "12incenters".to_owned(), "6incenters".to_owned(), "May1,2027".to_owned(), "May7,2027".to_owned()]
    {
        assert!(all.contains(&words), "the key: {words} is not in {all}");
    }
    // The dates under the plants: one line under each, and one more of each window in the key.
    let page_height = number_of_page(&s, 0, "PageHeight");
    let seen = readback::read(&bytes);
    for (ids, words, count) in [(&lettuces, "May 8\u{2013}11", 6_usize), (&radishes, "May 11\u{2013}14", 8)] {
        let wanted = closed_up(words);
        let mut spans = Vec::new();
        for id in ids {
            // The band under the plant, in device points: the plant's middle on paper is its pin over the scale, 1 to 12.
            let (x, y) = pin(&s, 0, *id);
            let size = number_of(&s, 0, *id, "Width") / 12.0 * 72.0;
            let (cx, cy) = (x / 12.0 * 72.0, (page_height / 12.0 - y / 12.0) * 72.0);
            let band: Vec<_> = seen
                .glyphs
                .iter()
                .filter(|g| (g.origin.x - cx).abs() <= size / 2.0 && g.origin.y > cy && g.origin.y <= cy + size / 2.0 + 0.5)
                .collect();
            let text: String = band.iter().map(|g| g.text.as_str()).collect();
            assert_eq!(closed_up(&text), wanted, "under plant {id}");
            let left = band.iter().map(|g| g.origin.x).fold(f64::INFINITY, f64::min);
            let right = band.iter().map(|g| g.origin.x).fold(f64::NEG_INFINITY, f64::max);
            spans.push((left, right, cx, size));
        }
        assert_eq!(spans.len(), count, "{words}: one line under each plant");
        for (left, right, cx, size) in &spans {
            // The last glyph's own advance is under 6 points at 6 point size, so the line is inside the 36 points of a 6 inch plant when the origins span less than 30.
            assert!(right - left <= 30.0, "{words}: the line spans {} points", right - left);
            assert!(
                *left >= cx - size / 2.0 - 0.5 && *right <= cx + size / 2.0 + 0.5,
                "{words}: the line stands in the plant's box: {left} to {right} about {cx} of {size}"
            );
        }
    }
    let size = number_of(&s, 0, radishes[0], "Width") / 12.0 * 72.0;
    assert!((size - 36.0).abs() < 1e-6, "a 6 inch plant is 36 points on paper: {size}");
}

/// A repeat is one undo step: the copies, their block numbers, the dates and the key's new entries go together, and come back together.
#[test]
fn a_repeat_is_one_undo_step() {
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": "us" }));
    let masters = open_bundled(&mut s, PLANTS);
    let lettuce = drop_on(&mut s, 0, PLANTS, master_named(&masters, LETTUCE), (1.4, 6.2));
    set_data(&mut s, 0, lettuce, &[("Spacing", "12 in"), ("Sown", "2027-05-01"), ("GermMin", "7"), ("GermMax", "10")]);
    let page = page_id(&s, 0);
    run(&mut s, "shape.drop", json!({ "stencil": PLANNING, "master": format!("{PLANNING}.planting-key"), "page": page, "x": 9.7, "y": 6.0 }));
    let (steps, before) = (s.history().unwrap().undo_len(), s.document().unwrap().clone());
    repeated(&mut s, lettuce, 2, 3);
    let after = s.document().unwrap().clone();
    assert_ne!(before, after);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*s.document().unwrap(), before, "undo takes the block back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(*s.document().unwrap(), after, "redo brings it");
}

// ------------------------------------------------------------------------------------------------------------------ a text typed again

/// Saves the edited drawing back into the `.odg` it was read from, and tries what a person can do instead: Save As a `.diacraft` and a `.vsdx`, each of which must hold the new words, and, when the
/// save was refused, closing without saving: the file then holds the old words. Prints what happened, and holds the save into the file to succeed.
fn save_and_the_ways_round(what: &str, s: &mut Session, dir: &Dir, path: &str, words: &dyn Fn(&Session) -> String, before: &str) {
    let now = words(s);
    assert_ne!(now, before, "{what}: the words changed");
    let in_place = s.execute("file.save", &json!({})).map_err(|e| e.to_string());
    eprintln!("WAY {what}: save into the .odg: {}", in_place.as_ref().map_or_else(|e| format!("REFUSED: {e}"), |_| "saved".to_owned()));
    if in_place.is_err() {
        let reopened = words(&opened(path));
        eprintln!("WAY {what}: closed without saving and opened again: {reopened:?} (before the retype: {before:?})");
        assert_eq!(reopened, before, "{what}: a refused save writes nothing");
    }
    for ext in ["diacraft", "vsdx"] {
        let other = dir.path(&format!("way-round.{ext}"));
        match s.execute("file.save_as", &json!({ "path": other })) {
            Ok(_) => {
                let read = words(&opened(&other));
                eprintln!("WAY {what}: Save As .{ext}: saved, reads {read:?}");
                assert_eq!(read, now, "{what}: Save As .{ext} holds the new words");
            }
            Err(e) => panic!("{what}: Save As .{ext} was refused: {e}"),
        }
    }
    if let Err(e) = in_place {
        panic!("{what}: the save into the .odg was refused: {e}");
    }
    assert_eq!(words(&opened(path)), now, "{what}: the .odg holds the new words");
}

/// The first shape of the first page.
fn first_shape(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id
}

/// **The refused save**: on a panel read from an `.odg`, a renamed circuit writes the symbol's label again, to another length, and Save must write it.
#[test]
fn a_renamed_circuit_after_an_odg_reopen_saves() {
    let dir = Dir::new();
    let mut s = pinned();
    let symbol = drop_named(&mut s, 0, EQUIPMENT, &format!("{EQUIPMENT}.single-pole-symbol"), (8.0, 6.0));
    set_data(&mut s, 0, symbol, &[("Circuit", "Studio")]);
    let breaker = drop_named(&mut s, 0, EQUIPMENT, &format!("{EQUIPMENT}.breaker"), (3.0, 3.0));
    set_data(&mut s, 0, breaker, &[("Circuit", "Studio")]);
    let path = dir.path("renamed.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let label = |s: &Session| shown(s, 0, part(s, 0, "symbol-1", ""));
    let mut again = opened(&path);
    let before = label(&again);
    let breaker = part(&again, 0, "breaker-1", "Studio");
    set_data(&mut again, 0, breaker, &[("Circuit", "Gear")]);
    save_and_the_ways_round("a renamed circuit", &mut again, &dir, &path, &label, &before);
}

/// Every cell of the shape's `Character` rows: its formula and its value, by row and name.
fn character_cells(s: &Session, id: u32) -> BTreeMap<String, (Option<String>, Option<String>)> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let resolver = Resolver::new(doc);
    let mut out = BTreeMap::new();
    for key in resolver.effective_sections(&sheet, "Character").unwrap_or_default() {
        for row in resolver.effective_rows(&sheet, &key).unwrap_or_default() {
            for (name, resolved) in &row.cells {
                let formula = resolved.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned);
                let value = resolved.value.cell.and_then(|c| c.value.as_ref()).map(|v| rounded(v.text()));
                out.insert(format!("{:?}.{name:?}", row.key), (formula, value));
            }
        }
    }
    out
}

/// **The silent loss**: a shape read from an `.odg` whose runs say what the file's markup cannot (here formulas of the colour and the size), typed again to another length with
/// nothing else changed, was saved with no word and lost them on the next opening. Save keeps them, and the drawing looks as it did.
#[test]
fn a_text_with_a_colour_formula_typed_again_after_an_odg_reopen_saves() {
    let dir = Dir::new();
    let mut s = pinned();
    let id = drop_named(&mut s, 0, "basic", "rectangle", (4.0, 4.0));
    let page = page_id(&s, 0);
    for (cell, formula) in [("Char.Color", "RGB(200,30,30)"), ("Char.Size", "GUARD(14 pt)")] {
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cell, "formula": formula }));
    }
    run(&mut s, "shape.set_text", json!({ "id": id, "page": page, "text": "Space 1" }));
    let path = dir.path("typed.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let words = |s: &Session| shown(s, 0, first_shape(s));
    let mut again = opened(&path);
    let before = words(&again);
    let (id, page) = (first_shape(&again), page_id(&again, 0));
    run(&mut again, "shape.set_text", json!({ "id": id, "page": page, "text": "Spaces 5 and 7" }));
    let session = again.document().unwrap().clone();
    let cells = character_cells(&again, id);
    save_and_the_ways_round("a retyped rectangle", &mut again, &dir, &path, &words, &before);
    let last = opened(&path);
    let read = character_cells(&last, first_shape(&last));
    for (name, held) in &cells {
        if read.get(name) != Some(held) {
            eprintln!("SILENT {name}: the session had {held:?}, the file reads {:?}", read.get(name));
        }
    }
    let differ = pictures_differ(&session, last.document().unwrap(), 0);
    eprintln!("SILENT picture: pixel channels that differ and the worst: {differ:?}");
    let formulas = |m: &BTreeMap<String, (Option<String>, Option<String>)>| {
        m.iter().filter_map(|(n, (f, _))| f.clone().map(|f| (n.clone(), f))).collect::<Vec<_>>()
    };
    assert_eq!(formulas(&read), formulas(&cells), "the formulas of the runs");
    assert_eq!(differ.map(|(n, _)| n), Some(0), "the drawing looks as it did");
}

/// What one save of `n` retyped labels costs (run by hand: `--run-ignored all`): the time and the most memory beyond what the session held. A label is a rectangle whose text has a colour formula
/// (`formula`: its formatting rides in DiaCraft's data) or none, and `retyped` of them are typed again to another length.
fn save_cost(n: u32, retyped: u32, formula: bool) {
    let dir = Dir::new();
    let mut s = pinned();
    let page = page_id(&s, 0);
    for k in 0..n {
        let id = drop_named(&mut s, 0, "basic", "rectangle", (1.0 + f64::from(k % 8), 1.0 + 0.4 * f64::from(k / 8)));
        if formula {
            run(&mut s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": "Char.Color", "formula": "RGB(200,30,30)" }));
        }
        run(&mut s, "shape.set_text", json!({ "id": id, "page": page, "text": format!("Label {k}") }));
    }
    let path = dir.path("labels.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let original = dir.read("labels.odg");
    for attempt in 0..3 {
        std::fs::write(&path, &original).unwrap();
        let mut again = opened(&path);
        let page = page_id(&again, 0);
        let ids: Vec<u32> = again.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|x| x.id).take(retyped as usize).collect();
        for (k, id) in ids.iter().enumerate() {
            run(&mut again, "shape.set_text", json!({ "id": id, "page": page, "text": format!("A longer label {k}") }));
        }
        let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
        let held = status_kib("VmRSS:");
        let started = Instant::now();
        run(&mut again, "file.save", json!({}));
        let spent = started.elapsed();
        let grew = held.zip(status_kib("VmHWM:")).filter(|_| reset).map(|(a, b)| b.saturating_sub(a));
        eprintln!(
            "MEASURE {n} labels, {retyped} typed again, colour formula {formula}, run {attempt}: save {} ms, {grew:?} KiB beyond the session",
            spent.as_millis()
        );
    }
}

#[test]
#[ignore = "a measurement, run by hand"]
fn measure_the_save_of_retyped_labels() {
    save_cost(400, 400, true);
    save_cost(400, 1, true);
    save_cost(400, 400, false);
}

// ------------------------------------------------------------------------------------------------------------------ a plant's spacing in the page's units

/// The unit and the shown words of the `Spacing` of the shape `id` of the first page, as `shapedata.list` says them.
fn spacing_of(s: &mut Session, id: u32) -> (String, String) {
    let page = page_id(s, 0);
    let listed = run(s, "shapedata.list", json!({ "id": id, "page": page }));
    let field = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == "Spacing").unwrap_or_else(|| panic!("{listed}"));
    (field["unit"].as_str().unwrap_or_default().to_owned(), field["shown"].as_str().unwrap_or_default().to_owned())
}

fn top_ids(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// **A plant dropped on a page of metric units has its Spacing in centimetres**, a US page in inches (the master holds `0`, `IN`: not set). A number typed alone is taken in that unit, a plant of the
/// same variety takes the values with their unit, Change Shape keeps the unit, and the three save formats give it back.
#[test]
fn a_dropped_plant_has_its_spacing_in_the_units_of_the_page() {
    for (units, unit, unset, typed) in [("metric", "CM", "0 cm.", "15 cm."), ("us", "IN", "0 in.", "15 in.")] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": units }));
        let crops = open_bundled(&mut s, PLANTS);
        // Change Shape of a plant with no spacing to another crop keeps the unit. The plant is taken off again: the checks below are of the one variety.
        let other = drop_on(&mut s, 0, PLANTS, &crops[1].0, (1.0, 1.0));
        let before = top_ids(&s);
        let page = page_id(&s, 0);
        run(&mut s, "shape.change", json!({ "ids": [other], "page": page, "stencil": PLANTS, "master": crops[2].0 }));
        let changed = *top_ids(&s).iter().find(|i| !before.contains(i)).unwrap_or_else(|| panic!("{units}: the changed plant takes a new ID"));
        assert_eq!(spacing_of(&mut s, changed), (unit.to_owned(), unset.to_owned()), "{units}: after Change Shape");
        run(&mut s, "shape.delete", json!({ "ids": [changed], "page": page }));

        let id = drop_on(&mut s, 0, PLANTS, &crops[0].0, (3.0, 3.0));
        assert_eq!(spacing_of(&mut s, id), (unit.to_owned(), unset.to_owned()), "{units}: as dropped");
        set_data(&mut s, 0, id, &[("Spacing", "15")]);
        assert_eq!(spacing_of(&mut s, id), (unit.to_owned(), typed.to_owned()), "{units}: a number typed alone");
        let twin = drop_on(&mut s, 0, PLANTS, &crops[0].0, (6.0, 3.0));
        assert_eq!(spacing_of(&mut s, twin), (unit.to_owned(), typed.to_owned()), "{units}: a plant of the same variety");

        for format in FORMATS {
            let dir = Dir::new();
            let path = dir.path(&format!("garden.{format}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut t = opened(&path);
            for id in top_ids(&t) {
                assert_eq!(spacing_of(&mut t, id), (unit.to_owned(), typed.to_owned()), "{units} {format}: shape {id}");
            }
        }
    }
    // A blank metric drawing has the same rule as the template: it is the page's units, not the template.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    let crops = open_bundled(&mut s, PLANTS);
    let id = drop_on(&mut s, 0, PLANTS, &crops[0].0, (3.0, 3.0));
    assert_eq!(spacing_of(&mut s, id), ("CM".to_owned(), "0 cm.".to_owned()), "a blank metric page");
}

// ------------------------------------------------------------------------------------------------------------------ the released examples

/// The two drawings of the archive that were made from the new templates.
const FROM_GARDEN_TEMPLATE: &str = "from-templates/raised-bed-garden.diacraft";
const FROM_PANEL_TEMPLATE: &str = "from-templates/residential-electrical-panel.diacraft";

/// The bytes of the entry `name` of the released examples.
fn released(name: &str) -> Vec<u8> {
    let bytes = std::fs::read(repository("site/downloads/0.2.6/garden-panel-examples.zip")).unwrap();
    let mut archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name).unwrap_or_else(|| panic!("the archive holds no {name}"));
    archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()
}

/// A released drawing, opened in a session of its own from a copy of the entry.
fn opened_released(dir: &Dir, name: &str) -> Session {
    let path = dir.write(&name.replace('/', "-"), &released(name));
    opened(&path)
}

/// The ids of the shapes of the first page whose `User.DiaCraftPart` is `word`.
fn parts(s: &Session, word: &str) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| user(s, 0, *id, "DiaCraftPart") == word).collect()
}

/// A plant's variety and the words of its `Dates` member.
fn plant_words(s: &Session, id: u32) -> (String, String) {
    (prop(s, 0, id, "Variety"), shown(s, 0, dates_member(s, id)))
}

/// The garden of the release: a Raised Bed sized 8 ft by 4 ft, plants of the five crop stencils with spacing and footprints, repeated blocks, the dates under each plant and in the key, and
/// the edit made after a reopen (the carrots sown a week later, the one plant placed by hand moved up).
#[test]
fn the_released_garden_holds_what_the_template_makes() {
    let dir = Dir::new();
    let mut s = opened_released(&dir, FROM_GARDEN_TEMPLATE);
    let beds = parts(&s, "bed");
    assert_eq!(beds.len(), 1);
    assert_eq!(
        (rounded(&prop(&s, 0, beds[0], "BedLength")), rounded(&prop(&s, 0, beds[0], "BedWidth"))),
        ("96.0000".to_owned(), "48.0000".to_owned())
    );

    let plants = parts(&s, "plant");
    let mut varieties: BTreeMap<String, usize> = BTreeMap::new();
    for id in &plants {
        *varieties.entry(prop(&s, 0, *id, "Variety")).or_default() += 1;
        assert!(number_of(&s, 0, *id, "Width") > 0.0, "the footprint of plant {id}");
    }
    assert_eq!(
        varieties.keys().map(String::as_str).collect::<Vec<_>>(),
        ["Basil", "Bibb Lettuce", "Carrot", "Chamomile", "Cherry Bell Radish", "Soybean", "Strawberry", "Sunflower"]
    );
    assert!(plants.iter().any(|id| user(&s, 0, *id, "Block") != "0"), "a repeated block");
    assert_eq!(varieties["Chamomile"], 1);

    let key = parts(&s, "planting-key");
    assert_eq!(key.len(), 1);
    let key_words: String = {
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        let at = doc.find_shape(Owner::Page(page.id), key[0]).unwrap();
        doc.shape(&at).unwrap().children.iter().map(|member| shown(&s, 0, member.id)).collect::<Vec<_>>().join("\n")
    };
    for name in ["Carrot", "Chamomile", "Sunflower", "Strawberry", "Basil", "Soybean"] {
        assert!(key_words.contains(name), "the key names {name}: {key_words}");
    }
    assert!(key_words.contains("May 17\u{2013}24"), "the carrots' window after the edit: {key_words}");

    for id in plants.iter().filter(|id| prop(&s, 0, **id, "Variety") == "Carrot") {
        let (_, dates) = plant_words(&s, *id);
        assert_eq!(dates, "May 17\u{2013}24", "carrot {id}");
    }
    let hand = plants.iter().copied().find(|id| prop(&s, 0, *id, "Variety") == "Chamomile").unwrap();
    assert_eq!(user(&s, 0, hand, "Block"), "0", "placed by hand, so in no block");

    // It still takes an edit: the one plant moves, in one step.
    let before = pin(&s, 0, hand);
    move_by(&mut s, 0, hand, (-0.25, 0.0));
    assert!((pin(&s, 0, hand).0 - (before.0 - 0.25 * 12.0)).abs() < 1e-6, "a quarter inch of paper is 3 in of bed");
}

/// The panel of the release: a 12-space enclosure with single- and double-pole breakers, the directory, and a schematic whose connectors are glued at both ends; after a reopen one breaker
/// was moved to a free space and one circuit renamed, so its symbol and the directory follow.
#[test]
fn the_released_panel_holds_what_the_template_makes() {
    let dir = Dir::new();
    let mut s = opened_released(&dir, FROM_PANEL_TEMPLATE);
    let said = run(&mut s, "panel.inspect", json!({}));
    let enclosures = said["enclosures"].as_array().unwrap();
    assert_eq!(enclosures.len(), 1, "{said}");
    assert_eq!(enclosures[0]["spaces"], 12);
    let used: BTreeMap<u64, (String, String)> = enclosures[0]["used"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| (u["space"].as_u64().unwrap(), (u["kind"].as_str().unwrap().to_owned(), u["circuit"].as_str().unwrap_or("").to_owned())))
        .collect();
    assert_eq!(used[&1].1, "Kitchen", "{said}");
    assert_eq!(used[&5], ("breaker-2".to_owned(), "Water heater".to_owned()), "{said}");
    assert_eq!(used[&7], ("breaker-2".to_owned(), "Water heater".to_owned()), "{said}");
    assert_eq!(used[&11].1, "Dining", "the breaker moved after the reopen: {said}");
    assert!(!used.contains_key(&2), "its old space is free: {said}");
    assert!(said["conflicts"].as_array().unwrap().is_empty(), "{said}");
    let symbols: Vec<(String, bool)> =
        said["symbols"].as_array().unwrap().iter().map(|x| (x["circuit"].as_str().unwrap().to_owned(), x["ambiguous"].as_bool().unwrap())).collect();
    assert_eq!(symbols.len(), 3, "{said}");
    for circuit in ["Kitchen", "Water heater", "Entry lights"] {
        assert!(symbols.contains(&(circuit.to_owned(), false)), "{circuit}: {said}");
    }
    assert_eq!(glued(&s, 0), 6, "three connectors, both ends glued");
    let directory = directory_text(&s);
    let lines: Vec<&str> = directory.lines().collect();
    for line in ["1\tKitchen", "2\tSpare", "5\tWater heater", "7\ttied to 5", "9\tEntry lights", "10\tFiller", "11\tDining", "12\tSpare"] {
        assert!(lines.contains(&line), "{line:?} in {directory:?}");
    }
}

/// Each `.diacraft` drawing of the released examples (`site/downloads/0.2.6/garden-panel-examples.zip`, read and never written) opens, with no word about a missing stencil.
#[test]
fn the_released_examples_open_with_every_stencil_they_name() {
    let path = repository("site/downloads/0.2.6/garden-panel-examples.zip");
    let bytes = std::fs::read(&path).unwrap();
    let mut archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let drawings: Vec<(usize, String)> =
        archive.entries().iter().enumerate().map(|(k, e)| (k, e.written_name().to_owned())).filter(|(_, name)| name.ends_with(".diacraft")).collect();
    let names: Vec<&str> = drawings.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "basic/raised-bed.diacraft",
            "basic/residential-panel.diacraft",
            FROM_GARDEN_TEMPLATE,
            FROM_PANEL_TEMPLATE,
            "raised-bed-garden.diacraft",
            "residential-equipment.diacraft",
        ],
        "the drawings of the archive"
    );
    let dir = Dir::new();
    for (index, name) in drawings {
        let file = archive.inflate(index, &mut diacraft_container::Work::default()).unwrap();
        let path = dir.write(&name.replace('/', "-"), &file);
        let mut s = Session::isolated();
        let answer = run(&mut s, "file.open", json!({ "path": path }));
        let warnings = open_warnings(&answer);
        assert!(!warnings.iter().any(|w| w.to_lowercase().contains("stencil")), "{name}: {warnings:?}");
        assert!(answer["stencils"]["ignored"].as_u64().unwrap_or(0) == 0, "{name}: {answer}");
        assert!(s.document().unwrap().pages.get(0).is_some_and(|p| !p.shapes.is_empty()), "{name}: it has shapes");
    }
}
