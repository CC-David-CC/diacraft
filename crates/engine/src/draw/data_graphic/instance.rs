//! A member of a data graphic on a page: DiaCraft's drawing of an item made an instance of its style's master, with the rows of
//! its own over the master's.
//!
//! * A member holds its drawing in cells of its own and is an instance of its style's master: `Master` is the master's `ID`, and each shape inside it stands by
//!   `MasterShape` for the one of the master that draws the same part. A part the master draws and the item does not (a label that is not shown) is left out by a deleted-member marker, so
//!   that the master's drawing of it does not show. An icon set draws a copy of what its master holds.
//! * A member's own rows over its master's: `User.visDGCalloutItem` 0; where its item uses the default position, `User.visDGDefaultPos`, the default's two values
//!   each less one (the reference's point, which it works out from a handle DiaCraft does not write); each Detail that differs from the master's; and `Prop.msvCalloutField`, the value it
//!   shows, with the field's label as its `SortKey`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, MAX_SHAPE_DEPTH, Row, RowKey, SectionKey, Shape, ShapeList, Value};

use super::build::{Stand, group};
use super::definition::{Item, Position};
use super::saved::{self, constant, string};
use super::{PART_ROW, page, settings, style_master, user_value};
use crate::draw::Problem;
use crate::draw::remap::remap_sheet;
use crate::stencil::number_text;

/// The `ID` of a deleted-member marker.
const MARKER_ID: u32 = u32::MAX;

/// What a member says it shows.
pub(super) struct Shows<'a> {
    /// The formula that reads it from the shape.
    pub source: &'a str,
    /// What it is now, where it is known.
    pub value: Option<&'a str>,
    /// The field's label.
    pub label: &'a str,
}

/// The shape of the master `master`, if the drawing has it.
fn master_shape(doc: &Document, master: u32) -> Option<&Shape> {
    doc.master(master).and_then(|m| page::top_of(m))
}

fn live(shape: &Shape) -> impl Iterator<Item = &Arc<Shape>> {
    shape.children.iter().filter(|c| !c.del)
}

/// Makes `drawing`, whose members draw parts by name, an instance of the master `master`.
pub(super) fn link(doc: &Document, drawing: &mut Shape, master: u32) {
    drawing.master = Some(master);
    let Some(top) = master_shape(doc, master) else { return };
    hold_own_text(drawing, top);
    // The parts of the master that nothing of the drawing stands for yet.
    let mut open: Vec<&Arc<Shape>> = live(top).collect();
    let mut members: Vec<Arc<Shape>> = drawing.children.iter().cloned().collect();
    for member in &mut members {
        let Some(part) = user_value(member, PART_ROW) else { continue };
        if let Some(at) = open.iter().position(|c| user_value(c, PART_ROW).as_deref() == Some(part.as_str())) {
            let original = open.remove(at);
            let member = Arc::make_mut(member);
            member.master_shape = Some(original.id);
            hold_own_text(member, original);
        }
    }
    members.extend(open.into_iter().map(|c| Arc::new(Shape { del: true, master_shape: Some(c.id), ..Shape::new(MARKER_ID) })));
    drawing.edit_members(|list| *list = ShapeList::from_vec(members));
}

/// Gives `shape` an empty text of its own where the shape of the master it stands for has a text: a master draws its style with a sample text, which a member does not show.
fn hold_own_text(shape: &mut Shape, original: &Shape) {
    if original.text.is_some() {
        shape.text.get_or_insert_with(Arc::default);
    }
}

/// How many shapes `shape` and what is inside it are.
fn count(shape: &Shape, depth: usize) -> usize {
    if depth >= MAX_SHAPE_DEPTH {
        return 1;
    }
    live(shape).map(|c| count(c, depth + 1)).fold(1, usize::saturating_add)
}

/// How many ids the drawing [`icons`] makes of the master `master` takes: the member's and one for each shape inside it.
pub(super) fn icon_ids(doc: &Document, master: u32) -> usize {
    master_shape(doc, master).map_or(1, |top| count(top, 0))
}

/// Says of the copy of a master's shape, and of each shape inside it, which shape of the master it stands for.
fn stand_for(copy: &mut Shape, original: &Shape, depth: usize) {
    copy.master = None;
    copy.master_shape = Some(original.id);
    if depth >= MAX_SHAPE_DEPTH || copy.children.is_empty() {
        return;
    }
    let mut members: Vec<Arc<Shape>> = copy.children.iter().cloned().collect();
    for (member, of) in members.iter_mut().zip(live(original)) {
        stand_for(Arc::make_mut(member), of, depth + 1);
    }
    copy.edit_members(|list| *list = ShapeList::from_vec(members));
}

/// The drawing of an icon set of `size` in drawing units, numbered from `id`: the shapes of the style master's drawing, each standing for the one it copies, and following the member's size.
pub(super) fn icons(doc: &Document, id: u32, master: u32, (width, height): (f64, f64)) -> Result<Shape, Problem> {
    let top = master_shape(doc, master).ok_or_else(|| Problem::failed("the master of the icons is not there"))?;
    let mut next = id.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let mut members = Vec::new();
    for original in live(top) {
        let mut copy = style_master::copy_of(original, &mut next)?;
        stand_for(&mut copy, original, 0);
        // What the master's drawing reads of its top group, the copy reads of the member.
        retarget(&mut copy, top.id, id, 0);
        for (cell, formula, value) in [
            ("PinX", format!("Sheet.{id}!Width*0.5"), width * 0.5),
            ("PinY", format!("Sheet.{id}!Height*0.5"), height * 0.5),
            ("Width", format!("Sheet.{id}!Width"), width),
            ("Height", format!("Sheet.{id}!Height"), height),
            ("LocPinX", "Width*0.5".to_owned(), width * 0.5),
            ("LocPinY", "Height*0.5".to_owned(), height * 0.5),
        ] {
            let held = Cell::with_formula(&formula, Some(Value::from_text(&number_text(value)))).with_unit("IN");
            saved::set_cell(&mut copy, cell, held)?;
        }
        members.push(copy);
    }
    let mut drawing = group(id, members, (width, height), &Stand::At(0.0, 0.0), Vec::new());
    drawing.master = Some(master);
    Ok(drawing)
}

/// Makes the formulas of `shape`, and of what is inside it, that name the shape `from` name `to`.
fn retarget(shape: &mut Shape, from: u32, to: u32, depth: usize) {
    shape.sheet = remap_sheet(&shape.sheet, &HashMap::from([(from, to)]), false);
    if depth >= MAX_SHAPE_DEPTH || shape.children.is_empty() {
        return;
    }
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    for member in members.iter_mut().filter(|m| !m.del) {
        retarget(Arc::make_mut(member), from, to, depth + 1);
    }
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
}

/// Gives `shape` the `ID` `to` in place of `from`, in the formulas of the shape and of what is inside it too.
pub(super) fn renumber(shape: &mut Shape, from: u32, to: u32) {
    if from == to {
        return;
    }
    shape.id = to;
    retarget(shape, from, to, 0);
}

/// The rows every member has: `default` is the default position of the definition where the member stands at it.
pub(super) fn write_member_rows(member: &mut Shape, default: Option<Position>) -> Result<(), Problem> {
    saved::set_user(member, saved::CALLOUT_ITEM_ROW, constant("0"))?;
    if let Some(position) = default {
        let less_one = |value: u8| number_text(f64::from(value) - 1.0);
        let point = format!("PNT({},{})", less_one(position.horizontal.value()), less_one(position.vertical.value()));
        saved::set_user(member, saved::DEFAULT_POS_ROW, constant(&point).with_unit("PNT"))?;
    }
    Ok(())
}

/// The Shape Data row `row` of the shape of a master.
fn master_row<'d>(top: Option<&'d Shape>, row: &str) -> Option<&'d Arc<Row>> {
    top?.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name(row))
}

fn value_text(cell: Option<&Cell>) -> Option<&str> {
    cell?.value.as_ref().map(|v| v.text())
}

/// Writes the rows of the member that draws `item` as an instance of the master `master`.
pub(super) fn write_item_rows(
    doc: &Document,
    member: &mut Shape,
    master: u32,
    item: &Item,
    default: Option<Position>,
    shows: &Shows<'_>,
) -> Result<(), Problem> {
    write_member_rows(member, default)?;
    let top = master_shape(doc, master);
    let mut taken: HashSet<&str> = HashSet::new();
    for ((caption, value), n) in item.details.iter().zip(1_usize..) {
        let known = settings::of_caption(item.kind, caption).filter(|d| taken.insert(d.row));
        // As the definition master names the row of a detail it does not know.
        let row = known.map_or_else(|| format!("msvCalloutPropDiaCraft{n}"), |d| d.row.to_owned());
        let cells = saved::detail_cells(known, caption, value, None);
        let own = cells.iter().find(|(name, _)| *name == "Value").map(|(_, cell)| cell.clone());
        match master_row(top, &row) {
            Some(held) if value_text(held.cells.get("Value")) == value_text(own.as_ref()) => {}
            Some(_) => saved::add_property(member, &row, own.into_iter().map(|cell| ("Value", cell)).collect())?,
            None => saved::add_property(member, &row, cells)?,
        }
    }
    let shown = Cell::with_formula(shows.source, shows.value.map(Value::from_text));
    saved::add_property(member, saved::SAMPLE_ROW, vec![("Value", shown), ("SortKey", string(shows.label))])
}
