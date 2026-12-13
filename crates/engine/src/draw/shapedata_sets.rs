//! Shape data sets: the named lists of field
//! definitions a drawing keeps, and what the commands do with them.
//!
//! **Where a set lives.** In the drawing's own [`diacraft_doc::ShapeDataSets`], since a set is no sheet. A set's field holds one text for each of ten cells; the text of its `LangID` is an LCID
//! number where a shape's is a language tag, its Ask cell is called `Ask` where a shape's is `Verify`, and an empty `Type` is a string. A set read from a file keeps every text
//! as written; a field made or changed here is written with its cells' values as text.
//!
//! **Apply** writes ordinary `Property` rows through the shape data writer ([`super::shapedata`]) and records the sets on the shape in `User.CPMSetList`, and the rows it put their fields in
//! in `User.DiaCraftSetRows`. **Delete** takes away, from each shape whose marker names the set, the rows the set's fields are in and the two records, and leaves the shape's other rows.
//!
//! **Project rules** (ours; census part 29, ask 4, reads what the reference does, and each line says what would change):
//!
//! * The marker's `Value` is the names of the sets applied, apart at semicolons in the order applied, and its `Prompt` is empty (flip: the form the census reads for two
//!   sets). A marker that is a set's name whole is read as that one set, so a file's name that holds a semicolon still counts. A name DiaCraft makes holds none.
//! * The owner's rule for two labels, 2026-12-13. A set's field goes to the shape's row that is the set's own: the row the set put it in before, or the row of its name that has its
//!   label, in any case. The set's cells are written over that row and the shape's value is kept when it had one. **A row of that name that holds a field of another label is not the set's: it stays as
//!   it is, and the set's field gets a new row**, its own name with the first of `_2`, `_3` and so on that no row of the shape and no field applied with it has, a new field of a
//!   shape. So the name says which field of the set it is, it cannot take the name of the set's next field (`Row_2`), and the same shape and sets always give the same name. Two sets that are
//!   applied together with a row of one name give one field when the labels are the same, with the cells of the set the drawing lists first, and else a field each. The reference
//!   application keeps the shape's field too, but leaves the set's in a new row with an empty label and the value 0 (census, 2026-12-13): that is not copied.
//! * A shape records in `User.DiaCraftSetRows` which of its rows each field of its sets is in, as a JSON object: the set's name, the field's row name in the set, the shape's row. So a set
//!   whose label is changed still finds the field it gave, and a field of the shape's own that has the row name of a set is never taken for the set's. A shape with no such record (a file another program
//!   saved) is read by row name and label, and the record is written before a set's labels change. A record past [`rows::MAX_RECORD_BYTES`] is not written.
//! * Remove existing data sets takes away the rows the fields of the sets the shape's marker names are in, but those that are fields of the sets now applied too, which are written over
//!   as above; the shape's own rows stay (flip: census ask 4). A row name that comes free so is free for the new sets.
//! * Define changes the set only, not the shapes it was applied to (flip: census ask 4).
//! * A row that is also a field of another set still applied to the shape stays.
//! * Census part 34 read it; the mixed case is ours. A shape whose `LockCustProp` is on, or a master whose first shape has it on, refuses the action as a whole: **delete** is refused when any
//!   shape or master the set was applied to has it on, and **apply** when any shape or master named has it on. A refused call changes nothing and makes no undo step, and delete and apply say the same
//!   words ([`protected_words`]). The census deleted a set applied to two shapes, one of them protected, and applied a set to one protected shape that had no Shape Data: each time the window showed a message with
//!   only an OK and no question, left the set listed, left every field and record as it was and added no undo step. Apply to a selection of free and protected shapes was not read: its message says "one or more
//!   shapes", so the whole call is refused (flip: that reading).
//!
//! **Hostile input.** A drawing holds at most [`diacraft_doc::MAX_SHAPE_DATA_SETS`] sets of [`diacraft_doc::MAX_SET_FIELDS`] fields; the texts of a set that a shape's field may not hold (control
//! characters, invisible marks) are left out of what is written to the shape, and a value the field's type does not take is not written.

mod rows;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Document, MAX_SET_FIELDS, MAX_SET_NAME_CHARS, MAX_SHAPE_DATA_SETS, MAX_SHAPE_DEPTH, Owner,
    Resolver, RowKey, SectionKey, SetField, ShapeDataSet, ShapeList, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome, lang,
};

use super::Problem;
use super::protect::{Lock, is_on};
use super::read::Reader;
use super::shapedata::{
    self, Field, FieldSpec, Kind, Listed, MAX_FIELDS, MAX_TEXT_CHARS, MAX_VALUE_CHARS, apply_at, calendar_name, is_hidden, is_language_tag, items_of,
    read_at, reads_as, shown_typed, type_number, typed_value,
};
use super::worked::Worked;
use rows::{Given, Held, MAX_RECORD_BYTES, Record, given_by, name_new, places};

/// The row of the `User` section that says which sets were applied to a shape.
pub const MARKER_ROW: &str = "CPMSetList";
/// The row of the `User` section that says which rows of the shape the fields of those sets are in.
pub const ROWS_ROW: &str = "DiaCraftSetRows";
/// The longest marker that is read, in bytes.
const MAX_MARKER_BYTES: usize = 64 * 1024;
/// The most shapes of a drawing one command looks through for markers.
const MAX_SHAPES_WALKED: usize = 2_000_000;

/// What a new set is made from.
#[derive(Clone, Debug)]
pub enum Source {
    /// One String field, `Property1`.
    New,
    /// A copy of the definitions of a shape's fields.
    Shape { page: u32, id: u32 },
    /// A copy of another set's fields.
    Set(String),
}

/// What a call to apply or delete sets did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Whether anything changed.
    pub changed: bool,
    /// How many shapes were written to.
    pub shapes: usize,
    /// What was left as it was, in words.
    pub notes: Vec<String>,
}

fn q(text: &str) -> String {
    format!("\"{}\"", crate::error::shown(text))
}

/// The name a set is given by a command: trimmed, not blank, at most [`MAX_SET_NAME_CHARS`] characters, with no control character and no semicolon (the marker lists names apart at them).
pub fn checked_name(text: &str) -> Result<String, Problem> {
    let name = text.trim();
    if name.is_empty() {
        return Err(Problem::bad("a shape data set needs a name"));
    }
    if name.chars().count() > MAX_SET_NAME_CHARS {
        return Err(Problem::bad(format!("the name of a shape data set is at most {MAX_SET_NAME_CHARS} characters")));
    }
    if name.chars().any(is_hidden) {
        return Err(Problem::bad("the name of a shape data set must not hold control characters or invisible marks"));
    }
    if name.contains(';') {
        return Err(Problem::bad("the name of a shape data set must not hold a semicolon: a shape lists its sets by name, apart at semicolons"));
    }
    Ok(name.to_owned())
}

/// The place of the set named `name`, which the drawing must have.
fn found(doc: &Document, name: &str) -> Result<usize, Problem> {
    doc.shape_data_sets.position(name).ok_or_else(|| {
        let have: Vec<String> = doc.shape_data_sets.sets.iter().take(20).map(|s| s.name.to_string()).collect();
        Problem::bad(format!(
            "the drawing has no shape data set named {} (it has {})",
            q(name),
            if have.is_empty() { "none".to_owned() } else { have.join(", ") }
        ))
    })
}

fn taken(name: &str) -> Problem {
    Problem::bad(format!("the drawing already has a shape data set named {}", q(name)))
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the protection

/// The heading of the refusal a protected shape gives: the window shows it as the heading of its message, with [`PROTECTED_DETAIL`] under it.
pub const PROTECTED_HEADING: &str = "Shape Data definitions are protected";
/// What stands under [`PROTECTED_HEADING`]: which lock it is and how to clear it (`LockCustProp` has no box in the Protection dialog, so the ShapeSheet is the way).
pub const PROTECTED_DETAIL: &str = "One or more of the shapes have LockCustProp on, so nothing was changed. Set LockCustProp to 0 in the ShapeSheet of each of them, then try again.";

/// The words delete and apply refuse in when a shape they would change is protected.
pub fn protected_words() -> String {
    format!("{PROTECTED_HEADING}. {PROTECTED_DETAIL}")
}

fn protected() -> Problem {
    Problem::failed(protected_words())
}

fn is_protected(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    is_on(reader, &SheetRef::Shape(at.clone()), Lock::CustProp)
}

/// Whether deleting the set `name` would be refused: some shape or master it was applied to has `LockCustProp` on. The window asks it before it asks whether to delete.
pub fn delete_is_protected(doc: &Document, name: &str) -> Result<bool, Problem> {
    found(doc, name)?;
    let holders = marked(doc, name, false)?;
    let reader = Reader::new(doc);
    Ok(holders.iter().any(|(shape, _)| is_protected(&reader, shape)))
}

/// Whether applying sets to the shapes `ids` of the page `page` would be refused: some shape named has `LockCustProp` on.
pub fn apply_is_protected(doc: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (_, passed) = super::protect::split_own(doc, page, ids, Lock::CustProp)?;
    Ok(!passed.is_empty())
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- a set's field and a shape's

/// A text of a set's cell as a shape's field holds it: no control characters or invisible marks (`lines` keeps line breaks and tabs), and cut at `most` characters.
fn clean(text: &str, most: usize, lines: bool) -> String {
    text.chars().filter(|c| !is_hidden(*c) || lines && matches!(c, '\n' | '\t')).take(most).collect()
}

/// The language tag a set's `LangID` stands for: the tag of an LCID number, or the text when it is a tag already. A number no tag is paired with is none.
fn tag_of(cell: &str) -> Option<String> {
    let text = cell.trim();
    match text.parse::<u32>() {
        Ok(lcid) => lang::from_lcid(lcid).map(|tag| tag.as_str().to_owned()),
        Err(_) => is_language_tag(text).then(|| text.to_owned()),
    }
}

/// A shape's `LangID` as a set holds it: the LCID of its tag, a number as it is, and empty for a tag with no number.
fn lcid_of(lang_id: Option<&str>) -> String {
    let Some(text) = lang_id.map(str::trim) else { return String::new() };
    if text.parse::<u32>().is_ok() {
        return text.to_owned();
    }
    lang::parse(text).ok().and_then(|tag| lang::to_lcid(&tag)).map(|n| n.to_string()).unwrap_or_default()
}

fn flag_of(cell: &str) -> bool {
    match cell.trim().to_ascii_lowercase().as_str() {
        "" | "false" => false,
        "true" => true,
        other => other.parse::<f64>().is_ok_and(|n| n != 0.0 && !n.is_nan()),
    }
}

/// A set's field as a shape's field reads: what `shapedata.sets` lists, and what a definition of the set starts from. Its `value` is the typed text the set keeps.
pub fn field_of(field: &SetField) -> Field {
    let type_text = field.cell("Type").trim();
    let type_code = if type_text.is_empty() { Some(0) } else { type_text.parse::<f64>().ok().and_then(type_number) };
    let known = type_code.and_then(Kind::from_code);
    let kind = known.unwrap_or(Kind::String);
    let format = field.cell("Format").to_owned();
    let value = field.cell("Value").to_owned();
    let lang_cell = field.cell("LangID");
    Field {
        row: field.row.to_string(),
        label: field.cell("Label").to_owned(),
        kind,
        known: known.is_some(),
        type_code,
        shown: shown_typed(kind, &value, &format),
        items: if kind.is_list() { items_of(&format) } else { Vec::new() },
        format,
        value,
        unit: None,
        formula: None,
        prompt: field.cell("Prompt").to_owned(),
        sort_key: field.cell("SortKey").to_owned(),
        invisible: flag_of(field.cell("Invisible")),
        ask: flag_of(field.cell("Ask")),
        lang_id: tag_of(lang_cell).or_else(|| (!lang_cell.is_empty()).then(|| lang_cell.to_owned())),
        calendar: field.cell("Calendar").trim().parse().ok(),
    }
}

fn flag_text(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// The texts of the ten cells of a field made here: `value` is the typed text.
fn cell_text(field: &Field, value: &str, cell: &str) -> String {
    match cell {
        "Label" => field.label.clone(),
        "Prompt" => field.prompt.clone(),
        // 0, a string, is written as empty, as the files hold it.
        "Type" => field.type_code.filter(|c| *c != 0).map(|c| c.to_string()).unwrap_or_default(),
        "Format" => field.format.clone(),
        "Value" => value.to_owned(),
        "SortKey" => field.sort_key.clone(),
        "Invisible" => flag_text(field.invisible).to_owned(),
        "Ask" => flag_text(field.ask).to_owned(),
        "LangID" => lcid_of(field.lang_id.as_deref()),
        "Calendar" => field.calendar.map(|c| c.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

fn new_set_field(field: &Field, value: &str) -> SetField {
    SetField::new(&field.row, |cell| cell_text(field, value, cell))
}

/// The one field a new set holds.
fn first_field() -> SetField {
    let blank = Field {
        row: "Property1".to_owned(),
        label: "Property1".to_owned(),
        kind: Kind::String,
        known: true,
        type_code: Some(0),
        format: String::new(),
        value: String::new(),
        unit: None,
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    };
    new_set_field(&blank, "")
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- add, rename, define

/// Adds a set named `name` made from `source`.
pub fn add(doc: &mut Document, name: &str, source: &Source) -> Result<(), Problem> {
    let name = checked_name(name)?;
    if doc.shape_data_sets.is_taken(&name, None) {
        return Err(taken(&name));
    }
    if doc.shape_data_sets.sets.len() >= MAX_SHAPE_DATA_SETS {
        return Err(Problem::bad(format!("a drawing holds at most {MAX_SHAPE_DATA_SETS} shape data sets")));
    }
    let fields = match source {
        Source::New => vec![first_field()],
        Source::Shape { page, id } => shapedata::read_fields(doc, *page, *id)?
            .fields
            .iter()
            .map(|f| new_set_field(f, &typed_value(f.kind, &f.value, f.unit.as_deref())))
            .collect(),
        Source::Set(from) => {
            let at = found(doc, from)?;
            doc.shape_data_sets.sets.get(at).map(|s| s.fields.clone()).unwrap_or_default()
        }
    };
    let set = ShapeDataSet { name: Arc::from(name.as_str()), fields, kept: Default::default() };
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    sets.add(set).map_err(|e| Problem::bad(e.to_string()))?;
    sets.check().map_err(|e| Problem::bad(e.to_string()))
}

/// Gives the set `from` the name `to`, and writes the new name into the marker of every shape that names it, so that Delete still finds them (flip: census ask 4). → whether anything
/// changed.
pub fn rename(doc: &mut Document, from: &str, to: &str) -> Result<bool, Problem> {
    let at = found(doc, from)?;
    let to = checked_name(to)?;
    if to == from {
        return Ok(false);
    }
    if doc.shape_data_sets.is_taken(&to, Some(at)) {
        return Err(taken(&to));
    }
    // Written where a shape holds the marker or the record itself: one that takes it from a master follows the master's.
    let holders: Vec<(ShapeRef, Vec<String>)> = marked(doc, from, false)?;
    for (shape, names) in holders {
        if holds_user(doc, &shape, ROWS_ROW) {
            let mut record = on_shape(doc, &shape).1;
            record.rename(from, &to);
            write_user(doc, &shape, ROWS_ROW, record.text().as_deref())?;
        }
        if holds_user(doc, &shape, MARKER_ROW) {
            let renamed: Vec<String> = names.into_iter().map(|n| if n == from { to.clone() } else { n }).collect();
            write_marker(doc, &shape, &renamed)?;
        }
    }
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let set = sets.sets.get_mut(at).ok_or_else(|| Problem::failed("the set went away"))?;
    Arc::make_mut(set).name = Arc::from(to.as_str());
    Ok(true)
}

/// Defines the whole list of fields of the set `name`, as `shapedata.define` defines a shape's. The shapes the set was applied to do not change. → whether anything
/// changed, and the notes of a change of type.
pub fn define(doc: &mut Document, name: &str, specs: &[FieldSpec]) -> Result<(bool, Vec<String>), Problem> {
    let at = found(doc, name)?;
    let set = Arc::clone(doc.shape_data_sets.sets.get(at).ok_or_else(|| Problem::failed("the set went away"))?);
    let current = Listed { fields: set.fields.iter().map(field_of).collect() };
    let (planned, notes) = shapedata::planned(&current, specs)?;
    if planned.len() > MAX_SET_FIELDS {
        return Err(Problem::bad(format!("a shape data set holds at most {MAX_SET_FIELDS} fields")));
    }
    let mut by_row: HashMap<&str, (&SetField, &Field)> = HashMap::new();
    for (old, read) in set.fields.iter().zip(current.fields.iter()) {
        by_row.entry(&old.row).or_insert((old, read));
    }
    let fields: Vec<SetField> = planned
        .iter()
        .map(|p| {
            let value = p.value.as_ref().map(|(v, u)| typed_value(p.field.kind, v, u.as_deref()));
            match by_row.get(p.field.row.as_str()).filter(|_| !p.is_new) {
                None => new_set_field(&p.field, value.as_deref().unwrap_or_default()),
                // A field the set had keeps every cell as written but those the definition changed.
                Some((old, read)) => {
                    let mut kept = (*old).clone();
                    let now = &p.field;
                    for (cell, differs) in [
                        ("Label", now.label != read.label),
                        ("Prompt", now.prompt != read.prompt),
                        ("Type", now.type_code != read.type_code),
                        ("Format", now.format != read.format),
                        ("SortKey", now.sort_key != read.sort_key),
                        ("Invisible", now.invisible != read.invisible),
                        ("Ask", now.ask != read.ask),
                        ("LangID", now.lang_id != read.lang_id),
                        ("Calendar", now.calendar != read.calendar),
                    ] {
                        if differs {
                            kept.put(cell, &cell_text(now, "", cell));
                        }
                    }
                    if let Some(value) = value.as_deref().filter(|v| *v != read.value) {
                        kept.put("Value", value);
                    }
                    kept
                }
            }
        })
        .collect();
    if fields == set.fields {
        return Ok((false, notes));
    }
    // A shape with no record of its rows knows the set's fields by their labels, so the rows are written down before a label changes.
    if fields.iter().any(|now| by_row.get(&*now.row).is_some_and(|(old, _)| old.cell("Label") != now.cell("Label"))) {
        record_rows(doc, &set)?;
    }
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let held = sets.sets.get_mut(at).ok_or_else(|| Problem::failed("the set went away"))?;
    Arc::make_mut(held).fields = fields;
    sets.check().map_err(|e| Problem::bad(e.to_string()))?;
    Ok((true, notes))
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the marker

fn user() -> SectionKey {
    SectionKey::new("User", None)
}

/// The names a marker's text lists.
fn names_in(doc: &Document, text: &str) -> Vec<String> {
    if doc.shape_data_sets.set(text).is_some() {
        return vec![text.to_owned()];
    }
    text.split(';').map(str::trim).filter(|n| !n.is_empty()).take(MAX_SHAPE_DATA_SETS).map(str::to_owned).collect()
}

/// The text of the shape's `User` row `name`, its own or its master's, when it has one of at most `most` bytes.
fn user_text<'d>(res: &Resolver<'d>, worked: &Worked<'d>, at: &ShapeRef, name: &str, most: usize) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let section = user();
    let rows = res.effective_rows_within(&sheet, &section, shapedata::MAX_ROWS)?.ok()?;
    let row = rows.iter().find(|r| matches!(&r.key, RowKey::Name(n) if n.eq_ignore_ascii_case(name)))?;
    worked.row(&sheet, &section, row).text("Value").filter(|text| text.len() <= most)
}

/// The names the shape's marker lists, its own or its master's; none for a shape with no marker or an empty one.
fn marker_of<'d>(doc: &'d Document, res: &Resolver<'d>, worked: &Worked<'d>, at: &ShapeRef) -> Vec<String> {
    user_text(res, worked, at, MARKER_ROW, MAX_MARKER_BYTES).map(|text| names_in(doc, &text)).unwrap_or_default()
}

/// What the shape says of its sets: the names its marker lists and its record of their rows.
fn on_shape(doc: &Document, at: &ShapeRef) -> (Vec<String>, Record) {
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let record = user_text(&res, &worked, at, ROWS_ROW, MAX_RECORD_BYTES).map(|text| Record::read(&text)).unwrap_or_default();
    (marker_of(doc, &res, &worked, at), record)
}

/// Brings back the rows of the shape's section `section` that it has marked deleted (rows of its master it took away) and whose names `wanted` takes. → whether there was one.
fn revive(doc: &mut Document, at: &ShapeRef, section: &str, wanted: impl Fn(&str) -> bool) -> Result<bool, Problem> {
    let key = SectionKey::new(section, None);
    let deleted: Vec<Arc<str>> = doc
        .shape(at)
        .and_then(|s| s.sheet.section(&key))
        .map(|s| s.rows.iter().filter(|r| r.del).filter_map(|r| r.name.clone()).filter(|n| wanted(n)).take(MAX_FIELDS).collect())
        .unwrap_or_default();
    for name in &deleted {
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        counted.row_mut(&key, &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?.del = false;
    }
    Ok(!deleted.is_empty())
}

/// Whether the shape has a `User` row `name` of its own (not only its master's).
fn holds_user(doc: &Document, at: &ShapeRef, name: &str) -> bool {
    doc.shape(at)
        .and_then(|s| s.sheet.section(&user()))
        .is_some_and(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name))))
}

/// Every shape of the drawing, those of the masters first and then those of the pages, group members after their group.
fn every_shape(doc: &Document) -> Result<Vec<ShapeRef>, Problem> {
    fn walk(top: &ShapeList, owner: Owner, out: &mut Vec<ShapeRef>) -> Result<(), Problem> {
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(top, Vec::new())];
        while let Some((list, path)) = stack.pop() {
            for (at, shape) in list.iter().enumerate() {
                if shape.del {
                    continue;
                }
                let mut here = path.clone();
                here.push(u32::try_from(at).unwrap_or(u32::MAX));
                if out.len() >= MAX_SHAPES_WALKED {
                    return Err(Problem::failed("the drawing has too many shapes to look through for shape data sets"));
                }
                out.push(ShapeRef { owner, path: here.clone() });
                if here.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    stack.push((&shape.children, here));
                }
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    for master in doc.masters.iter() {
        walk(&master.shapes, Owner::Master(master.id), &mut out)?;
    }
    for page in doc.pages.iter() {
        walk(&page.shapes, Owner::Page(page.id), &mut out)?;
    }
    Ok(out)
}

/// The shapes whose marker names `set`, each with every name the marker lists; with `own` only those that hold the marker themselves.
fn marked(doc: &Document, set: &str, own: bool) -> Result<Vec<(ShapeRef, Vec<String>)>, Problem> {
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut out = Vec::new();
    for shape in every_shape(doc)? {
        if own && !holds_user(doc, &shape, MARKER_ROW) {
            continue;
        }
        let names = marker_of(doc, &res, &worked, &shape);
        if names.iter().any(|n| n == set) {
            out.push((shape, names));
        }
    }
    Ok(out)
}

/// Writes the shape's marker: the names apart at semicolons, or no marker at all when there is none.
fn write_marker(doc: &mut Document, at: &ShapeRef, names: &[String]) -> Result<(), Problem> {
    write_user(doc, at, MARKER_ROW, (!names.is_empty()).then(|| names.join(";")).as_deref())
}

/// Writes the shape's `User` row `name`, one of the two that say what sets it has: the text `value`, or no row at all for none.
fn write_user(doc: &mut Document, at: &ShapeRef, name: &str, value: Option<&str>) -> Result<(), Problem> {
    let before = doc.clone();
    let sheet = SheetRef::Shape(at.clone());
    let addr = |cell: &str| CellAddr::in_row("User", None, RowKey::name(name), cell);
    let Some(value) = value else {
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        if shape.sheet.section(&user()).is_some() {
            let mut counted = shape.counted_sheet();
            let section = counted.section_mut(&user()).map_err(|e| Problem::failed(e.to_string()))?;
            section.retain_rows(|row| !row.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)));
        }
        // A row the shape takes from its master is marked deleted here.
        let res = Resolver::new(doc);
        let inherited = matches!(res.effective_rows_within(&sheet, &user(), shapedata::MAX_ROWS), Some(Ok(rows))
            if rows.iter().any(|r| matches!(&r.key, RowKey::Name(n) if n.eq_ignore_ascii_case(name))));
        drop(res);
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        if inherited {
            let mut counted = shape.counted_sheet();
            let row = counted.row_mut(&user(), &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?;
            row.del = true;
        } else if shape.sheet.section(&user()).is_some_and(|s| s.rows.is_empty() && s.cells.is_empty()) {
            shape.counted_sheet().retain_sections(|s| s.name.as_str() != "User");
        }
        return shapedata::settle_written(doc, &before, at, vec![(sheet, addr("Value"))]);
    };
    revive(doc, at, "User", |n| n.eq_ignore_ascii_case(name))?;
    let value = Cell::constant(Value::from_text(value)).with_unit("STR");
    let mut writes = vec![(sheet.clone(), CellWrite { addr: addr("Value"), edit: CellEdit::Cell(value), origin: WriteOrigin::AutomationForce })];
    // A new row has its prompt, empty (the files' texts vary and none is documented).
    if !holds_user(doc, at, name) {
        let prompt = Cell::constant(Value::from_text("")).with_unit("STR");
        writes.push((sheet.clone(), CellWrite { addr: addr("Prompt"), edit: CellEdit::Cell(prompt), origin: WriteOrigin::Drawing }));
    }
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("the shape's record of its shape data sets is protected by GUARD and cannot be changed"));
    }
    // A value the shape took from its master has the master's unit until the shape's own cell has its own.
    let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    let row = counted.row_mut(&user(), &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?;
    if let Some(cell) = row.cells.get_mut(&CellName::new("Value")) {
        cell.unit = Some(Arc::from("STR"));
    }
    shapedata::settle_written(doc, &before, at, vec![(sheet, addr("Value"))])
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- apply

/// What a set's field gives a shape's, all but the row and the value.
fn spec_of(given: &Given) -> FieldSpec {
    let field = &given.field;
    let items = field.format.split(';').filter(|i| !i.is_empty()).count();
    FieldSpec {
        label: Some(given.label.clone()),
        kind: field.known.then_some(field.kind),
        format: (!field.kind.is_list() || items <= shapedata::MAX_ITEMS).then(|| clean(&field.format, MAX_VALUE_CHARS, false)),
        prompt: Some(clean(&field.prompt, MAX_TEXT_CHARS, true)),
        sort_key: Some(clean(&field.sort_key, MAX_TEXT_CHARS, false)),
        invisible: Some(field.invisible),
        ask: Some(field.ask),
        lang_id: field.lang_id.clone().filter(|t| is_language_tag(t)),
        calendar: field.calendar.filter(|c| calendar_name(*c).is_some()),
        ..FieldSpec::default()
    }
}

/// The value a set's field gives a shape's, `None` when it has none or its type does not take it (which `notes` says).
fn value_of(field: &Field, notes: &mut Vec<String>) -> Option<String> {
    let value = clean(&field.value, MAX_VALUE_CHARS, true);
    if value.is_empty() {
        return None;
    }
    let taken = reads_as(field.kind, &value, &items_of(&field.format));
    if !taken {
        let note = format!("the value {} of {} does not read as a {}: it was left out", q(&value), q(&field.row), field.kind.label().to_lowercase());
        if notes.len() < 20 && !notes.contains(&note) {
            notes.push(note);
        }
    }
    taken.then_some(value)
}

/// Whether a shape's field has a value: a text that is not empty, and not a date never set.
fn has_value(field: &Field) -> bool {
    !typed_value(field.kind, &field.value, field.unit.as_deref()).is_empty()
}

/// Applies the sets named to each shape:. With `remove_existing` the sets the shapes had are replaced by these.
pub fn apply(doc: &mut Document, targets: &[ShapeRef], names: &[String], remove_existing: bool) -> Result<Outcome, Problem> {
    if names.is_empty() {
        return Err(Problem::bad("name at least one shape data set"));
    }
    let mut at = Vec::with_capacity(names.len());
    for name in names {
        at.push(found(doc, name)?);
    }
    at.sort_unstable();
    at.dedup();
    // One protected shape refuses the whole call, before any shape is written to.
    {
        let reader = Reader::new(doc);
        if targets.iter().any(|target| is_protected(&reader, target)) {
            return Err(protected());
        }
    }
    let sets: Vec<Arc<ShapeDataSet>> = at.iter().filter_map(|at| doc.shape_data_sets.sets.get(*at).cloned()).collect();
    let work = Applying {
        ticked: sets.iter().map(|s| s.name.to_string()).collect(),
        given: sets.iter().flat_map(|s| given_by(s)).collect(),
        remove_existing,
    };
    let mut known = Known::default();
    let mut out = Outcome::default();
    for target in targets {
        if work.to_shape(doc, target, &mut known, &mut out.notes)? {
            out.changed = true;
            out.shapes = out.shapes.saturating_add(1);
        }
    }
    Ok(out)
}

/// The fields of the sets that shapes have, worked out once for each set.
#[derive(Default)]
struct Known(HashMap<String, Vec<Given>>);

impl Known {
    /// Works out the sets `names` that the drawing has.
    fn learn(&mut self, doc: &Document, names: &[String]) {
        for name in names {
            if !self.0.contains_key(name) {
                self.0.insert(name.clone(), doc.shape_data_sets.set(name).map(|set| given_by(set)).unwrap_or_default());
            }
        }
    }

    /// The fields of the sets `names`, in their order.
    fn fields<'a>(&'a self, names: impl Iterator<Item = &'a String>) -> impl Iterator<Item = &'a Given> {
        names.filter_map(|name| self.0.get(name)).flatten()
    }
}

/// The rows of the shape (`held`) that the fields `given` are in.
fn homes<'g>(held: &Held<'_>, record: &Record, given: impl Iterator<Item = &'g Given>) -> HashSet<String> {
    given.filter_map(|g| held.home(record, g)).map(|f| f.row.clone()).collect()
}

/// A field of the shape that a list of fields keeps as it is.
fn kept(field: &Field) -> FieldSpec {
    FieldSpec { row: Some(field.row.clone()), ..FieldSpec::default() }
}

/// Takes the rows `gone` away from the shape and leaves its others as they are. → whether it had one of them.
fn take_rows(doc: &mut Document, at: &ShapeRef, gone: &HashSet<String>) -> Result<bool, Problem> {
    let current = read_at(doc, at)?;
    let keep: Vec<FieldSpec> = current.fields.iter().filter(|f| !gone.contains(&f.row)).map(kept).collect();
    if keep.len() == current.fields.len() {
        return Ok(false);
    }
    apply_at(doc, at, &keep, true)?;
    Ok(true)
}

/// The names of the rows of its master that the shape has marked deleted in its `Property` section.
fn deleted_fields(doc: &Document, at: &ShapeRef) -> Vec<String> {
    doc.shape(at)
        .and_then(|s| s.sheet.section(&SectionKey::new("Property", None)))
        .map(|s| s.rows.iter().filter(|r| r.del).filter_map(|r| r.name.as_deref().map(str::to_owned)).take(shapedata::MAX_ROWS).collect())
        .unwrap_or_default()
}

/// The sets one call applies.
struct Applying {
    /// Their names, in the order the drawing lists them.
    ticked: Vec<String>,
    /// Their fields, in that order.
    given: Vec<Given>,
    remove_existing: bool,
}

impl Applying {
    /// Gives the shape the fields. → whether it changed.
    fn to_shape(&self, doc: &mut Document, target: &ShapeRef, known: &mut Known, notes: &mut Vec<String>) -> Result<bool, Problem> {
        let (marker, record) = on_shape(doc, target);
        known.learn(doc, &marker);
        // The fields of the shape's other sets, which stay.
        let staying: Vec<&Given> =
            if self.remove_existing { Vec::new() } else { known.fields(marker.iter().filter(|n| !self.ticked.contains(n))).collect() };
        let mut changed = self.bring_back(doc, target, &record, &staying)?;
        let mut current = read_at(doc, target)?;
        let held = Held::of(&current.fields);
        let mut places = places(&held, &record, &self.given, &staying);
        if self.remove_existing {
            let mut gone = homes(&held, &record, known.fields(marker.iter()));
            gone.retain(|row| !places.over.contains_key(row));
            if take_rows(doc, target, &gone)? {
                changed = true;
                current = read_at(doc, target)?;
            }
        }
        // A row deleted here takes no write, so its name is not free either.
        let mut taken: HashSet<String> =
            current.fields.iter().map(|f| f.row.to_lowercase()).chain(deleted_fields(doc, target).iter().map(|n| n.to_lowercase())).collect();
        let new = name_new(&self.given, &mut places.of, &mut taken);
        if current.fields.len().saturating_add(new.len()) > MAX_FIELDS {
            return Err(Problem::bad(format!("a shape holds at most {MAX_FIELDS} shape data fields, and these sets would give it more")));
        }
        let mut specs: Vec<FieldSpec> = Vec::with_capacity(current.fields.len().saturating_add(new.len()));
        for field in &current.fields {
            let mut spec = kept(field);
            if let Some(given) = places.over.get(&field.row).and_then(|n| self.given.get(*n)) {
                spec = FieldSpec { row: spec.row, ..spec_of(given) };
                if !has_value(field) {
                    spec.value = value_of(&given.field, notes);
                }
            }
            specs.push(spec);
        }
        for (n, name) in new {
            let Some(given) = self.given.get(n) else { continue };
            specs.push(FieldSpec { name: Some(name), value: value_of(&given.field, notes), ..spec_of(given) });
        }
        changed |= apply_at(doc, target, &specs, true)?.changed;
        let mut names = if self.remove_existing { Vec::new() } else { marker.clone() };
        names.extend(self.ticked.iter().filter(|n| self.remove_existing || !marker.contains(n)).cloned());
        if names != marker {
            write_marker(doc, target, &names)?;
            changed = true;
        }
        // A shape nothing else changed on says by its rows' names and labels what a record would.
        if changed {
            let now = self.record(record.clone(), &names, &places.of, &taken);
            if now != record {
                write_user(doc, target, ROWS_ROW, now.text().as_deref())?;
            }
        }
        Ok(changed)
    }

    /// Brings back the rows the shape took from its master and lost again that the fields go to, since a deleted row takes no write. A row of a field's name that is no field of the set stays deleted.
    fn bring_back(&self, doc: &mut Document, target: &ShapeRef, record: &Record, staying: &[&Given]) -> Result<bool, Problem> {
        let mut names: HashSet<String> = self.given.iter().flat_map(|g| g.row_names(record)).collect();
        let deleted: HashSet<String> = deleted_fields(doc, target).iter().map(|n| n.to_lowercase()).collect();
        names.retain(|name| deleted.contains(name));
        if names.is_empty() {
            return Ok(false);
        }
        // Their labels are read in a copy that has them all.
        let mut copy = doc.clone();
        revive(&mut copy, target, "Property", |n| names.contains(&n.to_lowercase()))?;
        let there = read_at(&copy, target)?;
        let wanted: HashSet<String> =
            places(&Held::of(&there.fields), record, &self.given, staying).over.keys().map(|row| row.to_lowercase()).collect();
        revive(doc, target, "Property", |n| wanted.contains(&n.to_lowercase()))
    }

    /// The shape's record `record` with the rows the fields are in now: `names` are its sets, `of` the row of each field and `taken` the names of its rows, lower case.
    fn record(&self, mut record: Record, names: &[String], of: &[Option<String>], taken: &HashSet<String>) -> Record {
        record.keep(names, taken);
        for set in &self.ticked {
            let places: BTreeMap<String, String> = self
                .given
                .iter()
                .zip(of)
                .filter(|(given, _)| given.set == *set)
                .filter_map(|(given, row)| Some((given.row.clone(), row.clone()?)))
                .collect();
            record.put(set, places);
        }
        record
    }
}

/// Writes down, on each shape whose marker names `set` and that has no record of its rows (a file another program saved), the rows the set's fields are in, which their labels say until the set's
/// change. A shape whose fields cannot be read is left as it is.
fn record_rows(doc: &mut Document, set: &ShapeDataSet) -> Result<(), Problem> {
    let given = given_by(set);
    for (shape, _) in marked(doc, &set.name, true)? {
        let (_, mut record) = on_shape(doc, &shape);
        if record.has(&set.name) {
            continue;
        }
        let Ok(current) = read_at(doc, &shape) else { continue };
        let held = Held::of(&current.fields);
        let places: BTreeMap<String, String> = given.iter().filter_map(|g| held.home(&record, g).map(|f| (g.row.clone(), f.row.clone()))).collect();
        if !places.is_empty() {
            record.put(&set.name, places);
            write_user(doc, &shape, ROWS_ROW, record.text().as_deref())?;
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- delete

/// Deletes the set `name` and takes the rows it put on shapes away from them: from each shape whose marker names it, the rows its fields are in and what the marker and the record say
/// of it. A row that is a field of a set still applied there too stays. A shape or master it was applied to that has `LockCustProp` on refuses the whole delete,
/// before anything is changed. The drawing's element of the sets stays, empty when this was the last.
pub fn delete(doc: &mut Document, name: &str) -> Result<Outcome, Problem> {
    let at = found(doc, name)?;
    // Found before any is changed: a shape that takes the marker from its master would not show it once the master's is gone.
    let holders = marked(doc, name, false)?;
    {
        let reader = Reader::new(doc);
        if holders.iter().any(|(shape, _)| is_protected(&reader, shape)) {
            return Err(protected());
        }
    }
    // What each is to lose is worked out before any is changed too: a shape whose master has lost the set's field would show only the field that stays.
    let mut known = Known::default();
    let mut losses = Vec::with_capacity(holders.len());
    for (shape, mut names) in holders {
        known.learn(doc, &names);
        names.retain(|n| n != name);
        let record = on_shape(doc, &shape).1;
        let current = read_at(doc, &shape)?;
        let held = Held::of(&current.fields);
        let mut gone = homes(&held, &record, known.fields(std::iter::once(&name.to_owned())));
        let still = homes(&held, &record, known.fields(names.iter()));
        gone.retain(|row| !still.contains(row));
        losses.push((shape, names, record, gone));
    }
    let mut out = Outcome { changed: true, ..Outcome::default() };
    for (shape, remaining, mut record, gone) in losses {
        take_rows(doc, &shape, &gone)?;
        record.remove(name);
        // A shape that takes the two from a master that was rewritten before it says so already, and keeps following the master.
        let (marker_now, record_now) = on_shape(doc, &shape);
        if marker_now != remaining {
            write_marker(doc, &shape, &remaining)?;
        }
        if record_now != record {
            write_user(doc, &shape, ROWS_ROW, record.text().as_deref())?;
        }
        out.shapes = out.shapes.saturating_add(1);
    }
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    if at < sets.sets.len() {
        sets.sets.remove(at);
    }
    Ok(out)
}
