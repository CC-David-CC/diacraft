//! Our rule, the owner's rulings of 2026-11-30: a master of Cursors and of the Wireframe folder's
//! three stencils (Common Icons, Web and Media Icons, Cursors and Gestures) is a group of DiaCraft's own parts, not the reference's layout of members
//! The Software folder's icons stay one shape, as the reference's are. Its picture is split by part:
//!
//! * **Body**: the closed shapes of the picture, filled with the theme's light colour and drawn with no line, behind the rest (a pointer's body, a
//!   fingertip, an hourglass's bulbs). A picture with no closed shape has none.
//! * **Outline**: the strokes of the closed shapes; in a picture with no closed shape, its longest stroke.
//! * **Detail**: the other strokes and the dots (an arrowhead, a question mark, the rays of a tap). A picture whose strokes are all the outline's has none.
//!
//! So a master is a group of 1 to 3 members (a cursor of 2 or 3; a single stroke, as Remove's, is one). Each member stands over the whole group (its frame `GUARD`ed formulas of the group's, so a click or a
//! drag takes the group), its points shares of that box placed by the one fit of the whole picture, so the parts stand where the single picture
//! drew them. The group keeps the size, the menu, the `User` rows, the locks, the handle **and the words** (the owner's rulings of 2026-11-30 and
//! ORG.GROUPS.ODG: it is the text edit target, its block on its own handle); the members hold the line and the fill, and none a text block.

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Shape, ShapeType, Sheet, Value};

use crate::stencil::family_icons::art::{Glyph, Run};
use crate::stencil::family_icons::build::{Fit, bounds, closes, sections};
use crate::stencil::maths::SameMaths;
use crate::stencil::{MASTER_SHAPE_ID, number_text, put};

/// The fill of a grouped master's body, with no theme: the theme's light colour, white.
const BODY_FILL: &str = "THEMEVAL(\"Light\",RGB(255,255,255))";
/// Two points this close, as shares of the square, are one.
const SAME: f64 = 1e-9;

/// One part of a grouped master's picture: its name in the master, its runs, and whether it is the filled body.
#[derive(Debug)]
pub(super) struct Part {
    pub(super) name: &'static str,
    pub(super) runs: Vec<Run>,
    pub(super) body: bool,
}

/// Whether a closed run is no wider and no taller than the stroke: a dot the stroke draws whole (as `family_icons::build` reads it).
fn is_dot(run: &Run, stroke: f64) -> bool {
    bounds(std::slice::from_ref(run)).is_some_and(|b| b.width() <= stroke + SAME && b.height() <= stroke + SAME)
}

/// How far a run reaches: the diagonal of its box.
fn reach(run: &Run) -> f64 {
    bounds(std::slice::from_ref(run)).map_or(0.0, |b| b.width().same_hypot(b.height()))
}

/// The parts of a grouped master's picture, in the order they stand from the back: Body, Outline, Detail, each only where it holds a run.
pub(super) fn parts(glyph: &Glyph) -> Vec<Part> {
    let (shut, open): (Vec<&Run>, Vec<&Run>) = glyph.runs.iter().partition(|run| closes(run) && !is_dot(run, glyph.stroke));
    let (outline, detail): (Vec<Run>, Vec<Run>) = if shut.is_empty() {
        // No closed shape: the longest stroke is the outline (the first of equals).
        let longest = open.iter().enumerate().fold(None, |best: Option<(usize, f64)>, (at, run)| {
            let r = reach(run);
            match best {
                Some((_, b)) if b >= r => best,
                _ => Some((at, r)),
            }
        });
        let at = longest.map_or(usize::MAX, |(at, _)| at);
        let main: Vec<Run> = open.get(at).map(|run| (*run).clone()).into_iter().collect();
        let rest: Vec<Run> = open.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, run)| (*run).clone()).collect();
        (main, rest)
    } else {
        (shut.iter().map(|r| (*r).clone()).collect(), open.iter().map(|r| (*r).clone()).collect())
    };
    let body: Vec<Run> = shut.iter().map(|r| (*r).clone()).collect();
    [("Body", body, true), ("Outline", outline, false), ("Detail", detail, false)]
        .into_iter()
        .filter(|(_, runs, _)| !runs.is_empty())
        .map(|(name, runs, body)| Part { name, runs, body })
        .collect()
}

/// A number cell.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A formula cell with no cached value: the master's build works it out.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// The members of a grouped master: one shape for each part of `glyph`, placed by `fit`, drawn with a line `weight` inches wide
/// in the colour `line`.
pub(super) fn members(glyph: &Glyph, fit: &Fit, line: &str, weight: f64) -> Vec<Arc<Shape>> {
    parts(glyph).into_iter().enumerate().map(|(place, part)| Arc::new(member(place, &part, glyph.stroke, fit, line, weight))).collect()
}

/// One member: its frame over the whole group, its line and fill, and its part's `Geometry` sections.
fn member(place: usize, part: &Part, stroke: f64, fit: &Fit, line: &str, weight: f64) -> Shape {
    let id = MASTER_SHAPE_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (name, text) in [
        ("PinX", format!("GUARD({group}!Width*0.5)")),
        ("PinY", format!("GUARD({group}!Height*0.5)")),
        ("Width", format!("GUARD({group}!Width)")),
        ("Height", format!("GUARD({group}!Height)")),
        ("LocPinX", "Width*0.5".to_owned()),
        ("LocPinY", "Height*0.5".to_owned()),
    ] {
        put(cells, name, formula(&text).with_unit("IN"));
    }
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    put(cells, "LineWeight", Cell::constant(Value::from_text(&number_text(weight))).with_unit("IN"));
    put(cells, "LineCap", plain(0.0));
    put(cells, "LinePattern", plain(1.0));
    put(cells, "LineColor", formula(line));
    if part.body {
        put(cells, "FillPattern", plain(1.0));
        put(cells, "FillForegnd", formula(BODY_FILL));
    }
    let glyph = Glyph { runs: part.runs.clone(), stroke };
    for (at, mut section) in sections(&glyph, fit).into_iter().enumerate() {
        put(&mut section.cells, "NoFill", plain(if part.body { 0.0 } else { 1.0 }));
        put(&mut section.cells, "NoLine", plain(if part.body { 1.0 } else { 0.0 }));
        sheet.insert_section(at, Arc::new(section));
    }
    let name: Arc<str> = Arc::from(part.name);
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}
