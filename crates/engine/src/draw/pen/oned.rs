//! The one-dimensional frame of a drawn line, arc, curve or one-segment stroke.
//!
//! A path of one open segment that the Line, Arc, Pencil or Freeform tool draws is a **1-D shape**: it holds the begin and end cells, and its frame follows them by formula (`PinX`
//! `(BeginX+EndX)/2`, `PinY` `(BeginY+EndY)/2`, `Width` the length of the chord, `Angle` its direction, `LocPinX` `Width*0.5`). Its x axis runs along the chord from the first vertex to the
//! last, so the first vertex is at `Width*0` and the last at `Width*1`. `Height` is a value, the extent of the path across the chord (0 for a straight line), and `LocPinY` is the share of it
//! at which the chord lies. A line's rows hold the value 0 for `Y`; an arc's hold `Height` times that share.
//!
//! [`OneD::of`] works the frame out for a path of a move and one segment, [`OneD::cells`] and [`OneD::row`] write it as cells, [`write_frame`] writes it into a shape whose path
//! has changed, and [`make_two_d`] makes such a shape two-dimensional again where a second segment is added to it (drawing on from its end, closing it, Add Vertex).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Row, ShapeRef, ShapeType, Sheet, SheetRef, Value};
use kurbo::Point;

use super::bounds::bounds;
use super::edit::end_of;
use crate::draw::connector_split::is_connector;
use crate::draw::connectors::{Which, frame_cells, set_glue};
use crate::draw::drop_scale::exact_length;
use crate::draw::shapeops::{CRow, Frame, rel_row_of, row_of, share_of, share_text};
use crate::draw::{Pose, Problem, Reader, checked, shape_mut};

/// The four cells that make a shape one-dimensional.
const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The cells that go with them when a shape stops being one-dimensional: the triggers of an end glued to the whole of a shape.
const END_TRIGGERS: [&str; 2] = ["BegTrigger", "EndTrigger"];

/// Under this chord, in drawing units, a path has no direction, and no 1-D frame.
const NO_CHORD: f64 = 1.0e-9;

/// Under this share of the chord a path's extent across it is none: the noise of the arithmetic of a straight line is no height.
const FLAT: f64 = 1.0e-9;

/// The frame of one open segment as a 1-D shape holds it, and the segment's two rows in that frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OneD {
    /// The first vertex, on the page.
    pub begin: (f64, f64),
    /// The last vertex, on the page.
    pub end: (f64, f64),
    /// The distance between them: the shape's `Width`.
    pub length: f64,
    /// The extent of the path across the chord: the shape's `Height`, 0 for a straight line.
    pub height: f64,
    /// The share of `Height` at which the chord lies (`LocPinY`): 0.5 for a straight line.
    pub share: f64,
    /// The move and the segment, in the shape's own frame.
    pub rows: [CRow; 2],
}

/// The row with every point carried by `point` and every direction by `turn`. A bow is a distance beside the way of travel: it holds while the flips of the two frames are the same.
fn recast(row: &CRow, point: &dyn Fn(Point) -> Point, turn: &dyn Fn(f64) -> f64) -> Option<CRow> {
    Some(match row {
        CRow::Move(p) => CRow::Move(point(*p)),
        CRow::Line(p) => CRow::Line(point(*p)),
        CRow::Arc { to, bow } => CRow::Arc { to: point(*to), bow: *bow },
        CRow::EllipticalArc { to, mid, angle, ratio } => CRow::EllipticalArc { to: point(*to), mid: point(*mid), angle: turn(*angle), ratio: *ratio },
        CRow::Nurbs { to, knots, last_knot, degree, points } => CRow::Nurbs {
            to: point(*to),
            knots: *knots,
            last_knot: *last_knot,
            degree: *degree,
            points: points.iter().map(|(p, knot, weight)| (point(*p), *knot, *weight)).collect(),
        },
        _ => return None,
    })
}

/// Whether the path is a move and one segment that a 1-D frame can hold: a line, an arc, an elliptical arc or a spline row.
pub(crate) fn is_one_segment(rows: &[CRow]) -> bool {
    matches!(rows, [CRow::Move(_), CRow::Line(_) | CRow::Arc { .. } | CRow::EllipticalArc { .. } | CRow::Nurbs { .. }])
}

impl OneD {
    /// The 1-D frame of a move and one segment held in the frame `from` (the page's own for a new shape), whose flips the frame keeps. `None` for any other path, and for one whose two ends
    /// are one place or no number.
    pub(crate) fn of(rows: &[CRow], from: &Pose) -> Option<OneD> {
        if !is_one_segment(rows) {
            return None;
        }
        let [first, second] = rows else { return None };
        let (a, b) = (end_of(first)?, end_of(second)?);
        let (begin, end) = (from.up((a.x, a.y)), from.up((b.x, b.y)));
        let length = (end.0 - begin.0).hypot(end.1 - begin.1);
        if !(length.is_finite() && length > NO_CHORD) {
            return None;
        }
        // The chord along x, the middle of it the origin of x and the chord at y 0.
        let own = Pose {
            pin: ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0),
            loc: (length / 2.0, 0.0),
            angle: (end.1 - begin.1).atan2(end.0 - begin.0),
            flip_x: from.flip_x,
            flip_y: from.flip_y,
        };
        let turn = |angle: f64| {
            let v = own.down_vector(from.up_vector((angle.cos(), angle.sin())));
            v.1.atan2(v.0)
        };
        let carry = |p: Point| {
            let q = own.down(from.up((p.x, p.y)));
            Point::new(q.0, q.1)
        };
        let on_chord = [recast(first, &carry, &turn)?, recast(second, &carry, &turn)?];
        let rect = bounds(&on_chord)?;
        let (low, high) = (rect.y0.min(0.0), rect.y1.max(0.0));
        let extent = high - low;
        let (height, share, shift) =
            if extent.is_finite() && extent > FLAT * (1.0 + length) { (extent, share_of(-low, extent), -low) } else { (0.0, 0.5, 0.0) };
        let lift = |p: Point| Point::new(p.x, p.y + shift);
        let still = |angle: f64| angle;
        let rows = [recast(&on_chord[0], &lift, &still)?, recast(&on_chord[1], &lift, &still)?];
        Some(OneD { begin, end, length, height, share, rows })
    }

    /// `LocPinY`: the share of `Height` at which the chord lies, as a formula of it.
    fn loc_pin_y(&self) -> Cell {
        formula(&format!("Height*{}", share_text(self.share)), self.height * self.share)
    }

    /// The cells of the frame: the ends as values, the pin, size and angle by the formulas of a 1-D shape, `Height` a value, and the shape neither flipped nor resized by a rule.
    pub(crate) fn cells(&self) -> Vec<(&'static str, Cell)> {
        let mut cells = vec![
            ("BeginX", exact_length(self.begin.0)),
            ("BeginY", exact_length(self.begin.1)),
            ("EndX", exact_length(self.end.0)),
            ("EndY", exact_length(self.end.1)),
        ];
        for (name, cell) in frame_cells(self.begin, self.end) {
            let cell = match name {
                "Height" => exact_length(self.height),
                "LocPinY" => self.loc_pin_y(),
                _ => cell,
            };
            cells.push((name, cell));
        }
        let zero = Cell::constant(Value::from_text("0"));
        for flat in ["FlipX", "FlipY", "ResizeMode"] {
            cells.push((flat, zero.clone()));
        }
        cells
    }

    /// The row `ix` of the path, the move for `n` 0 and the segment for 1, in this frame: each coordinate `Width` or `Height` times its share, a straight line's `Y` the
    /// value 0. A relative row (`rel`) stays a relative one.
    pub(crate) fn row(&self, n: usize, ix: u32, rel: bool) -> Option<Arc<Row>> {
        let carried = self.rows.get(n)?;
        let frame = Frame { min: Point::ORIGIN, width: self.length, height: self.height };
        if rel && let Some(row) = rel_row_of(carried, ix, &frame) {
            return Some(row);
        }
        let x = |v: f64| {
            let k = share_of(v, self.length);
            formula(&format!("Width*{}", share_text(k)), self.length * k)
        };
        let y = |v: f64| {
            if self.height > 0.0 {
                let k = share_of(v, self.height);
                formula(&format!("Height*{}", share_text(k)), self.height * k)
            } else {
                exact_length(0.0)
            }
        };
        let mut row = (*row_of(carried, ix, &frame)).clone();
        let to = end_of(carried)?;
        let mut own = vec![("X", x(to.x)), ("Y", y(to.y))];
        if let CRow::EllipticalArc { mid, .. } = carried {
            own.extend([("A", x(mid.x)), ("B", y(mid.y))]);
        }
        for (name, cell) in own {
            row.put_cell(&CellName::new(name), cell).ok()?;
        }
        Some(Arc::new(row))
    }
}

/// A length formula with the value it gives, every digit kept.
fn formula(text: &str, value: f64) -> Cell {
    let value = if value == 0.0 { 0.0 } else { value };
    Cell::with_formula(text, Some(Value::from_number(value).unwrap_or_else(|| Value::from_text("0")))).with_unit("IN")
}

/// Whether the shape at `at` is a **drawn line** (**FLIP-1D-1**'s plain line): a one-dimensional shape of its own (no master and no member of one, not a group or a guide) that is no
/// connector (no routable `ObjType`, no route of DiaCraft's). The Line, Arc, Pencil and Freeform tools draw these, and a file's own lines are these too.
pub(crate) fn is_drawn_line_at(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    reader.doc().shape(at).is_some_and(|shape| {
        matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified) && shape.master.is_none() && shape.master_shape.is_none()
    }) && reader.is_one_d(&sheet)
        && !is_connector(reader, &sheet)
}

/// The cells that say how a shape is routed.
const ROUTE_CELLS: [&str; 3] = ["ShapeRouteStyle", "ConLineRouteExt", "ConFixedCode"];

/// Whether the router leaves the shape at `at` alone, however its ends are glued: a drawn line ([`is_drawn_line_at`]) that holds no
/// route cell of its own and whose path is one segment that ends at `Width*1`, as the tools write it. Its rows follow its two ends by their formulas, so it stays straight, bowed or curved
/// between them. A shape whose rows are numbers, as a connector of a file without a master may be, is routed as before.
pub(crate) fn keeps_its_path(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    is_drawn_line_at(reader, at)
        && reader
            .doc()
            .shape(at)
            .is_some_and(|shape| ROUTE_CELLS.iter().all(|name| shape.sheet.cell(name).is_none()) && one_segment_to_the_end(&shape.sheet))
}

/// Whether the sheet's one `Geometry` section is a move and one segment whose `X` is the formula `Width*1`.
fn one_segment_to_the_end(sheet: &Sheet) -> bool {
    let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let (Some(section), None) = (sections.next(), sections.next()) else { return false };
    let [first, last] = section.rows.as_slice() else { return false };
    first.row_type.as_deref() == Some("MoveTo") && last.cells.get("X").and_then(|c| c.formula.text()) == Some("Width*1")
}

/// [`is_drawn_line_at`] for the shape `id` of page `page`: the window asks it before it offers a drawn line what it offered a shape with a box (a connector's start on it, an AutoConnect
/// arrow let go on it, the marks of Edit Points).
pub fn is_drawn_line(doc: &Document, page: u32, id: u32) -> bool {
    let reader = Reader::new(doc);
    reader.find(page, id).is_some_and(|at| is_drawn_line_at(&reader, &at))
}

/// Writes into the drawn line at `at` the ends, `Height` and `LocPinY` of `line`; `Width`, `Angle` and the pin follow their formulas, and one that holds a value only is
/// written too. An end that holds a formula, and a cell that `GUARD` protects, is not overwritten: the call is refused in words, and the caller's copy of the document is dropped.
/// Nothing is settled.
pub(crate) fn write_frame(doc: &mut Document, page: u32, at: &ShapeRef, line: &OneD) -> Result<(), Problem> {
    for value in [line.begin.0, line.begin.1, line.end.0, line.end.1] {
        checked("coordinate", value)?;
    }
    let sheet = SheetRef::Shape(at.clone());
    let writes: Vec<(&'static str, Cell)> = {
        let reader = Reader::new(doc);
        let mut writes = Vec::new();
        for (name, cell) in line.cells() {
            let held = reader.resolver().resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell);
            let has_formula = held.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)));
            let guarded = held.is_some_and(Cell::is_guarded);
            let write = match name {
                "BeginX" | "BeginY" | "EndX" | "EndY" => {
                    if has_formula {
                        return Err(Problem::failed(format!("{name} holds a formula, so moving the line's end would cut it: the edit is refused")));
                    }
                    true
                }
                "Height" | "LocPinY" => {
                    if guarded {
                        return Err(Problem::failed(format!("{name} holds GUARD, so the drawing window does not change it: the edit is refused")));
                    }
                    true
                }
                // The frame follows the ends by its formulas; one that is a number only follows them by being written.
                "PinX" | "PinY" | "Width" | "LocPinX" | "Angle" => !has_formula,
                _ => false,
            };
            if write {
                writes.push((name, cell));
            }
        }
        writes
    };
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut held = shape.counted_sheet();
    for (name, cell) in writes {
        held.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}

/// Makes the drawn line at `at` a two-dimensional shape where it stands: its ends and their glue go, its pin, size and angle become values, and its local pin follows
/// its size. The caller then writes the rows of the new box and moves the pin so that nothing drawn moves. Nothing is settled.
pub(crate) fn make_two_d(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let (id, pin, size, angle) = {
        let reader = Reader::new(doc);
        let shape = reader.doc().shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let n = |name: &str| reader.number(&sheet, name);
        (shape.id, (n("PinX"), n("PinY")), (n("Width"), n("Height")), n("Angle"))
    };
    for which in [Which::Begin, Which::End] {
        set_glue(doc, page, id, which, None)?;
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut held = shape.counted_sheet();
    for gone in END_CELLS.iter().chain(&END_TRIGGERS) {
        // The cell the shape holds: a trigger it never had is no cell to take out.
        held.remove_cell(&CellAddr::direct(gone));
    }
    for (name, cell) in [
        ("PinX", exact_length(pin.0)),
        ("PinY", exact_length(pin.1)),
        ("Width", exact_length(size.0)),
        ("Height", exact_length(size.1)),
        ("LocPinX", formula("Width*0.5", size.0 * 0.5)),
        ("LocPinY", formula("Height*0.5", size.1 * 0.5)),
        ("Angle", Cell::constant(Value::from_number(angle).unwrap_or_else(|| Value::from_text("0")))),
    ] {
        held.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}
