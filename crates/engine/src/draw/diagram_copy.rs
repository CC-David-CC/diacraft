//! Copy as a diagram (the separate command) and Save As draw.io: shapes mapped to the cells of
//! another editor's model (`diacraft_mxfile`), the inverse of the reader's mapping (M-OUT), so that the reader reads them back as the same shapes. The
//! drawing is not changed.
//!
//! Our rule. *The mapping.* **Copy and Save share one mapping of a shape** (`shape.rs`, `edge.rs`, `outline.rs`, `picture.rs`). One px is 0.01 inch, y down from
//! the page's top edge, so the cells keep the page's places.
//! * **A shape** is a vertex: its unturned box (`Width` by `Height` about the middle of its frame on the page), `rotation` the negative of its turn on the page in degrees, `flipH` and `flipV`
//!   its flips on the page. Its outline by its shown `Geometry` sections: one `Ellipse` row filling the box is `ellipse`; the box's four corners a rectangle (`rounded=1` with
//!   `absoluteArcSize` for a `Rounding`); the middles of its sides `rhombus`; (0, 0), (1, ½), (0, 1) from the top left `triangle`; no section, or none shown, `text` (a text box).
//!   **Any other outline is an inline stencil** of the path DiaCraft draws (S-W3), and a rectangle only where a stencil cannot hold it, counted in a note. A shape DiaCraft read from a
//!   draw.io library goes back to its name while its outline is still the stand-in's. Its connection points are `points`, its protection, fill (colour, opacity, a gradient in four
//!   directions), line (width, dashes), shadow and effects as and M-OUT-FILL give them; shares of a box have four decimals (S-W2).
//! * **A picture** (PNG, JPEG, GIF, BMP, WebP or SVG) is `shape=image` with its bytes in the style as a data address (S-W5, SVG percent-encoded), stretched to the box; a picture of another
//!   kind, or too large, is a rectangle, counted in a note.
//! * **A group** is a vertex of style `group` (or its own outline, when it has one) whose members are its children, their boxes measured from its box's top left.
//! * **A one-dimensional group** (a block arrow) glued at neither end is a group, as above; one glued at an end is an edge without its members, counted (`drawio_write_group_as_line`).
//! * **A connector** (a one-dimensional shape) is an edge when it is glued, or draws straight lines only and does not close on itself, with its path's points on the page, the first and last its ends (`sourcePoint`,
//!   `targetPoint`) and the others its waypoints; its ends' glue to shapes of the copy as `source` and `target`, glue to a connection point as `exitX`/`exitY` (`entryX`/`entryY`) of that
//!   point in the box with no perimeter; `orthogonalEdgeStyle` for a route DiaCraft keeps at right angles, `curved=1` for a curved one; its arrows by the table read backwards, with
//!   their sizes. Any other one-dimensional shape is a vertex of its path's box with its path as a stencil (a polygon filled as a two-dimensional shape is).
//! * **A label tied to a connector's route** (a shape whose pin is `POINTALONGPATH` on that route, as a `.drawio` open makes of a connector's other label cells) is that connector's label cell,
//!   at its share of the route, its distance to the side and its offset, when the connector is copied too (`tied.rs`).
//! * **Text** is the label (`text.rs`). **A wrapper** (`data.rs`) holds what the cell says beside it: each `Prop` row as a property, the `Comment` as the tooltip, and one link, that of the
//!   first `Hyperlink` row that leads anywhere: an `http`, `https` or `mailto` address as it is, or, for a row with no address, a page that the file writes (`data:page/id,p<ID>`). Save As
//!   also puts the page's own `Prop` rows on the root cell and the drawing's custom properties in the file's `vars`; a copy writes no page, so it leaves a page link out.
//!
//! **Budgets.** At most [`MAX_COPY_SHAPES`](super::MAX_COPY_SHAPES) shapes, members counted; the XML and its encoding each at most
//! [`MAX_DRAWIO_BYTES`](crate::external::MAX_DRAWIO_BYTES): past either, the copy is refused in words, and nothing past the cap is held.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Connect, Document, Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_mxfile::write::{Shape as Kind, encode_component};
use diacraft_mxfile::write_file::write_cells_model;

use self::shape::{Mapper, Node, parts_are_the_library_shapes};
use super::read::Reader;
use super::route::P;
use super::{MAX_COPY_SHAPES, Problem};
use crate::drawiofile::Written;
use crate::external::MAX_DRAWIO_BYTES;

mod data;
mod edge;
mod layers;
mod outline;
mod pages;
mod picture;
mod save;
mod shape;
mod text;
mod tied;

pub(crate) use outline::line_thickness;

pub use save::{
    DrawingBudgets, DrawioOptions, DrawioSave, save_drawio, save_drawio_in_picture, save_drawio_within, save_drawio_within_budgets,
    save_drawio_within_rows,
};

/// px to the inch.
const PX: f64 = 100.0;

/// The most rows of a section that are looked through.
const MAX_ROWS: usize = 4_096;

/// What a copy as a diagram gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagramCopy {
    /// The model's XML.
    pub xml: String,
    /// The XML percent-encoded as a URI component: the text for the clipboard.
    pub text: String,
    /// How many cells it holds, members counted, the root and the layer not.
    pub cells: usize,
    /// What was written only in part, in words.
    pub notes: Vec<String>,
}

/// Where each shape of page `page` is, by its `ID`, members too: one walk, at most [`diacraft_doc::MAX_SHAPES_PER_PAGE`] shapes (a page holds no more).
fn shape_refs(page: &diacraft_doc::Page) -> HashMap<u32, ShapeRef> {
    let owner = Owner::Page(page.id);
    let mut out = HashMap::new();
    let mut stack: Vec<(Vec<u32>, &diacraft_doc::Shape)> =
        page.shapes.iter().enumerate().filter_map(|(k, shape)| Some((vec![u32::try_from(k).ok()?], shape.as_ref()))).collect();
    while let Some((path, shape)) = stack.pop() {
        if out.len() >= diacraft_doc::MAX_SHAPES_PER_PAGE {
            break;
        }
        for (k, child) in shape.children.iter().enumerate() {
            let Ok(k) = u32::try_from(k) else { continue };
            let mut inner = path.clone();
            inner.push(k);
            stack.push((inner, child.as_ref()));
        }
        // The first shape with an `ID` keeps it, as a search from the top finds it.
        out.entry(shape.id).or_insert(ShapeRef { owner, path });
    }
    out
}

/// The cells of the shapes `ids` of page `page` (each with all inside it) as a diagram's model, and its text for the clipboard. The drawing is not changed.
pub fn copy_diagram(doc: &Document, page: u32, ids: &[u32]) -> Result<DiagramCopy, Problem> {
    let held = doc.page(page).ok_or_else(|| Problem::failed("the page is not in the drawing"))?;
    let reader = Reader::new(doc);
    let height = reader.number(&SheetRef::Page(page), "PageHeight");
    let refs = shape_refs(held);
    let mut tops: Vec<ShapeRef> = Vec::new();
    let mut named: HashSet<u32> = HashSet::new();
    for id in ids {
        let at = refs.get(id).cloned().ok_or_else(|| Problem::failed(format!("no shape {id} on the page")))?;
        if named.insert(*id) {
            tops.push(at);
        }
    }
    // A shape inside another that is copied goes with it, and not twice: a look at each of its groups (at most the model's depth).
    let paths: HashSet<Vec<u32>> = tops.iter().map(|at| at.path.clone()).collect();
    tops.retain(|at| !(1..at.path.len()).any(|k| at.path.get(..k).is_some_and(|outer| paths.contains(outer))));
    if tops.is_empty() {
        return Err(Problem::failed("there are no shapes to copy"));
    }
    let rows = outline::RowBudget::new(outline::DRAWING_ROWS);
    let point_rows = outline::RowBudget::new(outline::DRAWING_POINT_ROWS);
    let data_rows = outline::RowBudget::new(outline::DRAWING_DATA_ROWS);
    let mut mapper = Mapper {
        reader: &reader,
        height,
        ids: HashMap::new(),
        refs,
        glue: HashMap::new(),
        glued_to: held.connects.iter().map(|connect| connect.to_sheet).collect(),
        boxes: HashMap::new(),
        page_ids: data::PageIds::new(),
        pictures: picture::Pictures::new(MAX_DRAWIO_BYTES),
        written: Written::default(),
        rows: &rows,
        point_rows: &point_rows,
        data_rows: &data_rows,
    };
    // The `Connect` rows first: a one-dimensional group that is glued is an edge, whose members are not written.
    for connect in held.connects.iter() {
        mapper.glue.entry(connect.from_sheet).or_default().push(Connect::clone(connect));
    }
    // Ids first, so that a connector names a shape written after it.
    let mut order: Vec<(Node, String, Option<String>)> = Vec::new();
    let mut stack: Vec<(Node, Option<String>)> = tops.into_iter().rev().map(|at| (Node::of(at), None)).collect();
    while let Some((node, parent)) = stack.pop() {
        let Some(shape) = reader.resolver().shape(node.at()) else { continue };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        if order.len() >= MAX_COPY_SHAPES {
            return Err(Problem::failed(format!("a copy holds at most {MAX_COPY_SHAPES} shapes")));
        }
        let id = (order.len() + 2).to_string();
        if node.left_out.is_empty() {
            mapper.ids.insert(shape.id, id.clone());
        }
        if edge::group_way(&mapper, &node, shape) != Some(edge::GroupWay::Line)
            && !parts_are_the_library_shapes(&reader, &node.sheet(), shape)
            && let Some(members) = reader.resolver().effective_members(node.at())
        {
            for member in members.into_iter().rev() {
                stack.push((node.child(member), Some(id.clone())));
            }
        }
        order.push((node, id, parent));
    }
    // Only the rows of connectors that are written are kept.
    mapper.glue.retain(|from, _| mapper.ids.contains_key(from));
    let mut origins: HashMap<String, P> = HashMap::new();
    let mut cells = tied::Cells::default();
    for (node, id, parent) in order {
        let origin = parent.as_ref().and_then(|p| origins.get(p)).copied().unwrap_or((0.0, 0.0));
        let (cell, text_cell) = mapper.cell(&node, id, parent.unwrap_or_else(|| "1".to_owned()), origin)?;
        if let Kind::Vertex { x, y, .. } = &cell.cell.shape {
            origins.insert(cell.cell.id.clone(), (origin.0 + x, origin.1 + y));
        }
        cells.push(cell, text_cell);
    }
    let cells = cells.finish();
    let xml = write_cells_model(&cells, MAX_DRAWIO_BYTES).map_err(|e| Problem::failed(e.to_string()))?;
    let text = encode_component(&xml, MAX_DRAWIO_BYTES).map_err(|e| Problem::failed(e.to_string()))?;
    let notes = copy_notes(&mapper.written);
    Ok(DiagramCopy { xml, text, cells: cells.len(), notes })
}

/// What a copy says it wrote only in part.
fn copy_notes(written: &Written) -> Vec<String> {
    let count = |class: &str| written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count);
    let mut notes = Vec::new();
    let outlines = count("drawio_write_outline_as_box");
    if outlines > 0 {
        notes.push(say(
            outlines,
            "shape whose outline could not be written was",
            "shapes whose outlines could not be written were",
            "written as a rectangle",
        ));
    }
    let routes = count("drawio_write_route_cut");
    if routes > 0 {
        notes.push(if routes == 1 {
            "1 connector was written with a straight or shortened route, because its route could not be written whole".to_owned()
        } else {
            format!("{routes} connectors were written with a straight or shortened route, because their routes could not be written whole")
        });
    }
    let points = count("drawio_write_points_dropped");
    if points > 0 {
        notes.push(if points == 1 {
            "1 shape was written without its connection points, because it had more than could be written".to_owned()
        } else {
            format!("{points} shapes were written without their connection points, because they had more than could be written")
        });
    }
    let pictures = count("drawio_write_picture_dropped");
    if pictures > 0 {
        notes.push(say(
            pictures,
            "picture of a kind the diagram does not hold was",
            "pictures of a kind the diagram does not hold were",
            "written as a rectangle",
        ));
    }
    let links = count("drawio_write_link_dropped");
    if links > 0 {
        let kept = "a copy keeps only a shape's first link, when it is a web or email address";
        notes.push(if links == 1 { format!("1 link was not written: {kept}") } else { format!("{links} links were not written: {kept}") });
    }
    notes
}

fn say(n: u64, one: &str, more: &str, what: &str) -> String {
    if n == 1 { format!("1 {one} {what}") } else { format!("{n} {more} {what}s") }
}

/// The colour a cell holds, as `#RRGGBB`: `#RRGGBB` text, an index of the drawing's colour table, or what a formula with no saved value works out to.
fn colour(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = reader.resolver().resolve(sheet, addr)?;
    if reader.worked().needs_working_out(sheet, addr, &found)
        && let Some(super::worked::Answer::Colour(r, g, b)) = reader.worked().answer(sheet, addr)
    {
        return Some(format!("#{r:02X}{g:02X}{b:02X}"));
    }
    let value = found.value.cell.and_then(|c| c.value.as_ref())?;
    let text = value.text();
    if text.starts_with('#') {
        return diacraft_color::Rgba::from_hex(text).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b));
    }
    let n = value.number().filter(|n| n.is_finite() && (0.0..1.0e9).contains(n))?;
    let c = reader.doc().color(n.round() as i64)?;
    Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}

/// The mark of a line end by the table read backwards, and whether it is filled: the mark the reader reads as that end, or `classic` for one it has none for.
fn arrow(end: f64) -> (&'static str, bool) {
    let end = if end.is_finite() && (0.0..=255.0).contains(&end) { end.round() as u32 } else { 0 };
    match end {
        0 => ("none", true),
        1 => ("open", true),
        4 => ("block", true),
        5 => ("classic", true),
        10 => ("oval", true),
        11 => ("box", true),
        16 => ("block", false),
        17 => ("classic", false),
        20 => ("oval", false),
        21 => ("box", false),
        22 => ("diamond", false),
        24 => ("ERone", true),
        25 => ("ERmandOne", true),
        27 => ("ERmany", true),
        28 => ("ERoneToMany", true),
        29 => ("ERzeroToMany", true),
        30 => ("ERzeroToOne", true),
        39 => ("doubleBlock", true),
        40 => ("doubleBlock", false),
        _ => ("classic", true),
    }
}

/// Whether the table has a mark for the line end `end` (0, no end at all, has one).
fn has_mark(end: f64) -> bool {
    let end = if end.is_finite() { end.round() } else { 0.0 };
    [0.0, 1.0, 4.0, 5.0, 10.0, 11.0, 16.0, 17.0, 20.0, 21.0, 22.0, 24.0, 25.0, 27.0, 28.0, 29.0, 30.0, 39.0, 40.0].contains(&end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mark_of_the_table_reads_back_as_its_end() {
        for (end, name, filled) in [
            (0.0, "none", true),
            (5.0, "classic", true),
            (17.0, "classic", false),
            (22.0, "diamond", false),
            (f64::NAN, "none", true),
            (999.0, "none", true),
        ] {
            assert_eq!(arrow(end), (name, filled), "{end}");
        }
        assert_eq!(arrow(13.0), ("classic", true), "a mark the reader has no name for is the default one");
        for end in [0.0, 1.0, 5.0, 17.0, 22.0, 40.0] {
            assert!(has_mark(end), "{end}");
        }
        for end in [2.0, 13.0, 41.0] {
            assert!(!has_mark(end), "{end}");
        }
    }
}
