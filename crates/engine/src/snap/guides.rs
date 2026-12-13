//! Guides: the shapes a person drags out of a ruler to lay a drawing out along, and the guide points dragged out of the corner where the rulers meet.
//!
//! **What the specifications give.** A guide is a page shape with `Type="Guide"` (102 files hold one on a page). Its geometry is one
//! `InfiniteLine` row, `IX` 1 of its section, from (`X`, `Y`) to (`A`, `B`) in the shape's own frame, always horizontal there with `X`, `Y` and `B` 0 and
//! `A` above 0, so a vertical guide is a turned shape. It reads 1 for `NonPrinting` and the
//! three `ShapePermeable` cells through the guide style, and so is not printed and does not stop a connector, and a
//! page's extents leave it out (`Shape.BoundingBox`). Learn names the cells a shape's edge is held to a guide by (`Alignment`:
//! `AlignLeft`, `AlignCenter`, `AlignRight`, `AlignBottom`, `AlignMiddle`, `AlignTop`) and the part numbers of the `Connect` rows that join them.
//!
//! **Glue to a guide** is [`super::hold`]: a shape pulled to a guide is held by its `Alignment` cells, which call `INTERSECTX` and
//! `INTERSECTY` of the guide's `PinX`, `PinY` and `Angle` (and `_MARKER(1)` in the cells that hold no guide), its pins' formulas and a `Connect` row
//! And follows the guide by recalculation when [`move_guide`] writes its pin. The shapes
//! held to a guide that is deleted stay where they are, released, so that no formula is left naming it.
//!
//! **Our rule: no specification gives the cells of a guide a person makes.** The cells a guide made here holds: `PinX`, `PinY`, `Width` and `Height` (the
//! last two 0: it covers no area), `LocPinX` and `LocPinY` 0 (the pin is the geometry's origin), `Angle` (0, or a quarter turn for a vertical guide), the flips
//! 0, one `Geometry` section with `NoFill` 1, `NoSnap` 1 (nothing snaps to the guide's own path: it is a guide, snapped to as one) and the `InfiniteLine` row, and
//! `NonPrinting`, `ShapePermeableX`, `ShapePermeableY` and `ShapePermeablePlace` of 1, written on the shape itself because a new drawing has no guide style
//! to give them. Its style links are the root style's. A horizontal guide's pin is at the page's left edge, and a vertical guide's at its bottom edge.
//!
//! **A guide point** is a guide with its pin at the point, `Width`, `Height`, `Angle`, `LocPinX` and `LocPinY` 0, and
//! **no `Geometry` section** (as the reference application's sheet of one shows); the flips and the four flags above are written as a line guide's are (ours).
//! A shape snaps to it on both axes at once and is held to it on both (`super::hold`), so it follows the point when [`move_guide_point`] writes its pin.
//! A `Guide` shape read from a file is a point when it has no `Geometry` section and no width, and a line along its angle otherwise (`super::page`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Owner, Row, Section, Shape, ShapeType, Sheet, SheetRef, Value};

use super::grid::Axis;
use super::page::{GuideLine, GuidePoint, MAX_GUIDES, SnapPage};
use crate::draw::{Problem, Reader, angle_text, checked, page_mut, require_page, settle, units_per_inch, write_length};
use crate::stencil::number_text;

/// A guide, for the commands: its `ID`, its axis and its place in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideInfo {
    pub id: u32,
    pub axis: Axis,
    pub at: f64,
}

impl From<GuideLine> for GuideInfo {
    fn from(g: GuideLine) -> GuideInfo {
        GuideInfo { id: g.id, axis: g.axis, at: g.at }
    }
}

/// A guide point, for the commands: its `ID` and its place in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidePointInfo {
    pub id: u32,
    pub x: f64,
    pub y: f64,
}

impl From<GuidePoint> for GuidePointInfo {
    fn from(p: GuidePoint) -> GuidePointInfo {
        GuidePointInfo { id: p.id, x: p.at.0, y: p.at.1 }
    }
}

/// The guides of a page: the lines that lie along an axis, the points, and how many guides were left out (not along an axis, or past the cap).
#[derive(Clone, Debug, PartialEq)]
pub struct PageGuides {
    pub lines: Vec<GuideInfo>,
    pub points: Vec<GuidePointInfo>,
    pub left_out: usize,
}

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// The cells every guide holds, with its pin at `pin` (drawing units) and turned by `angle` radians: what a line and a point share.
fn guide_sheet(pin: (f64, f64), angle: f64) -> Sheet {
    let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(pin.0));
    put(cells, "PinY", length(pin.1));
    put(cells, "Width", length(0.0));
    put(cells, "Height", length(0.0));
    put(cells, "LocPinX", length(0.0));
    put(cells, "LocPinY", length(0.0));
    // Thirteen places, as a file holds an angle: at nine, a quarter turn tilts the line by 3E-10, which a shape held to it far up the page follows
    // (`INTERSECTX` works with the angle as written: 1E-7 inch at 500 inches).
    put(cells, "Angle", Cell::constant(Value::from_text(&angle_text(angle))).with_unit("RAD"));
    for flat in ["FlipX", "FlipY"] {
        put(cells, flat, plain(0.0));
    }
    for flag in ["NonPrinting", "ShapePermeableX", "ShapePermeableY", "ShapePermeablePlace"] {
        put(cells, flag, plain(1.0));
    }
    sheet
}

/// The guide shape `id` along `axis` at `at` drawing units (a vertical guide is at x = `at`, a level one at y = `at`).
pub(crate) fn guide_shape(id: u32, axis: Axis, at: f64) -> Shape {
    let (pin, angle) = match axis {
        Axis::X => ((at, 0.0), std::f64::consts::FRAC_PI_2),
        Axis::Y => ((0.0, at), 0.0),
    };
    let mut sheet = guide_sheet(pin, angle);
    let mut section = Section::new("Geometry", Some(0));
    for (flag, value) in [("NoFill", 1.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 1.0), ("NoQuickDrag", 0.0)] {
        put(&mut section.cells, flag, plain(value));
    }
    let mut row = Row { ix: Some(1), row_type: Some(Arc::from("InfiniteLine")), ..Row::default() };
    for (name, n) in [("X", 0.0), ("Y", 0.0), ("A", 1.0), ("B", 0.0)] {
        put(&mut row.cells, name, length(n));
    }
    section.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(section));
    Shape { kind: ShapeType::Guide, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The guide point shape `id` at `at` drawing units: its pin there, no size, no turn and no `Geometry` section.
pub(crate) fn guide_point_shape(id: u32, at: (f64, f64)) -> Shape {
    Shape { kind: ShapeType::Guide, sheet: Arc::new(guide_sheet(at, 0.0)), ..Shape::new(id) }
}

/// The `ID` of a new guide on `page`, above every `ID` on it and above `above`; refused where the page holds as many guides, or shapes, as it may.
fn new_guide_id(doc: &Document, page: u32, above: u32) -> Result<u32, Problem> {
    let existing = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if existing.guides.len() + existing.points.len() + existing.guides_left_out >= MAX_GUIDES {
        return Err(Problem::failed(format!("a page holds at most {MAX_GUIDES} guides")));
    }
    let (highest, count) = crate::draw::page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= diacraft_doc::MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {} shapes", diacraft_doc::MAX_SHAPES_PER_PAGE)));
    }
    highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

/// Adds a guide along `axis` at `at` paper inches to a page; its `ID` is above every `ID` on the page and above `above`. → the guide.
pub fn add_guide(doc: &mut Document, page: u32, axis: Axis, at: f64, above: u32) -> Result<GuideInfo, Problem> {
    require_page(doc, page)?;
    let k = units_per_inch(doc, page);
    let at = checked("at", at)?;
    let drawing = checked("at", at * k)?;
    let id = new_guide_id(doc, page, above)?;
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(guide_shape(id, axis, drawing)));
    Ok(GuideInfo { id, axis, at })
}

/// Adds a guide point at (`x`, `y`) paper inches to a page; its `ID` is above every `ID` on the page and above `above`. → the point.
pub fn add_guide_point(doc: &mut Document, page: u32, x: f64, y: f64, above: u32) -> Result<GuidePointInfo, Problem> {
    require_page(doc, page)?;
    let k = units_per_inch(doc, page);
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    let drawing = (checked("x", x * k)?, checked("y", y * k)?);
    let id = new_guide_id(doc, page, above)?;
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(guide_point_shape(id, drawing)));
    Ok(GuidePointInfo { id, x, y })
}

/// A guide of a page: a line or a point.
enum Found {
    Line(GuideLine),
    Point(GuidePoint),
}

/// The top-level guide `id` of a page: its path, and what it is.
fn find_guide(doc: &Document, page: u32, id: u32) -> Result<(diacraft_doc::ShapeRef, Found), Problem> {
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let found = snap
        .guides
        .iter()
        .find(|g| g.id == id)
        .map(|g| Found::Line(*g))
        .or_else(|| snap.points.iter().find(|p| p.id == id).map(|p| Found::Point(*p)))
        .ok_or_else(|| Problem::bad(format!("page {page} has no guide {id}")))?;
    let at = doc
        .find_shape(Owner::Page(page), id)
        .filter(|at| {
            doc.page(page)
                .and_then(|p| at.path.first().and_then(|i| p.shapes.get(usize::try_from(*i).ok()?)).map(|s| s.kind == ShapeType::Guide))
                .unwrap_or(false)
        })
        .ok_or_else(|| Problem::bad(format!("page {page} has no guide {id}")))?;
    Ok((at, found))
}

/// Moves a line guide to `at` paper inches along its axis: its pin moves by the difference, so that a guide that came from a file moves as it is. → whether
/// it moved (a guide already there is not touched).
pub fn move_guide(doc: &mut Document, page: u32, id: u32, at: f64) -> Result<bool, Problem> {
    let at = checked("at", at)?;
    let (path, found) = find_guide(doc, page, id)?;
    let Found::Line(line) = found else { return Err(Problem::bad(format!("guide {id} is a guide point: move it with `x` and `y`"))) };
    let k = units_per_inch(doc, page);
    let delta = checked("at", (at - line.at) * k)?;
    if delta == 0.0 {
        return Ok(false);
    }
    let before = doc.clone();
    let sheet = SheetRef::Shape(path);
    let cell = if line.axis == Axis::X { "PinX" } else { "PinY" };
    let now = Reader::new(doc).number(&sheet, cell);
    write_length(doc, &sheet, cell, checked(cell, now + delta)?)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// Moves a guide point to (`x`, `y`) paper inches: its pin moves by the difference, and the shapes held to it follow. → whether it moved.
pub fn move_guide_point(doc: &mut Document, page: u32, id: u32, x: f64, y: f64) -> Result<bool, Problem> {
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    let (path, found) = find_guide(doc, page, id)?;
    let Found::Point(point) = found else { return Err(Problem::bad(format!("guide {id} is a line: move it with `at`"))) };
    let k = units_per_inch(doc, page);
    let by = [("PinX", checked("x", (x - point.at.0) * k)?), ("PinY", checked("y", (y - point.at.1) * k)?)];
    if by.iter().all(|(_, delta)| *delta == 0.0) {
        return Ok(false);
    }
    let before = doc.clone();
    let sheet = SheetRef::Shape(path);
    for (cell, delta) in by.into_iter().filter(|(_, delta)| *delta != 0.0) {
        let now = Reader::new(doc).number(&sheet, cell);
        write_length(doc, &sheet, cell, checked(cell, now + delta)?)?;
    }
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// Moves the guides `ids` of a page by one offset (`dx`, `dy`, paper inches): a guide point by both, a line guide across its own direction only (a vertical one by `dx`, a level one
/// by `dy`; what lies along it moves nothing). The page is read once for where each guide is now. A shape held to a guide follows it, as a move of that guide alone has it. One that is not
/// a guide of the page refuses the whole. → whether any guide moved.
pub fn move_guides(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<bool, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let lines: HashMap<u32, GuideLine> = snap.guides.iter().map(|g| (g.id, *g)).collect();
    let points: HashMap<u32, GuidePoint> = snap.points.iter().map(|p| (p.id, *p)).collect();
    if let Some(missing) = ids.iter().find(|id| !lines.contains_key(id) && !points.contains_key(id)) {
        return Err(Problem::bad(format!("page {page} has no guide {missing}")));
    }
    let mut moved = false;
    for id in ids {
        if let Some(point) = points.get(id) {
            moved |= move_guide_point(doc, page, *id, point.at.0 + dx, point.at.1 + dy)?;
        } else if let Some(line) = lines.get(id) {
            let by = if line.axis == Axis::X { dx } else { dy };
            moved |= move_guide(doc, page, *id, line.at + by)?;
        }
    }
    Ok(moved)
}

/// Deletes a guide, a line or a point. **The shapes held to it stay where they are**, no longer held: `hold::release_holders` writes the values their alignment cells hold in place of the
/// formulas that name the guide and takes out their rows, as `shape.delete` of the guide does (the census reading: the square stayed where it was, and one Undo brought
/// the hold back, which the undo step does by restoring the drawing). Nothing is refused for the shapes.
pub fn delete_guide(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    delete_guides(doc, page, &[id])
}

/// Deletes the guides `ids` of a page together, all or none: a guide point or a line along an axis, each named once however often `ids` names it. The page is read once and
/// walked once for the glue, whatever the number of guides. One that is not a guide of the page refuses the whole. The shapes held to any of them stay where they are, released,
/// as [`delete_guide`] says.
pub fn delete_guides(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let known: HashSet<u32> = snap.guides.iter().map(|g| g.id).chain(snap.points.iter().map(|p| p.id)).collect();
    if let Some(missing) = ids.iter().find(|id| !known.contains(id)) {
        return Err(Problem::bad(format!("page {page} has no guide {missing}")));
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let before = doc.clone();
    // The shapes held to a guide stay where they are, released, so that no formula names a shape that is gone; a row that names a guide and no cell does goes too.
    let mut released = super::hold::release_holders(doc, page, &wanted, &wanted)?;
    if let Some(part) = doc.page(page)
        && part.connects.iter().any(|c| wanted.contains(&c.to_sheet))
    {
        let kept = part.connects.iter().filter(|c| !wanted.contains(&c.to_sheet)).cloned().collect();
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.connects = diacraft_doc::Connects::from_vec(kept);
        released = true;
    }
    let part = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?;
    let mut at: Vec<usize> = part
        .shapes
        .iter()
        .enumerate()
        .filter(|(_, shape)| shape.kind == ShapeType::Guide && !shape.del && wanted.contains(&shape.id))
        .map(|(i, _)| i)
        .collect();
    // From the last: a shape taken out moves the ones after it up.
    at.reverse();
    let part = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    for index in at {
        part.remove_shape(index).ok_or_else(|| Problem::failed("a guide went away"))?;
    }
    // What the release wrote is worked out with the rest of the edit, as a deletion of a shape does it.
    if released {
        settle(doc, &before, page, &[], &[])?;
    }
    Ok(())
}

/// The guides of a page, in paper inches.
pub fn read_guides(doc: &Document, page: u32) -> Option<PageGuides> {
    let snap = SnapPage::read(doc, page)?;
    Some(PageGuides {
        lines: snap.guides.iter().copied().map(GuideInfo::from).collect(),
        points: snap.points.iter().copied().map(GuidePointInfo::from).collect(),
        left_out: snap.guides_left_out,
    })
}

/// The line guides of a page, in paper inches, with how many guides were left out (not along an axis).
pub fn list_guides(doc: &Document, page: u32) -> Option<(Vec<GuideInfo>, usize)> {
    read_guides(doc, page).map(|g| (g.lines, g.left_out))
}
