//! A container's settings: how it resizes, its margin, whether it is locked, where its heading sits and its style.
//!
//! The specifications name the settings of the Container Format tab (Margins, Fit to Contents, Automatic Resize with None, Expand as Needed and Always Fit to Contents, Heading
//! Style, Lock Container) and no cell a file holds them in. So they are `User` rows of ours, `User.DiaCraftContainer*`, on the container (`stencil/container.rs`), and a
//! container that has none of them (one a file holds) has the defaults: it expands as needed, with a margin of a quarter inch, unlocked, with no strip of ours.
//! **A frame of a cross-functional flowchart that a file holds and that has no margin cell** keeps the room it had round its lists: the margin of a quarter inch is the one the
//! Margins menu marks, and the automatic refit that expands as needed does not add it to such a frame (`fit.rs` `plan_one`), or a lane that goes would grow the frame at the right and below.
//!
//! **The margin of a cross-functional frame and of its lanes** (census) is the reference's
//! cell alone: the frame's `User.visMargins`, which the Margins menu marks, and a lane's `User.msvSDContainerMargin` ([`super::lists::margin_cell`]). A part that holds no such cell has the
//! default margin. Every other container reads DiaCraft's own row, `User.DiaCraftContainerMargin`.
//!
//! **The title bar of a cross-functional frame** (DiaCraft's reading of R260 "The frame's heading height", census) is as thick as its
//! `User.visHeadingHeight`: 0.5 in on a new US frame, 10 mm on a metric one, a file's own value on an opened one. The layout grows the frame outside its lists by it
//! And a style puts the bar on at that thickness. A pool and every other container keep their strip: `User.DiaCraftContainerBand`, else 0.3 in. A frame with no style
//! has no bar (the frame is the box of its lists) until a style is put on.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};

use super::lists::{MarginCell, margin_cell, own_role};
use super::page::{Page, Rect};
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::designs::{self, Design, UNIT_INCHES};
use crate::stencil::container::{BAND_ROW, HEADING_ROW, LOCK_ROW, MARGIN_ROW, REFERENCE_LOCK_ROW, RESIZE_ROW, STYLE_ROW, Side, find_style};
use crate::stencil::swimlane::{FRAME_HEADING_ROW, FRAME_MARGIN_ROW, LANE_MARGIN_ROW};

/// How a container follows its members' boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resize {
    /// It stays the size it is.
    None,
    /// It grows to hold a member that needs more room, and never shrinks.
    Expand,
    /// It is always the size that just holds its members.
    Fit,
}

impl Resize {
    pub fn number(self) -> u8 {
        match self {
            Resize::None => 0,
            Resize::Expand => 1,
            Resize::Fit => 2,
        }
    }

    pub fn from_number(n: f64) -> Resize {
        if (n - 0.0).abs() < 0.5 {
            Resize::None
        } else if (n - 2.0).abs() < 0.5 {
            Resize::Fit
        } else {
            Resize::Expand
        }
    }

    /// The word programs use: `none`, `expand`, `fit`.
    pub fn word(self) -> &'static str {
        match self {
            Resize::None => "none",
            Resize::Expand => "expand",
            Resize::Fit => "fit",
        }
    }

    pub fn from_word(word: &str) -> Option<Resize> {
        [Resize::None, Resize::Expand, Resize::Fit].into_iter().find(|r| r.word() == word)
    }
}

/// The thickness of the heading strip, in paper inches (ours).
pub const BAND_INCHES: f64 = 0.3;

/// The margin a container has when it holds none of its own, in paper inches.
pub const DEFAULT_MARGIN_INCHES: f64 = 0.25;

/// Two margins closer than this, in paper inches, are the same length: the Margins menu marks a length this near (`container_ui.rs`), and a choice this near what a container has is no change.
pub const MARGIN_SAME_INCHES: f64 = 1.0e-6;

/// The presets of the Margins menu, in paper inches (the specification does not describe its choices: these are ours).
pub const MARGIN_PRESETS: [(&str, f64); 4] = [("none", 0.0), ("narrow", 0.1), ("medium", DEFAULT_MARGIN_INCHES), ("wide", 0.5)];

/// The `User` row by which a container or a list of the reference application's asks for no Container Format tab.
const NO_RIBBON_ROW: &str = "msvSDContainerNoRibbon";

/// Whether the shape `id` holds [`NO_RIBBON_ROW`] TRUE (a number but 0), its own or inherited. A spent budget is an error and never "no".
pub(super) fn no_ribbon(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    page.work.charge(2)?;
    let held = page.sheet(id).and_then(|s| page.reader.worked().number_at(page.reader.resolver(), &s, &row(NO_RIBBON_ROW)));
    Ok(held.is_some_and(|n| n != 0.0))
}

/// What a container's settings say, in the page's drawing units.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Settings {
    pub resize: Resize,
    pub margin: f64,
    /// Whether the margin is the container's own: a cell it holds ([`chosen_margin`]'s), and not the default every container has.
    pub margin_held: bool,
    pub locked: bool,
    pub heading: Side,
    /// The style's id, when the container is one made here.
    pub style: Option<String>,
    /// The design, when the style is one of the fifteen designs.
    pub design: Option<&'static Design>,
    /// The heading strip's thickness: 0 for a container with no strip of ours, and for a design, whose heading is a share of its box ([`Settings::fit_box`]).
    pub band: f64,
    /// Drawing units to a unit of the designs.
    pub unit: f64,
}

fn row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

impl Settings {
    /// What the container `id` says (the defaults for a cell it has not). The reads are charged: a spent budget is an error and never the defaults.
    pub(super) fn read(page: &Page<'_>, id: u32) -> Result<Settings, Problem> {
        page.work.charge(8)?;
        let sheet = page.sheet(id);
        // A row that holds no number (a text, no value) is none.
        let number = |name: &str| sheet.as_ref().and_then(|s| page.reader.worked().number_at(page.reader.resolver(), s, &row(name)));
        let text = sheet.as_ref().and_then(|s| {
            let found = page.reader.resolver().resolve(s, &row(STYLE_ROW))?;
            Some(page.reader.worked().text_of(s, &row(STYLE_ROW), &found)?.trim().to_owned())
        });
        let older = text.as_deref().and_then(find_style);
        let design = text.as_deref().and_then(designs::find);
        let style = older.map(|s| s.id).or_else(|| design.map(|d| d.id)).map(str::to_owned);
        // A cross-functional part's margin is the reference's cell and no other, and a frame's title bar is as thick as its heading height. The part is
        // asked of a shape that holds such a cell, and of one whose own margin row a swimlane's role row stands beside; a file's cells are not searched for any other container's.
        let (frame_cell, lane_cell, heading_cell) = (number(FRAME_MARGIN_ROW), number(LANE_MARGIN_ROW), number(FRAME_HEADING_ROW));
        let own_margin = number(MARGIN_ROW);
        let part = if frame_cell.is_some() || lane_cell.is_some() || heading_cell.is_some() || (own_margin.is_some() && own_role(page, id)?.is_some())
        {
            margin_cell(page, id)?
        } else {
            None
        };
        let held = match part {
            Some(MarginCell::Frame) => frame_cell.filter(|m| m.is_finite()),
            Some(MarginCell::Lane) => lane_cell.filter(|m| m.is_finite()),
            None => own_margin,
        };
        let heading_height = if part == Some(MarginCell::Frame) { heading_cell } else { None };
        let strip = |b: &f64| b.is_finite() && *b > 0.0;
        Ok(Settings {
            resize: number(RESIZE_ROW).map_or(Resize::Expand, Resize::from_number),
            margin: chosen_margin(held, DEFAULT_MARGIN_INCHES * page.k),
            margin_held: held.is_some(),
            locked: locked_by(number),
            heading: number(HEADING_ROW).map_or(Side::Top, Side::from_number),
            // A cross-functional frame's heading height, else the strip a shape holds of its own, else the usual one.
            band: if older.is_some() {
                heading_height.filter(strip).or_else(|| number(BAND_ROW).filter(strip)).unwrap_or(BAND_INCHES * page.k)
            } else {
                0.0
            },
            unit: UNIT_INCHES * page.k,
            style,
            design,
        })
    }

    /// The box a container needs to hold `content` (its members' boxes with the margin round them) and its heading, no smaller on any side than `floor` when one is given. An older style's heading is a
    /// strip of a fixed thickness; a design's is a share of the box's depth (and a number of units), so that the box is made deeper until the share holds the strip it is.
    pub(super) fn fit_box(&self, content: Rect, floor: Option<Rect>) -> Rect {
        let Some(design) = self.design else {
            let mut need = content;
            match self.heading {
                Side::Top => need.y1 += self.band,
                Side::Bottom => need.y0 -= self.band,
                Side::Left => need.x0 -= self.band,
                Side::Right => need.x1 += self.band,
            }
            return floor.map_or(need, |f| f.union(need));
        };
        heading_box(content, floor, self.heading, design.band.0, design.band.1 * self.unit)
    }
}

/// Whether the container whose `User` rows `number` reads has Lock Container on: by the reference's `User.msvSDContainerLocked` where it holds a
/// number, so that a change another program made to it wins, else by DiaCraft's own `User.DiaCraftContainerLock`.
pub(super) fn locked_by(number: impl Fn(&str) -> Option<f64>) -> bool {
    number(REFERENCE_LOCK_ROW).filter(|n| n.is_finite()).or_else(|| number(LOCK_ROW)).is_some_and(|n| n != 0.0)
}

/// The two cells Lock Container writes, on or off, the reference's as a truth value, so that they are in step.
pub(super) fn lock_cells(on: bool) -> [(&'static str, Cell); 2] {
    let n = f64::from(u8::from(on));
    [(REFERENCE_LOCK_ROW, number_cell(n).with_unit("BOOL")), (LOCK_ROW, number_cell(n))]
}

/// The margin a container has: `held`, the number its margin cell holds, else `default`; never negative, and 0 for a number that is no finite one.
pub(super) fn chosen_margin(held: Option<f64>, default: f64) -> f64 {
    match held.unwrap_or(default) {
        m if m.is_finite() => m.max(0.0),
        _ => 0.0,
    }
}

/// The box that holds `content` (and `floor`) whose heading on `side`, `share` of the depth and `extra` drawing units, lies clear of the content.
pub(super) fn heading_box(content: Rect, floor: Option<Rect>, side: Side, share: f64, extra: f64) -> Rect {
    // A share past nine tenths would ask for a box with no end to it: the table's shares are all under a quarter and a half.
    let share = share.clamp(0.0, 0.9);
    let mut out = floor.map_or(content, |f| f.union(content));
    // `hi` is the box's edge on the heading's side and `lo` the far one: the depth is `hi - lo`, and the heading is `share * depth + extra`, which must end where the content begins.
    match side {
        Side::Top => out.y1 = out.y1.max((content.y1 + extra - share * out.y0) / (1.0 - share)),
        Side::Right => out.x1 = out.x1.max((content.x1 + extra - share * out.x0) / (1.0 - share)),
        Side::Bottom => out.y0 = out.y0.min((content.y0 - extra - share * out.y1) / (1.0 - share)),
        Side::Left => out.x0 = out.x0.min((content.x0 - extra - share * out.x1) / (1.0 - share)),
    }
    out
}

/// Writes a `User` row of a container's settings on the shape at `at` of the page's list.
pub(super) fn put(doc: &mut Document, page: u32, at: usize, name: &str, cell: Cell) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    shape.counted_sheet().set_cell(&row(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// A whole-number cell.
pub(super) fn number_cell(n: f64) -> Cell {
    Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text("0")))
}

/// A length cell in drawing units.
pub(super) fn length_cell(n: f64) -> Cell {
    number_cell(n).with_unit("IN")
}

/// A text cell the way a file holds one: the string as the formula, and the text as the value.
pub(super) fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text)))
}
