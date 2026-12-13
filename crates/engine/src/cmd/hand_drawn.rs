//! The hand-drawn look of a whole drawing: `document.sketch`.
//!
//! The switch writes **styles**: `SketchEnabled` on the root style and on every style that holds one, and on the root the four values a sketch reads. Every shape that holds no setting
//! of its own follows, one added later too, so there is no mark and nothing to do when a shape is added. Only two kinds of cell of a shape are written: a background design's shape
//! that holds no `SketchEnabled` gets the 0 that keeps it plain, and what a shape caches of a style's value (`F="Inh"`) follows the style, since a drawing reads the cache
//! first. A shape that holds a setting of its own keeps it and is counted ((d), until it is known what the reference application does).

use diacraft_calc::Since;
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Member, Owner, Resolver, Shape, ShapeRef, SheetRef, Source,
    Value as CellValue, WriteOrigin, WriteOutcome,
};
use serde_json::{Value, json};

use super::params::{optional_bool, optional_number};
use super::{CommandSpec, has_document};
use crate::Session;
use crate::draw::decor::{is_background_design, sketch_off_cell};
use crate::error::{Result, bad, failed};
use crate::formatting::{LookReader, look_eval_ctx};

const ID: &str = "document.sketch";
/// The root style, which every chain of styles ends on.
const ROOT_STYLE: u32 = 0;
const ENABLED: &str = "SketchEnabled";
/// The four values the switch writes on the root beside `SketchEnabled`: the cell, DiaCraft's default, what the root of every reference file holds, both as the cell
/// holds them, and the unit a new cell shows.
const VALUES: [(&str, f64, f64, Option<&str>); 4] = [
    ("SketchAmount", 5.0, 5.0, None),
    ("SketchLineChange", 0.2, 0.14, None),
    ("SketchFillChange", 0.2, 0.1, None),
    ("SketchLineWeight", 0.0, 3.0 / 72.0, Some("PT")),
];
/// How close a root's number is to a reference file's to be that number: files hold six digits and more.
const SAME: f64 = 1.0e-6;

/// What a call asks for: the switch, and the values it gives for [`VALUES`], each as its cell holds it.
struct Asked {
    on: bool,
    values: [Option<f64>; 4],
}

/// One write of a cell.
type Write = (SheetRef, CellWrite);

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "document.sketch",
        "Hand-Drawn",
        ["Design", "Hand-Drawn"],
        None,
        "on: boolean, true draws the whole drawing as if by hand and false draws it plain again. Writes SketchEnabled on the root style and on every style that holds one, in one undo step (none when nothing changes). \
         No shape's own SketchEnabled is written, deleted or overridden, a shape added later follows the styles, and the shapes of a background design stay plain. \
         Answers {on, styles_changed, kept_own} and, when kept_own is above 0, says, the words of the status bar: styles_changed counts the styles written and kept_own the shapes, members of groups included and design shapes not, whose own SketchEnabled (theirs or their master shape's) says other than on; \
         amount: whole number, optional, from 0 to 25 (a number outside is held to the range), the curve of the sketch, written on the root style when on is true (5 where the root holds no value of its own but a file's); \
         line: number, optional, from 0 to 100, the percent the sketched line changes, written when on is true (20); \
         fill: number, optional, from 0 to 100, the percent the sketched fill changes, written when on is true (20); \
         weight: number, optional, from 0 to 50, points added to the weight of a sketched line, written when on is true (0)",
        has_document,
        document_sketch
    )]
}

fn rounded(n: f64, places: i32) -> f64 {
    let k = 10_f64.powi(places);
    (n * k).round() / k
}

fn asked(p: &Value) -> Result<Asked> {
    let on = optional_bool(p, "on", ID)?.ok_or_else(|| bad(ID, "`on` is required: true or false"))?;
    let amount = optional_number(p, "amount", ID)?;
    if amount.is_some_and(|n| n.fract() != 0.0) {
        return Err(bad(ID, "`amount` must be a whole number"));
    }
    let share = |n: f64| rounded(n.clamp(0.0, 100.0) / 100.0, 6);
    let values = [
        amount.map(|n| n.clamp(0.0, 25.0)),
        optional_number(p, "line", ID)?.map(share),
        optional_number(p, "fill", ID)?.map(share),
        optional_number(p, "weight", ID)?.map(|n| rounded(n.clamp(0.0, 50.0) / 72.0, 9)),
    ];
    Ok(Asked { on, values })
}

/// The cell the switch leaves a style with: `text` as a value of its own, or, in a cell that inherits (`F="Inh"`), as what it holds of it. A cell that is new shows `unit`.
fn style_cell(old: Option<&Cell>, text: &str, unit: Option<&str>) -> Cell {
    let mut cell = match old {
        Some(old) => old.clone(),
        None => unit.map_or_else(Cell::default, |unit| Cell::default().with_unit(unit)),
    };
    if !matches!(cell.formula, FormulaSlot::Inherit) {
        cell.formula = FormulaSlot::Absent;
    }
    cell.value = Some(CellValue::from_text(text));
    cell
}

fn number_text(n: f64) -> String {
    CellValue::from_number(n).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// The write that leaves the style `id` with `text` in `name`, when that is not what it holds.
fn style_write(id: u32, old: Option<&Cell>, name: &str, text: &str, unit: Option<&str>) -> Option<Write> {
    let cell = style_cell(old, text, unit);
    (old != Some(&cell))
        .then(|| (SheetRef::Style(id), CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }))
}

/// What the switch writes on the styles. On the root, with the switch on, each of the four values is the call's, else the root's own where that is not what a reference file's root
/// holds, else DiaCraft's default; the root's `SketchSeed` stays. Every other style that holds `SketchEnabled` gets the same one.
fn style_writes(doc: &Document, asked: &Asked) -> Result<Vec<Write>> {
    let Some(root) = doc.style(ROOT_STYLE) else {
        return Err(failed(ID, "the drawing has no root style to write the sketch on: nothing was changed"));
    };
    let enabled = if asked.on { "1" } else { "0" };
    let mut writes: Vec<Write> = Vec::new();
    writes.extend(style_write(ROOT_STYLE, root.sheet.cell(ENABLED), ENABLED, enabled, Some("BOOL")));
    if asked.on {
        for ((name, default, files, unit), given) in VALUES.into_iter().zip(asked.values) {
            let old = root.sheet.cell(name);
            let set_before = old
                .and_then(|cell| cell.value.as_ref())
                .and_then(|value| value.text().parse::<f64>().ok())
                .is_some_and(|n| n.is_finite() && (n - files).abs() > SAME);
            // A value that was set stays as the root holds it, formula and all.
            if given.is_none() && set_before {
                continue;
            }
            writes.extend(style_write(ROOT_STYLE, old, name, &number_text(given.unwrap_or(default)), unit));
        }
    }
    for style in doc.styles.iter().filter(|style| style.id != ROOT_STYLE) {
        if let Some(old) = style.sheet.cell(ENABLED) {
            writes.extend(style_write(style.id, Some(old), ENABLED, enabled, None));
        }
    }
    Ok(writes)
}

/// Every shape of the pages and of the masters, members of groups too.
fn every_shape(doc: &Document) -> Vec<(ShapeRef, &Shape)> {
    let pages = doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes));
    let masters = doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes));
    let mut open: Vec<(ShapeRef, &Shape)> = Vec::new();
    for (owner, list) in pages.chain(masters) {
        open.extend(list.iter().zip(0_u32..).map(|(shape, at)| (ShapeRef::top(owner, at), &**shape)));
    }
    let mut all = Vec::new();
    while let Some((at, shape)) = open.pop() {
        if at.path.len() < MAX_SHAPE_DEPTH {
            open.extend(shape.children.iter().zip(0_u32..).map(|(member, i)| (at.child(i), &**member)));
        }
        all.push((at, shape));
    }
    all
}

/// Whether the sheet holds `SketchEnabled` itself or through its master's shape, not by a style.
fn holds_its_own(res: &Resolver<'_>, sheet: &SheetRef) -> bool {
    res.resolve(sheet, &CellAddr::direct(ENABLED)).is_some_and(|found| matches!(found.formula.source, Source::Local | Source::Master(_)))
}

/// What a shape caches of a style's value of `name`, brought to what the style holds now: nothing where the shape holds no cache, or the cache says so already.
fn cache_write(res: &Resolver<'_>, sheet: &SheetRef, shape: &Shape, name: &str) -> Option<Write> {
    let held = shape.sheet.cell(name).filter(|cell| matches!(cell.formula, FormulaSlot::Inherit))?;
    let addr = CellAddr::direct(name);
    let found = res.resolve(sheet, &addr)?;
    let source =
        found.formula.cell.filter(|cell| matches!(found.formula.source, Source::Style { .. }) && matches!(cell.formula, FormulaSlot::Absent))?;
    let value = source.value.clone()?;
    if held.value.as_ref() == Some(&value) {
        return None;
    }
    let edit = CellEdit::Cached { value, error: None, unit: held.unit.clone() };
    Some((sheet.clone(), CellWrite { addr, edit, origin: WriteOrigin::Evaluation }))
}

/// What the switch writes on shapes, read from the drawing with its styles written: the 0 of a background design's shape that holds none, and the caches of the styles' values.
fn shape_writes(doc: &Document) -> Vec<Write> {
    let res = Resolver::new(doc);
    let mut writes: Vec<Write> = Vec::new();
    for (at, shape) in every_shape(doc) {
        let on_a_page = matches!(at.owner, Owner::Page(_));
        let sheet = SheetRef::Shape(at);
        if on_a_page && is_background_design(shape) && !holds_its_own(&res, &sheet) {
            let edit = CellEdit::Cell(sketch_off_cell());
            writes.push((sheet.clone(), CellWrite { addr: CellAddr::direct(ENABLED), edit, origin: WriteOrigin::Drawing }));
            continue;
        }
        writes.extend(std::iter::once(ENABLED).chain(VALUES.iter().map(|v| v.0)).filter_map(|name| cache_write(&res, &sheet, shape, name)));
    }
    writes
}

/// The shapes of the pages, members of groups too, whose own `SketchEnabled` says other than the switch `on` ((d)). A background design's shapes are not counted.
fn kept_own(doc: &Document, on: bool) -> usize {
    let mut ctx = look_eval_ctx();
    let reader = LookReader::new(doc, &mut ctx);
    let enabled = CellAddr::direct(ENABLED);
    let mut open: Vec<ShapeRef> = Vec::new();
    for page in doc.pages.iter() {
        open.extend(page.shapes.iter().zip(0_u32..).map(|(_, at)| ShapeRef::top(Owner::Page(page.id), at)));
    }
    let mut count = 0_usize;
    while let Some(at) = open.pop() {
        let Some(shape) = reader.res.shape(&at).filter(|shape| !shape.del) else { continue };
        if at.path.len() < MAX_SHAPE_DEPTH {
            // A member the instance leaves out is drawn as the master's shape is, and counted as it.
            let members = reader.res.effective_members(&at).unwrap_or_default();
            open.extend(members.into_iter().map(|member| match member {
                Member::Local(at) | Member::Omitted(at) => at,
            }));
        }
        let sheet = SheetRef::Shape(at);
        if !is_background_design(shape) && holds_its_own(&reader.res, &sheet) && (reader.num(&sheet, &enabled, 0.0) != 0.0) != on {
            count = count.saturating_add(1);
        }
    }
    count
}

/// The words of the status bar for `kept` shapes that keep their own setting.
fn says(kept: usize) -> String {
    if kept == 1 { "1 shape keeps its own sketch setting".to_owned() } else { format!("{kept} shapes keep their own sketch setting") }
}

fn document_sketch(s: &mut Session, p: &Value) -> Result<Value> {
    let asked = asked(p)?;
    let label = if asked.on { "Hand-drawn" } else { "No sketch" };
    s.edit_if(label, |doc| {
        let before = Since::of(doc);
        let on_styles = style_writes(doc, &asked)?;
        let mut styles: Vec<SheetRef> = on_styles.iter().map(|(sheet, _)| sheet.clone()).collect();
        let outcomes = write(doc, on_styles)?;
        // A style whose cell a GUARD holds is not written, and not counted.
        let mut written = outcomes.iter().map(|outcome| *outcome == WriteOutcome::Written);
        styles.retain(|_| written.next() == Some(true));
        styles.dedup();
        let on_shapes = shape_writes(doc);
        let changed = !styles.is_empty() || !on_shapes.is_empty();
        write(doc, on_shapes)?;
        if changed {
            crate::theme::recalculate_after_styles(doc, &before).map_err(|problem| problem.into_engine(ID))?;
        }
        let kept = kept_own(doc, asked.on);
        let mut answer = json!({"on": asked.on, "styles_changed": styles.len(), "kept_own": kept});
        if kept > 0 {
            answer["says"] = Value::String(says(kept));
        }
        Ok((answer, changed))
    })
}

fn write(doc: &mut Document, writes: Vec<Write>) -> Result<Vec<WriteOutcome>> {
    if writes.is_empty() {
        return Ok(Vec::new());
    }
    doc.write_batch(writes).map_err(|e| failed(ID, format!("the write was refused: {e}")))
}
