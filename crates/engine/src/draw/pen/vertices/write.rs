//! Writing an edit of points back as cells: the rows that changed (or every row, when the frame is refitted) as the shares of the box, local to the shape, the
//! frame and the pin written so that nothing else moves on the page, and the document settled. **A drawn line** (1-D, `draw/pen/oned.rs`) is written in its own way
//! One segment keeps it 1-D, its ends, `Height` and `LocPinY` taking the new path; a second segment makes it 2-D first.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Document, Row, Rows, Section, Shape, ShapeRef, SheetRef};
use kurbo::{Point, Rect};

use super::read::{Model, Vr};
use crate::draw::pen::bounds::bounds;
use crate::draw::pen::oned::{self, OneD, is_one_segment};
use crate::draw::shapeops::{CRow, Frame, rel_row_of, row_of};
use crate::draw::{Problem, Reader, checked, settle, shape_mut, write_length};

/// The cells of a row an edit writes.
const WRITTEN: [&str; 6] = ["X", "Y", "A", "B", "C", "D"];

/// What an edit of one section is: its rows as they are to be (in the order of the path, each with its `IX`), and the `IX` of the rows that went.
pub(super) struct Change {
    /// The place of the section among the model's.
    pub section: usize,
    pub rows: Vec<Vr>,
    pub removed: Vec<u32>,
}

/// What a committed edit made, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Done {
    /// The `IX` of the section edited.
    pub section: u32,
    /// How many rows it has now.
    pub rows: usize,
    /// The size of the shape's box.
    pub width: f64,
    pub height: f64,
    /// Whether the document changed.
    pub changed: bool,
}

/// The box round the paths of the sections, each given as its rows; `None` when they draw nothing.
fn box_of(sections: &[Vec<CRow>]) -> Option<Rect> {
    sections.iter().filter(|rows| !rows.is_empty()).filter_map(|rows| bounds(rows)).reduce(|a, b| a.union(b))
}

/// Whether two boxes are the same one, to the noise of the arithmetic.
fn same_box(a: Rect, b: Rect) -> bool {
    let scale = 1.0 + [a.x0, a.y0, a.x1, a.y1, b.x0, b.y0, b.x1, b.y1].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    [(a.x0, b.x0), (a.y0, b.y0), (a.x1, b.x1), (a.y1, b.y1)].iter().all(|(p, q)| (p - q).abs() <= 1.0e-9 * scale)
}

/// The row as it is written: a relative row stays relative.
fn written(vr: &Vr, frame: &Frame) -> Arc<Row> {
    if vr.rel
        && let Some(row) = rel_row_of(&vr.row, vr.ix, frame)
    {
        return row;
    }
    row_of(&vr.row, vr.ix, frame)
}

/// Puts `row` in a list of rows in place of the row with its `IX`, or among them in the order of the `IX`.
fn place(list: &mut Vec<Arc<Row>>, row: Arc<Row>) {
    match list.iter().position(|r| r.ix == row.ix) {
        Some(at) => {
            if let Some(slot) = list.get_mut(at) {
                *slot = row;
            }
        }
        None => {
            let at = list.iter().position(|r| r.ix > row.ix).unwrap_or(list.len());
            list.insert(at, row);
        }
    }
}

/// The `IX` of the rows of the section `section` of the shape's master, which an instance inherits.
fn inherited(doc: &Document, at: &ShapeRef, section: u32) -> BTreeSet<u32> {
    let reader = Reader::new(doc);
    let res = reader.resolver();
    let Ok(Some(step)) = res.master_step(at) else { return BTreeSet::new() };
    let Some(master) = res.shape(&step.shape) else { return BTreeSet::new() };
    master
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "Geometry" && s.ix == Some(section) && !s.del)
        .map(|s| s.rows.iter().filter(|r| !r.del).filter_map(|r| r.ix).collect())
        .unwrap_or_default()
}

/// Puts `rows` into the shape's own section `ix` (made when the shape has none, as an instance has not), and takes `removed` out: a row the master holds is marked deleted here
/// (`Del`), one the shape holds itself goes.
fn put_rows(shape: &mut Shape, ix: u32, rows: &[Arc<Row>], removed: &[u32], inherited: &BTreeSet<u32>) {
    let position = shape.sheet.sections.iter().position(|s| s.name.as_str() == "Geometry" && s.ix == Some(ix) && !s.del);
    let mut section: Section = match position.and_then(|p| shape.sheet.sections.get(p)) {
        Some(held) => (**held).clone(),
        None => Section::new("Geometry", Some(ix)),
    };
    let mut list: Vec<Arc<Row>> = section.rows.iter().cloned().collect();
    for row in rows {
        place(&mut list, Arc::clone(row));
    }
    for gone in removed {
        list.retain(|r| r.ix != Some(*gone));
        if inherited.contains(gone) {
            place(&mut list, Arc::new(Row { ix: Some(*gone), del: true, ..Row::default() }));
        }
    }
    // The section's unknown nodes stay after the row they followed (the rows are made again from the shape's own).
    section.replace_rows(Rows::from(list));
    match position {
        Some(p) => {
            if let Some(slot) = Arc::make_mut(&mut shape.sheet).sections.get_mut(p) {
                *slot = Arc::new(section);
            }
        }
        None => {
            shape.counted_sheet().push_section(Arc::new(section));
        }
    }
}

/// Whether a row of the new rows is not as the model had it.
fn differs(old: &[Vr], new: &Vr) -> bool {
    old.iter().find(|o| o.ix == new.ix).is_none_or(|o| o.row != new.row || o.rel != new.rel)
}

/// Refuses a written row that would overwrite a `GUARD` or a bound cell, naming it.
fn require_free(model: &Model, section: usize, vr: &Vr) -> Result<(), Problem> {
    model.require_free(section, vr, &WRITTEN)
}

/// What `rows_to_write` gives: the section's place in the model, its `IX` and its rows.
type Puts = Vec<(usize, u32, Vec<Arc<Row>>)>;

/// The rows each section is written with: the changed rows of the section edited, or every row of every section when the frame is refitted. Each is (section, its `IX`, rows).
fn rows_to_write(model: &Model, change: &Change, refit: bool, frame: &Frame) -> Result<Puts, Problem> {
    let mut out = Vec::new();
    for (si, sec) in model.sections.iter().enumerate() {
        let edited = si == change.section;
        if refit && sec.unkept.is_some() {
            return Err(Problem::failed(format!(
                "section {} of shape {} holds a row an edit of its points cannot keep, so the frame cannot be refitted: lock its size (`LockCalcWH`) or edit it in the ShapeSheet",
                sec.ix, model.id
            )));
        }
        let rows: &[Vr] = if edited { &change.rows } else { &sec.rows };
        let mut put = Vec::new();
        for vr in rows {
            if refit || (edited && differs(&sec.rows, vr)) {
                require_free(model, si, vr)?;
                put.push(written(vr, frame));
            }
        }
        if !put.is_empty() || (edited && !change.removed.is_empty()) {
            out.push((si, sec.ix, put));
        }
    }
    Ok(out)
}

/// Commits an edit that leaves a drawn line one segment: its begin and end take the first and the last vertex on the page, `Height` and `LocPinY` the segment's extent
/// across the chord, and the rows are written again in the 1-D frame; `Width`, `Angle` and the pin follow the ends by their formulas.
fn commit_line(doc: &mut Document, model: &Model, change: &Change, section: u32) -> Result<Done, Problem> {
    let rows: Vec<CRow> = change.rows.iter().map(|v| v.row.clone()).collect();
    let line = OneD::of(&rows, &model.pose)
        .ok_or_else(|| Problem::failed(format!("the two ends of shape {} would be one place, and a line has a length", model.id)))?;
    let mut put = Vec::with_capacity(change.rows.len());
    for (n, vr) in change.rows.iter().enumerate() {
        require_free(model, change.section, vr)?;
        put.push(line.row(n, vr.ix, vr.rel).ok_or_else(|| Problem::failed("the path could not be drawn"))?);
    }
    let before = doc.clone();
    {
        let shape = shape_mut(doc, model.page, &model.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        put_rows(shape, section, &put, &change.removed, &BTreeSet::new());
    }
    oned::write_frame(doc, model.page, &model.at, &line)?;
    settle(doc, &before, model.page, &[model.id], &[])?;
    Ok(Done { section, rows: change.rows.len(), width: line.length, height: line.height, changed: *doc != before })
}

/// Writes the pin so that nothing already drawn moves on the page: it moves by what the box's corner and the local pin moved.
fn move_pin(doc: &mut Document, model: &Model, frame: &Frame) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(model.at.clone());
    let loc_after = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"))
    };
    let pose = model.pose;
    let by = pose.up_vector((frame.min.x + loc_after.0 - pose.loc.0, frame.min.y + loc_after.1 - pose.loc.1));
    let before = doc.clone();
    write_length(doc, &sheet, "PinX", checked("x", pose.pin.0 + by.0)?)?;
    write_length(doc, &sheet, "PinY", checked("y", pose.pin.1 + by.1)?)?;
    settle(doc, &before, model.page, &[model.id], &[])
}

/// Commits an edit of one section to the document: the box is refitted to the path when it changed and the shape's size is not locked (`LockCalcWH`), and every row of every
/// section is then written again as the shares of the new box (as `continue` writes them); otherwise only the rows that changed are written, as the shares of the kept box.
pub(super) fn commit(doc: &mut Document, model: &Model, change: Change) -> Result<Done, Problem> {
    let Some(old) = model.sections.get(change.section) else { return Err(Problem::failed("the section went away")) };
    let section = old.ix;
    let unchanged = change.removed.is_empty() && change.rows.len() == old.rows.len() && change.rows.iter().all(|vr| !differs(&old.rows, vr));
    if unchanged {
        return Ok(Done { section, rows: change.rows.len(), width: model.size.0, height: model.size.1, changed: false });
    }
    // A drawn line of one section: it stays 1-D while it has one segment, and is made 2-D by a second one. With its size held (`LockCalcWH`) an edit of one segment keeps it as it is.
    let drawn_line = model.sections.len() == 1 && oned::is_drawn_line_at(&Reader::new(doc), &model.at);
    let one_segment = is_one_segment(&change.rows.iter().map(|v| v.row.clone()).collect::<Vec<_>>());
    if drawn_line && one_segment && !model.keep_frame {
        return commit_line(doc, model, &change, section);
    }
    let converting = drawn_line && change.rows.len() > 2;
    let rows_of = |si: usize, sec: &super::read::Sec| -> Vec<CRow> {
        if si == change.section { change.rows.iter().map(|v| v.row.clone()).collect() } else { sec.rows.iter().map(|v| v.row.clone()).collect() }
    };
    let new_box = box_of(&model.sections.iter().enumerate().map(|(si, sec)| rows_of(si, sec)).collect::<Vec<_>>());
    let old_box = box_of(&model.sections.iter().map(|sec| sec.rows.iter().map(|v| v.row.clone()).collect::<Vec<CRow>>()).collect::<Vec<_>>());
    let Some(new_box) = new_box else { return Err(Problem::failed("the path could not be drawn")) };
    for value in [new_box.x0, new_box.y0, new_box.x1, new_box.y1] {
        checked("coordinate", value)?;
    }
    // A drawn line made 2-D takes the box of its path in its own axes: its local pin changes with the cells, so its frame is written whatever the box.
    let refit = !model.keep_frame && (converting || old_box.is_none_or(|old| !same_box(old, new_box)));
    let frame = if refit { Frame::of(new_box) } else { Frame { min: Point::ORIGIN, width: model.size.0, height: model.size.1 } };
    if !refit {
        let flat = |size: f64, lo: f64, hi: f64| size <= 0.0 && (lo.abs() > 1.0e-9 || hi.abs() > 1.0e-9);
        if flat(frame.width, new_box.x0, new_box.x1) || flat(frame.height, new_box.y0, new_box.y1) {
            return Err(Problem::failed(format!(
                "shape {} has a box with no width or no height and its size is held (`LockCalcWH`), so a point cannot be put off it",
                model.id
            )));
        }
    }
    let puts = rows_to_write(model, &change, refit, &frame)?;
    // The rows that go are not overwritten either: a `GUARD` in one of them keeps it.
    for gone in &change.removed {
        if let Some(vr) = old.rows.iter().find(|v| v.ix == *gone) {
            require_free(model, change.section, vr)?;
        }
    }
    let before = doc.clone();
    if converting {
        oned::make_two_d(doc, model.page, &model.at)?;
    }
    let inherited_of: Vec<(u32, BTreeSet<u32>)> = puts.iter().map(|(_, ix, _)| (*ix, inherited(doc, &model.at, *ix))).collect();
    {
        let shape = shape_mut(doc, model.page, &model.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        for ((si, ix, rows), (_, inherits)) in puts.iter().zip(&inherited_of) {
            let removed: &[u32] = if *si == change.section { &change.removed } else { &[] };
            put_rows(shape, *ix, rows, removed, inherits);
        }
    }
    let sheet = SheetRef::Shape(model.at.clone());
    if refit {
        write_length(doc, &sheet, "Width", frame.width)?;
        write_length(doc, &sheet, "Height", frame.height)?;
    }
    settle(doc, &before, model.page, &[model.id], &[])?;
    if refit || converting {
        move_pin(doc, model, &frame)?;
    }
    // A row that differs only by the noise of the shares is written as it was: the document is then as it was and the answer says so.
    Ok(Done { section, rows: change.rows.len(), width: frame.width, height: frame.height, changed: *doc != before })
}
