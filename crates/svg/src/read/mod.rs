//! Reading an SVG into editable ShapeSheet shapes, for pasting (CLIP.SVG).
//!
//! [`read`] takes the bytes of an SVG document and gives a [`Selection`]: a document of one page whose shapes are the drawing's, each one
//! editable. Rectangles, circles, ellipses, lines, polylines, polygons and paths become shapes with their geometry; groups become groups;
//! text becomes text shapes; fills, lines, opacity and linear gradients become the shape's cells; transforms are baked into the geometry,
//! with the turn kept as the shape's angle. Physical size is kept: 96 CSS pixels are an inch.
//!
//! **All or nothing.** What shows in the SVG and cannot be made into shapes (a picture, a filter, a mask, a clip that cuts, ...) refuses
//! the whole read, naming each kind ([`Feature`]), so that a paste never holds part of a drawing. What is drawn differently is named in
//! [`Selection::notes`].
//!
//! **Hostile input.** Pasted data is hostile. Nothing is fetched, run or loaded: no file, no address, no script, no font. The XML is read by
//! the container's bounded reader (no declarations, no entities of the file's own); elements, shapes, path segments, text, style sheets and
//! selector work are bounded by [`Limits`], whose ceilings no caller can raise; every coordinate is held to what a drawing may hold; and the
//! walk is bounded in depth. Nothing panics.

mod build;
mod css;
mod error;
mod geometry;
mod limits;
mod paint;
mod scene;
mod style;
mod text;
mod tidy;
mod values;
mod viewport;
mod walk;
mod xml;

use diacraft_doc::Document;
use diacraft_sort::SharedSort as _;
use kurbo::Affine;

pub use error::{Feature, Note, NoteKind, ReadError};
pub use limits::{Limits, Work};

use geometry::Frame;
use style::Style;
use values::{DEFAULT_FONT_SIZE, Measure, length};
use viewport::Viewport;
use walk::{Context, Walker};

/// The size of a drawing that says nothing of its size, in pixels, before its content says better (CSS's size of a replaced element).
const ASSUMED: (f64, f64) = (300.0, 150.0);
/// The largest viewport side, in pixels (some 10,000 inches).
const MAX_SIDE: f64 = 1.0e6;

/// The shapes an SVG made, in a document of their own.
#[derive(Debug)]
pub struct Selection {
    /// A document with the root style of a new drawing and one page that holds the shapes.
    pub document: Document,
    /// The page's `ID`.
    pub page: u32,
    /// The `ID`s of the shapes at the top of the page, the back one first.
    pub ids: Vec<u32>,
    /// The size of the drawing's viewport in inches, which is the page's.
    pub size: (f64, f64),
    /// What is drawn differently from the SVG, or ignored.
    pub notes: Vec<Note>,
    /// What the read cost.
    pub work: Work,
}

/// The size the root says it has, in pixels, side by side: `None` for a side it leaves out or gives as a share of what holds it.
fn stated(root: &diacraft_container::xml::El) -> Result<[Option<f64>; 2], ReadError> {
    let side = |name: &str| match root.attr(name).map(str::trim) {
        None | Some("auto") => Ok(None),
        Some(v) if v.ends_with('%') => Ok(None),
        Some(v) => length(v, Measure { percent_of: 0.0, font_size: DEFAULT_FONT_SIZE })
            .filter(|n| (0.0..=MAX_SIDE).contains(n))
            .map(Some)
            .ok_or(ReadError::Malformed { element: "svg", what: "an unreadable size" }),
    };
    Ok([side("width")?, side("height")?])
}

/// The sides of the root's size that it states or its view box gives, in pixels, side by side, and the map of its content: `None` for
/// a side the content must give.
fn root_viewport(root: &diacraft_container::xml::El) -> Result<([Option<f64>; 2], viewport::Mapped), ReadError> {
    let [width, height] = stated(root)?;
    let view = viewport::view_box(root)?;
    let size = match (width, height, view) {
        (Some(w), Some(h), _) => [Some(w), Some(h)],
        (Some(w), None, Some(b)) => [Some(w), Some(w * b.h / b.w)],
        (None, Some(h), Some(b)) => [Some(h * b.w / b.h), Some(h)],
        (None, None, Some(b)) => [Some(b.w), Some(b.h)],
        // A side alone fixes that side; the other is what the content draws.
        (Some(w), None, None) => [Some(w), None],
        (None, Some(h), None) => [None, Some(h)],
        _ => [None, None],
    };
    if size.iter().flatten().any(|n| *n == 0.0) {
        return Err(ReadError::Empty);
    }
    if size.iter().flatten().any(|n| !(*n > 0.0 && *n <= MAX_SIDE)) {
        return Err(ReadError::Malformed { element: "svg", what: "an unusable size" });
    }
    let area = Viewport { x: 0.0, y: 0.0, width: size[0].unwrap_or(ASSUMED.0), height: size[1].unwrap_or(ASSUMED.1) };
    let mapped = viewport::map(root, area)?;
    Ok((size, mapped))
}

/// How [`read_stretched`] lays a drawing: the viewport's pixels are scaled by `x` and `y` before they become shapes, and the drawing's size with
/// them. The lengths of a shape's own that are no geometry (line widths, text sizes) are scaled by `lengths`, the one scale of a picture that keeps its proportions, and curves are followed `fine`
/// times as closely as [`read`] follows them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub x: f64,
    pub y: f64,
    pub lengths: f64,
    pub fine: f64,
}

impl Stretch {
    /// The drawing as it is.
    const NONE: Stretch = Stretch { x: 1.0, y: 1.0, lengths: 1.0, fine: 1.0 };

    fn usable(self) -> bool {
        [self.x, self.y, self.lengths, self.fine].iter().all(|n| n.is_finite() && *n > 0.0)
    }
}

/// The size on paper, in inches, that the root of the SVG in `bytes` states: its `width` and `height`, one of them with the proportions of its `viewBox`, or the
/// `viewBox`'s own, and CSS's 300 by 150 pixels for a side it states none of. What the drawing draws is not looked at.
///
/// # Errors
/// As [`read`] for bytes it does not take, for a root that is not `svg`, and for a size of 0 or one past use.
pub fn stated_size(bytes: &[u8], limits: &Limits) -> Result<(f64, f64), ReadError> {
    let root = root_of(bytes, &limits.held())?;
    let (size, _) = root_viewport(&root)?;
    Ok((size[0].unwrap_or(ASSUMED.0) / values::PX_PER_IN, size[1].unwrap_or(ASSUMED.1) / values::PX_PER_IN))
}

/// The root of the SVG in `bytes`, within the held `limits`.
fn root_of(bytes: &[u8], limits: &Limits) -> Result<diacraft_container::xml::El, ReadError> {
    if bytes.len() > limits.max_input_bytes {
        return Err(ReadError::TooLarge { what: "bytes", limit: limits.max_input_bytes as u64 });
    }
    xml::parse(bytes, limits)
}

/// Reads the SVG in `bytes` into editable shapes, within `limits`. It gives all of the drawing or none of it.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Selection, ReadError> {
    read_laid(bytes, limits, Stretch::NONE)
}

/// [`read`], with the drawing stretched as `stretch` says.
///
/// # Errors
/// As [`read`], and [`ReadError::Malformed`] for a stretch whose numbers are not all more than 0.
pub fn read_stretched(bytes: &[u8], limits: &Limits, stretch: Stretch) -> Result<Selection, ReadError> {
    if !stretch.usable() {
        return Err(ReadError::Malformed { element: "svg", what: "an unusable size" });
    }
    read_laid(bytes, limits, stretch)
}

fn read_laid(bytes: &[u8], limits: &Limits, stretch: Stretch) -> Result<Selection, ReadError> {
    let limits = limits.held();
    let root = root_of(bytes, &limits)?;
    let mut walker = Walker::new(limits, &root)?;
    walker.stretch = stretch;
    let (size, mapped) = root_viewport(&root)?;
    walker.scope.declare(&root);
    walker.path.push(&root);
    let base = Context {
        style: Style::default(),
        map: Affine::IDENTITY,
        frame: Frame { width: mapped.size.0, height: mapped.size.1, font_size: DEFAULT_FONT_SIZE },
    };
    let (style, own) = walker.style_of(&root, &base)?;
    let mut items = Vec::new();
    if !own.hidden && walker.effects_allowed(&own) {
        let context = Context { style, map: Affine::scale_non_uniform(stretch.x, stretch.y) * mapped.map, ..base };
        walker.children(&root, &context, &mut items)?;
    }
    let items = tidy::merge(items);
    if !walker.unsupported.is_empty() {
        walker.unsupported.shared_sort();
        return Err(ReadError::Unsupported { features: walker.unsupported });
    }
    if items.is_empty() {
        return Err(ReadError::Empty);
    }
    // A side a drawing gives no size for is as large as what it draws, from the viewport's top left corner.
    let extent = Walker::extent(&items).unwrap_or_default();
    let side = |stated: Option<f64>, drawn: f64, by: f64| stated.unwrap_or_else(|| (drawn / by).clamp(1.0, MAX_SIDE)) * by;
    let size = (side(size[0], extent.x1, stretch.x), side(size[1], extent.y1, stretch.y));
    let work = walker.work();
    let mut notes = std::mem::take(&mut walker.notes);
    let (document, ids) = build::document(items, size, &mut notes)?;
    notes.shared_sort_by_key(|n| n.kind);
    let page = document.pages.get(0).map_or(1, |p| p.id);
    Ok(Selection { document, page, ids, size: (size.0 / values::PX_PER_IN, size.1 / values::PX_PER_IN), notes, work })
}
