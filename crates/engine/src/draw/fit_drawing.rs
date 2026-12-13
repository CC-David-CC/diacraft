//! Fit to Drawing (owner ruling 2026-11-30, Q36 (a)): the page takes the size of the box round its shapes, with the page's print margins as
//! the white space round it, and Auto Size goes off ("Fit to Drawing resizes the drawing page to the shapes with only the page margin as white
//! space around, and turns Auto Size off if it was on"; "After Fit to Drawing, the margin set here is the white space kept
//! around the shapes").
//!
//! **The rules.** The specification says what the page becomes; how the box is measured and how the drawing keeps its place are ours, and named:
//!
//! * Our rule. The box is round every **top-level shape of the page that shows**: not a guide, not deleted, and not a shape whose layers are all hidden
//!   (the `hidden`, the rule the window's pointer uses). A shape counts by the box round the paths it draws, a group by its members' paths
//!   (`snap::geometry::path_box`, the box Snap & Glue aligns a turned shape by), and by its frame's corners when it draws no path (a picture, a shape of text alone)
//!   or when the page's budget for paths is spent ([`Budget::page`]). **Line widths are in the box**: each shape's box grows on every side by half the widest line
//!   that it or a member of it draws (`LineWeight`, a thickness on paper; read as the renderer reads it, 0.01 inch where nothing holds it, and no line
//!   where `LinePattern` is 0). Line ends, shadows, effects and text that runs past a shape's frame are not in the box.
//! * The page on paper is the box plus the page's four print margins (`PageLeftMargin`, `PageRightMargin`, `PageTopMargin`, `PageBottomMargin`)
//!   as printing reads them (`diacraft_render::print::PrintSetup`: a quarter of an inch where the page holds none, as the root style does; a new drawing's page
//!   holds 0, so its shapes are fitted with no white space). The margins are inches on the page's paper: the print zoom is not applied to them.
//! * Our rule. **The shapes are carried, not the page's origin.** A page's origin is its lower-left corner and no cell
//!   moves it, so the box's lower-left corner is brought to the corner the left and bottom margins make by carrying every top-level shape of the page together
//!   (guides, hidden shapes and the shapes of locked layers included), as Auto Size carries them when it grows on the left or the bottom (`page_fit.rs`):
//!   the drawing does not change in itself, connectors are not routed again and a glued end follows its shape. The grid's and the rulers' origins stay with the
//!   page. A page of more than [`MAX_SHIFT_SHAPES`] top-level shapes that needs carrying is refused in words.
//! * Auto Size goes off: `DrawingResizeType` is written 2 when the page had Auto Size on or deferred to `DrawingSizeType` (0), and
//!   `DrawingSizeType` is written 1, "hugging its contents".
//! * Our rule. A page that shows no shape is left as it is, and the answer says so: no undo step.
//! * Only the page's own shapes count, and its background page is not touched; a background page is fitted to its own
//!   shapes when it is the page named.
//! * Our rule. A box narrower or lower than [`MIN_PAGE_INCHES`] gives the least page, the shapes at its left and bottom margins; a page that would be
//!   more than [`MAX_PAGE_INCHES`] on paper or [`MAX_COORD`] drawing units on a side, and a page whose size cells are protected by `GUARD`, are refused in words.
//!
//! **What it costs.** One walk of the page's top-level shapes, the walk of the page's layers when a layer is not plain, the page's budget for paths
//! ([`Budget::page`]), and, when the page moves, one carry of its top-level shapes and `Connect` rows.

use std::collections::HashMap;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, ShapeType, SheetRef, Value, WriteOrigin, WriteOutcome};
use diacraft_render::print::PrintSetup;

use super::layers::{Standing, page_standing};
use super::page_fit::{MAX_SHIFT_SHAPES, shift_contents};
use super::page_setup::{MAX_PAGE_INCHES, MIN_PAGE_INCHES, auto_size_on, geometry};
use super::read::Reader;
use super::settle::{route_recalculated, settle_kept};
use super::{MAX_COORD, Problem};
use crate::snap::geometry::{Budget, MAX_BOX_MEMBERS, PathBox, path_box};
use crate::stencil::number_text;

/// Two lengths closer than this, in inches or drawing units, are the same.
const SAME: f64 = 1.0e-9;

/// A line's width where nothing on a shape's way holds `LineWeight`: the renderer's (`render/src/style.rs`), 0.01 inch.
const DEFAULT_LINE_WEIGHT: f64 = 0.01;

/// A box on paper, in inches: (left, bottom) and (right, top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperBox {
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
    pub top: f64,
}

impl PaperBox {
    fn of_rect(r: kurbo::Rect) -> Option<PaperBox> {
        let b = PaperBox { left: r.x0, bottom: r.y0, right: r.x1, top: r.y1 };
        b.is_finite().then_some(b)
    }

    fn is_finite(&self) -> bool {
        [self.left, self.bottom, self.right, self.top].iter().all(|v| v.is_finite())
    }

    fn grown(self, by: f64) -> PaperBox {
        PaperBox { left: self.left - by, bottom: self.bottom - by, right: self.right + by, top: self.top + by }
    }

    fn union(self, other: PaperBox) -> PaperBox {
        PaperBox {
            left: self.left.min(other.left),
            bottom: self.bottom.min(other.bottom),
            right: self.right.max(other.right),
            top: self.top.max(other.top),
        }
    }
}

/// The page's four print margins on paper, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// What Fit to Drawing would make of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitPlan {
    /// The box round what the page shows, on paper.
    pub contents: PaperBox,
    pub margins: Margins,
    /// The page on paper, in inches.
    pub width: f64,
    pub height: f64,
    /// How far the shapes are carried, in paper inches.
    pub moved: (f64, f64),
}

/// What [`fit_to_drawing`] did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitted {
    /// The plan, or `None` for a page that shows no shape.
    pub plan: Option<FitPlan>,
    /// Whether the document changed: a page that fits its drawing already is left alone.
    pub changed: bool,
}

/// Half the widest line that the shape at `at` or a member of it draws, in paper inches: no more than [`MAX_BOX_MEMBERS`] shapes are read, as the box round
/// their paths reads no more.
fn line_reach(reader: &Reader<'_>, doc: &Document, at: &ShapeRef) -> f64 {
    let mut widest = 0.0_f64;
    let mut stack = vec![at.clone()];
    let mut seen = 0usize;
    while let Some(cur) = stack.pop() {
        seen += 1;
        if seen > MAX_BOX_MEMBERS {
            break;
        }
        let Some(shape) = doc.shape(&cur) else { continue };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        if cur.path.len() < diacraft_doc::MAX_SHAPE_DEPTH {
            for i in 0..shape.children.len() {
                let Ok(i) = u32::try_from(i) else { break };
                let mut path = cur.path.clone();
                path.push(i);
                stack.push(ShapeRef { owner: cur.owner, path });
            }
        }
        let sheet = SheetRef::Shape(cur);
        // The renderer draws no line for `LinePattern` 0, and reads 0 where nothing on the way holds it (`render/src/style.rs`).
        let pattern = reader.number(&sheet, "LinePattern");
        if !pattern.is_finite() || pattern.round() == 0.0 {
            continue;
        }
        let weight = if reader.is_set(&sheet, &CellAddr::direct("LineWeight")) { reader.number(&sheet, "LineWeight") } else { DEFAULT_LINE_WEIGHT };
        if weight.is_finite() && weight > widest {
            widest = weight;
        }
    }
    widest / 2.0
}

/// The box round the frame's corners of the shape at `at`, on paper at `k` drawing units to a paper inch.
fn corner_box(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<PaperBox> {
    let corners = reader.corners(at);
    let first = corners.first()?;
    let start = PaperBox { left: first.0 / k, bottom: first.1 / k, right: first.0 / k, top: first.1 / k };
    let b = corners.iter().fold(start, |b, p| b.union(PaperBox { left: p.0 / k, bottom: p.1 / k, right: p.0 / k, top: p.1 / k }));
    b.is_finite().then_some(b)
}

/// The box round what the shapes at the top of page `page` with the `ID`s `tops` draw, on paper at `k` drawing units to a paper inch: their paths and line widths
/// measures them, and their frames' corners. `None` when none of them has a finite box.
pub(crate) fn drawn_extent(doc: &Document, page: u32, tops: &[u32], k: f64) -> Option<PaperBox> {
    let p = doc.page(page)?;
    let wanted: std::collections::HashSet<u32> = tops.iter().copied().collect();
    let reader = Reader::new(doc);
    let mut budget = Budget::page();
    let mut out: Option<PaperBox> = None;
    for (place, shape) in p.shapes.iter().enumerate() {
        if !wanted.contains(&shape.id) {
            continue;
        }
        let Ok(place) = u32::try_from(place) else { break };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![place] };
        let drawn = match path_box(&reader, doc, &at, k, &mut budget) {
            PathBox::Box(r) => PaperBox::of_rect(r),
            PathBox::Nothing | PathBox::Cut => None,
        };
        let frame = corner_box(&reader, &at, k);
        let Some(b) = drawn.map(|b| frame.map_or(b, |f| b.union(f))).or(frame) else { continue };
        let b = b.grown(line_reach(&reader, doc, &at));
        if b.is_finite() {
            out = Some(out.map_or(b, |u| u.union(b)));
        }
    }
    out
}

/// The box round what page `page` shows, on paper at `k` drawing units to a paper inch, line widths in. `None` when it shows no shape.
pub fn contents_box(doc: &Document, page: u32, k: f64) -> Result<Option<PaperBox>, Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if !(k.is_finite() && k > 0.0) {
        return Err(Problem::failed("the page's drawing scale is not a number above 0"));
    }
    // A layer table the layer commands refuse (more rows than they read) is read as having no standing, as the window reads it (`layers::has_locked_layer`).
    let standing: HashMap<u32, Standing> = page_standing(doc, page).unwrap_or_default();
    let reader = Reader::new(doc);
    let mut budget = Budget::page();
    let mut out: Option<PaperBox> = None;
    for (place, shape) in p.shapes.iter().enumerate() {
        if shape.del || shape.kind == ShapeType::Guide || standing.get(&shape.id).is_some_and(|s| s.hidden) {
            continue;
        }
        let Ok(place) = u32::try_from(place) else { break };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![place] };
        let drawn = match path_box(&reader, doc, &at, k, &mut budget) {
            PathBox::Box(r) => PaperBox::of_rect(r),
            PathBox::Nothing | PathBox::Cut => None,
        };
        let Some(b) = drawn.or_else(|| corner_box(&reader, &at, k)) else { continue };
        let b = b.grown(line_reach(&reader, doc, &at));
        if b.is_finite() {
            out = Some(out.map_or(b, |u| u.union(b)));
        }
    }
    Ok(out)
}

/// The page's print margins.
fn margins_of(doc: &Document, page: u32) -> Result<Margins, Problem> {
    let print = PrintSetup::of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    Ok(Margins { left: print.left, right: print.right, top: print.top, bottom: print.bottom })
}

/// What Fit to Drawing would make of page `page` at `k` drawing units to a paper inch (the page's own scale when `None`): the box, the margins, the page's size on
/// paper and how far the shapes go. `None` for a page that shows no shape. A page that would pass the limits is refused in words.
/// The Page Setup dialog's Preview asks it at the scale its draft holds.
pub fn plan_fit(doc: &Document, page: u32, k: Option<f64>) -> Result<Option<FitPlan>, Problem> {
    let reader = Reader::new(doc);
    let g = geometry(doc, &reader, page)?;
    let k = k.unwrap_or(g.k);
    let margins = margins_of(doc, page)?;
    let Some(contents) = contents_box(doc, page, k)? else { return Ok(None) };
    let width = (contents.right - contents.left + margins.left + margins.right).max(MIN_PAGE_INCHES);
    let height = (contents.top - contents.bottom + margins.top + margins.bottom).max(MIN_PAGE_INCHES);
    if !(width.is_finite() && height.is_finite()) || width > MAX_PAGE_INCHES || height > MAX_PAGE_INCHES {
        return Err(Problem::failed(format!(
            "the drawing would need a page of {} by {} inches, and a page is at most {MAX_PAGE_INCHES} inches on a side",
            number_text(width),
            number_text(height)
        )));
    }
    if width * k > MAX_COORD || height * k > MAX_COORD {
        return Err(Problem::failed(format!("the page would be more than {MAX_COORD} drawing units on a side at this page's drawing scale")));
    }
    let moved = (margins.left - contents.left, margins.bottom - contents.bottom);
    Ok(Some(FitPlan { contents, margins, width, height, moved }))
}

/// Fits page `page` to its drawing: writes the page's size, its size type and Auto Size, carries its shapes, and works out what
/// reads them. → the plan and whether the document changed.
pub fn fit_to_drawing(doc: &mut Document, page: u32) -> Result<Fitted, Problem> {
    let Some(plan) = plan_fit(doc, page, None)? else { return Ok(Fitted { plan: None, changed: false }) };
    let (k, writes) = {
        let reader = Reader::new(doc);
        let g = geometry(doc, &reader, page)?;
        let sheet = SheetRef::Page(page);
        let mut writes: Vec<(&'static str, f64)> = Vec::new();
        let differs = |name: &str, value: f64| {
            let addr = CellAddr::direct(name);
            !(reader.is_set(&sheet, &addr) && (reader.number(&sheet, name) - value).abs() < SAME)
        };
        for (name, value) in [("PageWidth", plan.width * g.k), ("PageHeight", plan.height * g.k), ("DrawingSizeType", 1.0)] {
            if differs(name, value) {
                writes.push((name, value));
            }
        }
        // Off, and not left deferring to the size type (`DrawingResizeType` 0), which the write above changes.
        let deferring = reader.is_set(&sheet, &CellAddr::direct("DrawingResizeType")) && reader.number(&sheet, "DrawingResizeType").round() == 0.0;
        if auto_size_on(&reader, &sheet) || deferring {
            writes.push(("DrawingResizeType", 2.0));
        }
        (g.k, writes)
    };
    let carry = (plan.moved.0 * k, plan.moved.1 * k);
    let carries = carry.0.abs() > SAME || carry.1.abs() > SAME;
    if writes.is_empty() && !carries {
        return Ok(Fitted { plan: Some(plan), changed: false });
    }
    if carries && doc.page(page).map_or(0, |p| p.shapes.len()) > MAX_SHIFT_SHAPES {
        return Err(Problem::failed(format!("the page holds more than {MAX_SHIFT_SHAPES} shapes, too many to be carried to fit the page to them")));
    }
    let was = doc.clone();
    let size = SheetRef::Page(page);
    let batch: Vec<(SheetRef, CellWrite)> = writes
        .iter()
        .map(|(name, value)| {
            let edit = CellEdit::Value(Value::from_text(&number_text(*value)));
            (size.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
        })
        .collect();
    let outcomes = doc.write_batch(batch)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("the page's size is protected (GUARD): Fit to Drawing cannot change it"));
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(name, _)| (size.clone(), CellAddr::direct(name))).collect();
    if !changed.is_empty() {
        settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })?;
        // A shape whose formula reads the page's size (a title block as wide as the page) is resized by the recalculation, and the connectors glued to it follow
        // As a size chosen does (`page_setup.rs`). This comes before the carry, which moves every shape and must route none again.
        route_recalculated(doc, &was, page)?;
    }
    if carries {
        // The carry is worked out as Auto Size's is (`page_fit.rs`): what reads a pose is worked out again, and no route is made again.
        let carried = shift_contents(doc, page, carry)?;
        settle_kept(doc, page, &Changes { cells: carried, ..Changes::default() })?;
    }
    Ok(Fitted { plan: Some(plan), changed: true })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_blank_page_shows_nothing_to_fit_to() {
        let doc = Document::new_blank();
        assert_eq!(contents_box(&doc, 1, 1.0).unwrap(), None);
        assert_eq!(plan_fit(&doc, 1, None).unwrap(), None);
        assert!(contents_box(&doc, 99, 1.0).unwrap_err().bad_params);
        assert!(contents_box(&doc, 1, 0.0).is_err());
        assert!(contents_box(&doc, 1, f64::NAN).is_err());
    }

    #[test]
    fn a_page_of_more_shapes_than_a_carry_takes_is_refused_and_left_as_it_was() {
        // Shapes of no size at the origin, more than a carry takes: their box is a point, so the page must carry them to the margins' corner, which it cannot.
        let mut doc = Document::new_blank();
        let k = u32::try_from(MAX_SHIFT_SHAPES).unwrap() + 1;
        if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
            for i in 0..k {
                page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(i + 1)));
            }
        }
        for name in ["PageLeftMargin", "PageBottomMargin"] {
            doc.write_cell(&SheetRef::Page(1), &CellAddr::direct(name), CellEdit::Value(Value::from_text("0.25")), WriteOrigin::Drawing).unwrap();
        }
        let before = doc.clone();
        let e = fit_to_drawing(&mut doc, 1).unwrap_err();
        assert!(e.message.contains("too many"), "{e:?}");
        assert_eq!(doc, before);
    }

    /// The line a theme gives a shape is in the box Fit to Drawing measures: half its weight round the shape. The `LinePattern` of a Basic Flowchart
    /// Process and of a connector, and the connector's `LineWeight`, hold the theme's marker, read as the picture reads it and not as 0 (no line, and no reach).
    #[test]
    fn the_line_a_theme_gives_a_shape_is_in_its_reach() {
        let mut s = crate::Session::new();
        s.execute("file.new", &serde_json::json!({"template": "basic_flowchart", "units": "us"})).unwrap();
        let page = s.document().unwrap().first_foreground_page().unwrap().id;
        let mut drop = |x: f64| {
            let made =
                s.execute("shape.drop", &serde_json::json!({"master": "Process", "stencil": "flowchart", "page": page, "x": x, "y": 3.0})).unwrap();
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        };
        let (a, b) = (drop(2.0), drop(5.0));
        let made = s.execute("connector.add", &serde_json::json!({"page": page, "from": {"id": a}, "to": {"id": b}})).unwrap();
        let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let doc = s.document().unwrap();
        let reader = Reader::new(doc);
        for id in [a, connector] {
            let at = doc.find_shape(Owner::Page(page), id).unwrap();
            let weight = match diacraft_render::read_cell(doc, &SheetRef::Shape(at.clone()), &CellAddr::direct("LineWeight")) {
                diacraft_render::CellValue::Num(n) => n,
                other => panic!("shape {id}'s weight is drawn as {other:?}"),
            };
            assert!(weight > 0.0, "shape {id} draws a line of {weight}");
            let reach = line_reach(&reader, doc, &at);
            assert!((reach - weight / 2.0).abs() < 1e-12, "shape {id}: a reach of {reach} for a line of {weight}");
        }
    }
}
