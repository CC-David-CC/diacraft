//! The topic commands of the brainstorming topics: what Add Subtopic, Add Peer Topic and Change Topic Shape... do when a person
//! chooses them on a main topic or a topic. Each runs in one undo step on a copy of the drawing, and an error leaves the drawing as it was.
//!
//! * Add Subtopic drops a Topic under the topic, one topic's height and a gap below it and as far right as the subtopics it already has reach, and joins them with
//!   a connector whose begin is glued to the parent and whose end to the new topic.
//! * Add Peer Topic drops a Topic beside the topic, to its right, and joins it to the topic's parent: the shape the begin of the connector that ends on the topic is
//!   glued to. A topic with no parent is refused in words and the drawing does not change.
//! * Change Topic Shape... gives the topic the next outline of its list, after the last the first, and writes its number in `User.shapelook` and as the
//!   text of the hidden row `Prop.shapelook`.
//!
//! Add Multiple Subtopics... asks for a list of names, and Move Topic to New Page... moves a subtree to a new page and leaves a link: neither is built yet, and both rows stay greyed (`docs/gaps.md`).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::draw::{End, Problem, add_connector, drop_shape, shape_corners};
use crate::sheetview::Target;
use crate::stencil::{builtin_of_shape, find_master};

pub(in crate::stencil) const ADD_SUBTOPIC: Handler = Handler { key: "add_subtopic", word: "add_subtopic", run: add_subtopic };
pub(in crate::stencil) const ADD_PEER: Handler = Handler { key: "add_peer_topic", word: "add_peer_topic", run: add_peer };
pub(in crate::stencil) const NEXT_OUTLINE: Handler = Handler { key: "change_topic_shape", word: "change_topic_shape", run: next_outline };

/// The outlines of a main topic, by their number in its list.
pub(in crate::stencil) const MAIN_LOOKS: [u8; 4] = [1, 2, 3, 4];
/// The outlines of a topic, by their number in its list.
pub(in crate::stencil) const TOPIC_LOOKS: [u8; 6] = [1, 2, 3, 5, 6, 7];

/// The bytes the topics' looks take in the program.
#[cfg(test)]
pub(super) const TABLE_BYTES: usize = size_of_val(&MAIN_LOOKS) + size_of_val(&TOPIC_LOOKS);

/// The master a subtopic and a peer topic are drops of.
const TOPIC: &str = "brainstorming.topic";
/// The room between a topic and the next one, in inches.
const GAP: f64 = 0.25;
/// The most subtopics a topic is given room for in one row: past it the next one stands on the last place.
const MAX_ROW: usize = 64;

/// The box of a shape on the page: left, bottom, right and top.
fn bounds(doc: &Document, page: u32, id: u32) -> Result<(f64, f64, f64, f64), Problem> {
    let corners = shape_corners(doc, page, id).ok_or_else(|| Problem::bad(format!("shape {id} is not on page {page}")))?;
    let mut out = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &corners {
        out = (out.0.min(p.0), out.1.min(p.1), out.2.max(p.0), out.3.max(p.1));
    }
    Ok(out)
}

/// The shapes the connectors that begin on `id` end on: its subtopics.
fn children(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(sheet) = doc.page(page) else { return Vec::new() };
    let ends = |cell: &str, to: u32| -> Vec<u32> {
        sheet.connects.iter().filter(|c| c.to_sheet == to && c.from_cell.as_deref() == Some(cell)).map(|c| c.from_sheet).collect()
    };
    let lines = ends("BeginX", id);
    sheet
        .connects
        .iter()
        .filter(|c| lines.contains(&c.from_sheet) && c.from_cell.as_deref() == Some("EndX") && c.to_sheet != id)
        .map(|c| c.to_sheet)
        .collect()
}

/// The parent of `id`: the shape the begin of a connector that ends on it is glued to.
fn parent(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let sheet = doc.page(page)?;
    let line = sheet.connects.iter().find(|c| c.to_sheet == id && c.from_cell.as_deref() == Some("EndX"))?.from_sheet;
    sheet.connects.iter().find(|c| c.from_sheet == line && c.from_cell.as_deref() == Some("BeginX")).map(|c| c.to_sheet)
}

/// Drops a Topic centred at `(x, y)` and joins it to `parent`: → the new topic's `ID`.
fn topic_under(doc: &mut Document, page: u32, parent: u32, (x, y): (f64, f64)) -> Result<u32, Problem> {
    let spec = find_master(TOPIC).ok_or_else(|| Problem::failed("the Topic master is not built in"))?;
    let made = drop_shape(doc, page, spec, x, y)?;
    add_connector(doc, page, &End::Shape { id: parent, point: None }, &End::Shape { id: made.id, point: None })?;
    Ok(made.id)
}

/// The size of a Topic on this drawing.
fn topic_size(doc: &Document) -> (f64, f64) {
    let units = crate::stencil::Units::of_drawing(Some(doc));
    find_master(TOPIC).map_or((1.25, 0.5), |spec| spec.size_in(units))
}

fn add_subtopic(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (left, bottom, right, _) = bounds(doc, page, id)?;
    let (wide, high) = topic_size(doc);
    let below = bottom - GAP * 2.0 - high / 2.0;
    // As far right as the subtopics already there reach.
    let mut x = (left + right) / 2.0;
    for child in children(doc, page, id).into_iter().take(MAX_ROW) {
        if let Ok((_, _, child_right, _)) = bounds(doc, page, child) {
            x = x.max(child_right + GAP + wide / 2.0);
        }
    }
    topic_under(doc, page, id, (x, below)).map(|_| ())
}

fn add_peer(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let up = parent(doc, page, id)
        .ok_or_else(|| Problem::bad(format!("topic {id} has no parent topic to add a peer under: add a subtopic to its parent instead")))?;
    let (_, bottom, right, top) = bounds(doc, page, id)?;
    let (wide, _) = topic_size(doc);
    topic_under(doc, page, up, (right + GAP + wide / 2.0, (bottom + top) / 2.0)).map(|_| ())
}

/// A number the shape holds or inherits.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

fn next_outline(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let looks: &[u8] = match builtin_of_shape(doc, page, id).map(|spec| spec.id) {
        Some("brainstorming.main-topic") => &MAIN_LOOKS,
        Some("brainstorming.topic") => &TOPIC_LOOKS,
        _ => return Err(Problem::bad(format!("shape {id} is not a brainstorming topic"))),
    };
    let now = number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("shapelook"), "Value")).unwrap_or(0.0);
    let at = looks.iter().position(|look| f64::from(*look) == now);
    let next = at.map_or(looks.first(), |at| looks.get(at + 1).or(looks.first())).copied().unwrap_or(1);
    let write = |section: &str, text: String| Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row(section, None, RowKey::name("shapelook"), "Value"),
        text,
        force: false,
    };
    apply(doc, &[write("User", next.to_string()), write("Property", format!("\"{next}\""))], true).map(|_| ())
}
