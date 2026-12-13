//! Inline stencils, `shape=stencil(<text>)` (M-STENCIL; S-R14 to S-R16): the shape's drawing is in the style itself.
//!
//! * **Decoded** (S-R14) by the steps of a compressed page ([`crate::decode`]): forgiving Base64, the bounded inflate (zlib behind a zlib header), URI decoding unless it was
//!   never encoded, and the clean; then parsed by the container's bounded XML, whose document type is the open's refusal, as a page's is.
//! * **The budget** (S-R16): the decoded XML is at most [`Limits::max_stencil_bytes`] and [`Limits::max_stencil_elements`] elements. The inflate is stopped at three times the XML's
//!   cap, since URI encoding makes a byte at most three, so that every XML within the budget reads and nothing past it is held. A stencil past it, or whose drawing would pass what a
//!   sheet holds, is the stand-in with `drawio_stencil_too_large`.
//! * **Charged** for what it costs: its decoding to the units of a compressed page's steps, and each cell's walk of the drawing, drawn or not, to the model's items.
//! * **Once a page** for each distinct text (S-R16): a `shape=def(n)` (S-R3) is looked up by its number, never expanded. What is kept of the drawings of a page is capped
//!   ([`MOST_KEPT`]); past it a stencil is decoded again, each decode charged to the read's work.
//! * **A failing step** (a text that does not decode, XML that does not parse, a root that is no `shape`, no size) is the stand-in of S-R13, counted by the name `stencil`: draw.io
//!   draws the default shape for it (S-R14). No `User` row keeps the text, which is no shape name to write back.
//! * **Built** (M-STENCIL) as [`outlines::Path`]s of [`outlines::Free`] rows, one section for each figure (`path`, `rect`, `roundrect`, `ellipse`) that a paint follows, `NoFill` for
//!   `stroke` and `NoLine` for `fill`; two paints of one figure add up. The angle and the ratio of an arc in a stencil that stretches are formulas of the box too, so that a resize
//!   draws the stretched ellipse, tilted or not ([`outlines::Ratio`]). A figure of `background` is painted by the first paint of `foreground`, and drawn with `fillstroke` when the
//!   `foreground` starts with a figure or has no paint. Points are formulas of `Width` and `Height` (`aspect="fixed"`: scaled by the smaller of the two ratios and centred), turned by
//!   `direction` and mirrored by a group's flips as the outlines of the table are.
//! * **A curve** is one row: a `quad` is a `RelQuadBezTo` and a `curve` a `RelCubBezTo`, whose coordinates are shares of the box. The row holds the curve itself, so it
//!   draws the same at every size and costs the model one row.
//! * **What is dropped** (M-STENCIL): colours, alphas, dashes, widths and the rest of the stencil's own style, and `text`, `image` and `include-shape`, counted once a shape
//!   (`drawio_stencil_style_dropped`); a section takes the shape's own fill and line.
//!
//! **Choices where the specification is silent** (the report names them): a `roundrect` has its corners as arcs, not the shape's `Rounding`, which would round every other figure
//! of the stencil too; `arcsize` is a percent of the shorter side, 15 when 0 or missing; the corner is at most half of it; commands of a `path` before its first `move` draw nothing,
//! as a path of SVG with no `M` draws nothing; a number that is none is 0 (as a missing attribute is); a point is held within 1,000 sizes of the stencil; an arc of more than three
//! quarters of an ellipse is two rows, so that the three points of each are apart; an arc whose axes are more than 1,000 to 1 is two lines.

use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::inflate::{self, InflateError};
use diacraft_container::xml::{El, ParseOptions, XmlError, XmlLimits, parse_with_options};
use diacraft_doc::{MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET};

use super::Builder;
use super::cost;
use super::outlines::{Coord, Ctx, Family, Free, FreeRow, Path, Pnt, Ratio, Scale};
use super::points::{Base, Cp, MOST_POINTS};
use crate::cells::Cell;
use crate::decode::{self, Fail, base64_forgiving, trim_js, xml_refusal};
use crate::error::DrawioError;
use crate::report::{Reading, Unit, page_case, warn};
use crate::style::keys::{def_ref, parse_decimal, stencil_payload};
use crate::style::{Direction, Key, Style};

/// The most rows an `arc` is drawn as: two pieces of two lines, when it goes more than three quarters of the way round and its axes are past [`MOST_RATIO`].
pub(crate) const ARC_ROWS: u32 = 4;

/// The most Geometry sections a stencil may make: what a sheet holds less a room for the shape's other sections.
pub(crate) const MAX_FIGURES: usize = MAX_SECTIONS_PER_SHEET - 64;

/// The most rows a stencil may make, over all its sections: what a section holds.
pub(crate) const MAX_STENCIL_ROWS: usize = MAX_ROWS_PER_SECTION;

/// What a command of a drawing holds, in bytes, near enough: the unit of [`MOST_KEPT`].
const COMMAND_BYTES: usize = 60;

/// The most that is kept of a page's stencils, in units of a command ([`COMMAND_BYTES`]): the commands and connection points of the drawings, one for each entry and the text each is
/// looked up by. Past it a stencil is decoded again.
const MOST_KEPT: usize = 2_000_000;

/// The most a point of a stencil lies outside its own size, in sizes: a drawing a thousand times its box is no drawing.
const MOST_OUT: f64 = 1_000.0;

/// The smallest and largest size of a stencil's `w` or `h`, in its own units.
pub(crate) const SIZE_RANGE: std::ops::RangeInclusive<f64> = 1.0e-6..=1.0e7;

/// The items of the XML tree of a stencil, for each element of its budget: elements, attributes and text.
const ITEMS_PER_ELEMENT: usize = 16;

/// The furthest the axes of an arc may be from one another (a `D` past 1,000 is unreliable).
const MOST_RATIO: f64 = 1_000.0;

/// The most the two directions of the box may lean together in an arc's ellipse for its axes to be the box's own.
const ALIGNED_CROSS: f64 = 1.0e-9;

/// The stand-in's name in `drawio_shape_approximated`.
const STAND_NAME: &str = "stencil";

/// A point in the stencil's own space, y down.
type P = (f64, f64);

/// One command of a `path`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Move(P),
    Line(P),
    Quad(P, P),
    Curve(P, P, P),
    Arc { rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: P },
    Close,
}

/// A figure of the stencil language.
#[derive(Debug, Clone, PartialEq)]
enum Figure {
    Path(Vec<Command>),
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Round { x: f64, y: f64, w: f64, h: f64, share: f64 },
    Ellipse { x: f64, y: f64, w: f64, h: f64 },
}

impl Figure {
    /// The most rows the figure can make.
    fn rows(&self) -> usize {
        match self {
            Figure::Path(commands) => commands.iter().fold(0usize, |n, c| {
                n.saturating_add(match c {
                    Command::Arc { .. } => ARC_ROWS as usize,
                    Command::Move(_) | Command::Line(_) | Command::Quad(..) | Command::Curve(..) | Command::Close => 1,
                })
            }),
            Figure::Rect { .. } => 5,
            Figure::Round { .. } => 9,
            Figure::Ellipse { .. } => 1,
        }
    }

    /// The rows the figure surely makes: no more than [`Figure::rows`], for the check of the model's budget before they are made.
    fn least_rows(&self) -> usize {
        let Figure::Path(commands) = self else { return self.rows() };
        // The pen and the start of the subpath, as `path_rows` keeps them: before the first `move` nothing is drawn.
        let mut pen: Option<(P, P)> = None;
        commands.iter().fold(0usize, |n, command| {
            if let Command::Move(p) = *command {
                pen = Some((p, p));
                return n.saturating_add(1);
            }
            let Some((at, start)) = pen else { return n };
            let (to, rows) = match *command {
                Command::Move(p) | Command::Line(p) | Command::Quad(_, p) | Command::Curve(_, _, p) => (p, 1),
                // An arc to where the pen is draws nothing; any other is one row at least.
                Command::Arc { to, .. } => (to, usize::from(to != at)),
                Command::Close => (start, 1),
            };
            pen = Some((to, start));
            n.saturating_add(rows)
        })
    }

    /// The commands the figure holds, for what is kept of a page.
    fn held(&self) -> usize {
        match self {
            Figure::Path(commands) => commands.len().saturating_add(1),
            _ => 1,
        }
    }
}

/// A figure and how it is painted.
#[derive(Debug, Clone, PartialEq)]
struct Painted {
    fill: bool,
    line: bool,
    figure: Figure,
}

/// A stencil as it was read.
#[derive(Debug, PartialEq)]
struct Drawing {
    w: f64,
    h: f64,
    /// `aspect="fixed"`.
    fixed: bool,
    figures: Vec<Painted>,
    /// The `constraint`s of `connections`, as shares of the box from its top-left corner.
    connections: Vec<Cp>,
    /// Something of the stencil's own style, or a `text`, `image` or `include-shape`, was left out.
    dropped: bool,
    /// What building the drawing for a cell walks: its commands and the rows they can make, charged to the read's work for each cell that draws it.
    cost: u64,
}

/// What a stencil's text gave.
#[derive(Debug)]
enum Decoded {
    Read(Drawing),
    /// A step failed: draw.io draws the default shape.
    Broken,
    /// Past the budget.
    TooLarge,
}

/// The stencils of the page being built.
#[derive(Default)]
pub(super) struct Stencils {
    /// The `def`s of the page that are stencils, by their number, as their text between `stencil(` and the end.
    defs: HashMap<usize, Arc<str>>,
    /// What each inline text gave.
    texts: HashMap<Box<str>, Arc<Decoded>>,
    /// What each `def` gave.
    by_def: HashMap<usize, Arc<Decoded>>,
    /// What the entries above hold, in the units of [`MOST_KEPT`].
    kept: usize,
}

impl Stencils {
    /// Begins a page: nothing of the page before is kept.
    pub(super) fn new_page(&mut self, defs: &[String]) {
        *self = Stencils::default();
        for (n, def) in defs.iter().enumerate() {
            if let Some(payload) = stencil_payload(def) {
                self.defs.insert(n, Arc::from(payload));
            }
        }
    }

    fn keep(&mut self, key: Known<'_>, made: &Arc<Decoded>) {
        let drawn = match made.as_ref() {
            Decoded::Read(d) => d.figures.iter().fold(d.connections.len(), |n, f| n.saturating_add(f.figure.held())),
            Decoded::Broken | Decoded::TooLarge => 0,
        };
        // An entry holds a place of its own, and a text it is looked up by is copied.
        let key_bytes = match key {
            Known::Text(text) => text.len(),
            Known::Def(_) => 0,
        };
        let size = drawn.saturating_add(1).saturating_add(key_bytes.div_ceil(COMMAND_BYTES));
        if self.kept.saturating_add(size) > MOST_KEPT {
            return;
        }
        self.kept = self.kept.saturating_add(size);
        match key {
            Known::Text(text) => {
                self.texts.insert(Box::from(text), made.clone());
            }
            Known::Def(n) => {
                self.by_def.insert(n, made.clone());
            }
        }
    }
}

/// What a stencil is known by.
enum Known<'a> {
    Text(&'a str),
    Def(usize),
}

/// The `n` of a `shape=def(n)` that names a stencil of the page.
fn def_stencil(b: &Builder, style: &Style) -> Option<usize> {
    def_ref(style.text(Key::Shape)?).filter(|n| b.stencils.defs.contains_key(n))
}

/// The family of the shape of `style`: the table's, and the stencil of a `shape=def(n)` that names one (S-R3).
pub(super) fn family(b: &Builder, style: &Style) -> Family {
    let family = Family::of(style.text(Key::Shape));
    if family == Family::Stand && def_stencil(b, style).is_some() { Family::Stencil } else { family }
}

/// What the stencil of `style` gave, decoding it if the page has not; `None` for a style that is no stencil.
fn find(b: &mut Builder, reading: &mut Reading<'_>, style: &Style) -> Result<Option<Arc<Decoded>>, DrawioError> {
    let Some(shape) = style.text(Key::Shape) else { return Ok(None) };
    if let Some(payload) = stencil_payload(shape) {
        // The text is hashed to be looked up.
        reading.charge(Unit::StyleBytes, u64::try_from(payload.len()).unwrap_or(u64::MAX))?;
        if let Some(found) = b.stencils.texts.get(payload) {
            return Ok(Some(found.clone()));
        }
        let made = Arc::new(read(reading, payload)?);
        b.stencils.keep(Known::Text(payload), &made);
        return Ok(Some(made));
    }
    let Some(n) = def_stencil(b, style) else { return Ok(None) };
    if let Some(found) = b.stencils.by_def.get(&n) {
        return Ok(Some(found.clone()));
    }
    let Some(payload) = b.stencils.defs.get(&n).cloned() else { return Ok(None) };
    let made = Arc::new(read(reading, &payload)?);
    b.stencils.keep(Known::Def(n), &made);
    Ok(Some(made))
}

/// The paths the stencil of a cell draws, or `None` when it is the stand-in; either way what it lost is counted, once for the shape.
pub(super) fn outline(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    cell: &Cell,
    ctx: &Ctx<'_>,
    flip: (bool, bool),
) -> Result<Option<Vec<Path>>, DrawioError> {
    let Some(found) = find(b, reading, ctx.style)? else { return Ok(None) };
    let label = &b.label;
    match found.as_ref() {
        Decoded::Read(drawing) => {
            reading.charge(Unit::ModelItems, drawing.cost)?;
            // The model's budget is checked before the rows are made, not after the shape holds them.
            let rows = drawing.figures.iter().fold(0usize, |n, f| n.saturating_add(f.figure.least_rows()));
            if !b.tally.fits(rows.saturating_mul(cost::OUTLINE_ROW_BYTES)) {
                return Err(DrawioError::too_much_memory(b.tally.max()));
            }
            if drawing.dropped {
                reading.note_lazy(warn::STENCIL_STYLE_DROPPED, || page_case(label, &cell.id));
            }
            Ok(Some(paths(drawing, ctx, flip)))
        }
        Decoded::Broken => {
            b.approx.add(STAND_NAME);
            Ok(None)
        }
        Decoded::TooLarge => {
            reading.note_lazy(warn::STENCIL_TOO_LARGE, || page_case(label, &cell.id));
            Ok(None)
        }
    }
}

/// The connection points of the shape of `style`: its own rows ([`Base::of`]), and when those are the standard four, the stencil's `connections` in their place.
pub(super) fn base(b: &mut Builder, reading: &mut Reading<'_>, style: &Style, connectable: Option<bool>) -> Result<Base, DrawioError> {
    let base = Base::of(style, connectable);
    if base != Base::Standard || family(b, style) != Family::Stencil {
        return Ok(base);
    }
    match find(b, reading, style)?.as_deref() {
        Some(Decoded::Read(drawing)) if !drawing.connections.is_empty() => Ok(Base::List(drawing.connections.clone())),
        _ => Ok(base),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------ decoding

/// The text of a stencil decoded and parsed (S-R14 to S-R16).
fn read(reading: &mut Reading<'_>, payload: &str) -> Result<Decoded, DrawioError> {
    let trimmed = trim_js(payload);
    reading.charge(Unit::Base64Chars, trimmed.len() as u64)?;
    let bytes = match base64_forgiving(trimmed) {
        Ok(bytes) => bytes,
        Err(decode::StepError::Invalid) => return Ok(Decoded::Broken),
        Err(decode::StepError::OutOfMemory) => return Err(DrawioError::out_of_memory()),
    };
    let cap = u64::try_from(reading.limits.max_stencil_bytes).unwrap_or(u64::MAX).saturating_mul(3);
    // No ratio: the cap is small, and every byte made is charged to the read's work.
    let held = inflate::Limits { max_out: cap, ratio: None };
    let mut work = Work::default();
    let first = inflate::raw(&bytes, &held, &mut work);
    let zlib = matches!(first, Err(InflateError::Damaged)) && bytes.first().zip(bytes.get(1)).is_some_and(|(a, c)| inflate::zlib_header(*a, *c));
    let result = if zlib { inflate::zlib(&bytes, &held, &mut work) } else { first };
    drop(bytes);
    reading.charge(Unit::Inflated, work.inflated)?;
    let inflated = match result {
        Ok(inflated) => inflated,
        Err(InflateError::TooLarge { .. } | InflateError::Ratio) => return Ok(Decoded::TooLarge),
        Err(InflateError::Damaged) => return Ok(Decoded::Broken),
        Err(InflateError::OutOfMemory) => return Err(DrawioError::out_of_memory()),
    };
    let text = match decode::decode_inflated(&inflated, reading) {
        Ok(stage) => stage.text,
        Err(Fail::Refused(e)) => return Err(e),
        Err(Fail::Undecodable { .. }) => return Ok(Decoded::Broken),
    };
    drop(inflated);
    if text.len() > reading.limits.max_stencil_bytes {
        return Ok(Decoded::TooLarge);
    }
    parse(reading, &text)
}

/// The XML of a stencil read.
fn parse(reading: &mut Reading<'_>, text: &str) -> Result<Decoded, DrawioError> {
    let limits = reading.limits;
    reading.charge(Unit::XmlBytes, text.len() as u64)?;
    let xml = XmlLimits {
        max_depth: limits.max_xml_depth,
        max_nodes: limits.max_stencil_elements.saturating_mul(ITEMS_PER_ELEMENT),
        max_attr_bytes: limits.max_stencil_bytes,
    };
    let mut work = Work::default();
    let parsed = parse_with_options(text.as_bytes(), &xml, ParseOptions::default(), &mut work);
    reading.charge(Unit::XmlEvents, work.xml_events)?;
    let root = match parsed {
        Ok(root) => root,
        Err(e @ XmlError::EntityRefused { .. }) => return Err(xml_refusal(&e)),
        Err(XmlError::TooManyNodes { .. } | XmlError::AttributeTooLarge { .. }) => return Ok(Decoded::TooLarge),
        Err(XmlError::Malformed { .. } | XmlError::TooDeep { .. }) => return Ok(Decoded::Broken),
    };
    if root.name != "shape" {
        return Ok(Decoded::Broken);
    }
    // The elements of the tree, one pass.
    let mut elements = 0usize;
    let mut stack: Vec<&El> = vec![&root];
    while let Some(el) = stack.pop() {
        elements = elements.saturating_add(1);
        if elements > limits.max_stencil_elements {
            return Ok(Decoded::TooLarge);
        }
        stack.extend(el.elements());
    }
    reading.charge(Unit::TreeNodes, u64::try_from(elements).unwrap_or(u64::MAX))?;
    Ok(read_shape(&root))
}

/// The number of an attribute, or `None` when it is missing or no finite decimal.
fn number(el: &El, name: &str) -> Option<f64> {
    el.attr(name).and_then(parse_decimal).filter(|n| n.is_finite())
}

/// A size of the root: `default` when missing, `None` when it is no size.
fn size(el: &El, name: &str) -> Option<f64> {
    let n = match el.attr(name) {
        None => 100.0,
        Some(text) => parse_decimal(text)?,
    };
    SIZE_RANGE.contains(&n).then_some(n)
}

/// What reads the figures of `background` and `foreground`, with the paints that follow them.
#[derive(Default)]
struct Machine {
    w: f64,
    h: f64,
    figures: Vec<Painted>,
    /// The figure no paint has taken yet, and whether it is `background`'s.
    waiting: Option<(Figure, bool)>,
    /// Whether the last figure is in `figures` already, for a second paint of it.
    painted: bool,
    dropped: bool,
    rows: usize,
    too_large: bool,
}

impl Machine {
    /// A coordinate held within [`MOST_OUT`] sizes of the stencil.
    fn x(&self, v: Option<f64>) -> f64 {
        v.unwrap_or(0.0).clamp(-MOST_OUT * self.w, MOST_OUT * self.w)
    }

    fn y(&self, v: Option<f64>) -> f64 {
        v.unwrap_or(0.0).clamp(-MOST_OUT * self.h, MOST_OUT * self.h)
    }

    fn at(&self, el: &El, x: &str, y: &str) -> P {
        (self.x(number(el, x)), self.y(number(el, y)))
    }

    fn command(&self, el: &El) -> Option<Command> {
        match el.name.as_str() {
            "move" => Some(Command::Move(self.at(el, "x", "y"))),
            "line" => Some(Command::Line(self.at(el, "x", "y"))),
            "quad" => Some(Command::Quad(self.at(el, "x1", "y1"), self.at(el, "x2", "y2"))),
            "curve" => Some(Command::Curve(self.at(el, "x1", "y1"), self.at(el, "x2", "y2"), self.at(el, "x3", "y3"))),
            "arc" => {
                let most = MOST_OUT * self.w.max(self.h);
                let radius = |name: &str| number(el, name).unwrap_or(0.0).abs().min(most);
                let flag = |name: &str| number(el, name).is_some_and(|n| n != 0.0);
                Some(Command::Arc {
                    rx: radius("rx"),
                    ry: radius("ry"),
                    rotation: number(el, "x-axis-rotation").unwrap_or(0.0) % 360.0,
                    large: flag("large-arc-flag"),
                    sweep: flag("sweep-flag"),
                    to: self.at(el, "x", "y"),
                })
            }
            "close" => Some(Command::Close),
            _ => None,
        }
    }

    fn figure(&self, el: &El) -> Option<Figure> {
        let rect = || {
            let (x, y) = self.at(el, "x", "y");
            let (w, h) = (self.x(number(el, "w")), self.y(number(el, "h")));
            (x, y, w, h)
        };
        match el.name.as_str() {
            "path" => Some(Figure::Path(el.elements().filter_map(|c| self.command(c)).collect())),
            "rect" => {
                let (x, y, w, h) = rect();
                Some(Figure::Rect { x, y, w, h })
            }
            "roundrect" => {
                let (x, y, w, h) = rect();
                // draw.io takes 15% for an `arcsize` of 0 or none.
                let percent = number(el, "arcsize").filter(|n| *n != 0.0).unwrap_or(15.0);
                Some(Figure::Round { x, y, w, h, share: (percent / 100.0).clamp(0.0, 0.5) })
            }
            "ellipse" => {
                let (x, y, w, h) = rect();
                Some(Figure::Ellipse { x, y, w, h })
            }
            _ => None,
        }
    }

    /// Puts a figure among those painted, if the model has room for it.
    fn push(&mut self, figure: Figure, fill: bool, line: bool) {
        self.rows = self.rows.saturating_add(figure.rows());
        if self.figures.len() >= MAX_FIGURES || self.rows > MAX_STENCIL_ROWS {
            self.too_large = true;
            return;
        }
        self.figures.push(Painted { fill, line, figure });
    }

    /// One element of `background` or `foreground`.
    fn element(&mut self, el: &El, background: bool) {
        match el.name.as_str() {
            "path" | "rect" | "roundrect" | "ellipse" => {
                // A figure of `background` that `foreground` replaces before a paint is drawn with `fillstroke` (M-STENCIL).
                if let Some((figure, true)) = self.waiting.take()
                    && !background
                {
                    self.push(figure, true, true);
                }
                self.waiting = self.figure(el).map(|f| (f, background));
                self.painted = false;
            }
            paint @ ("fill" | "stroke" | "fillstroke") => {
                let (fill, line) = (paint != "stroke", paint != "fill");
                if let Some((figure, _)) = self.waiting.take() {
                    self.push(figure, fill, line);
                    self.painted = true;
                } else if self.painted
                    && let Some(last) = self.figures.last_mut()
                {
                    last.fill |= fill;
                    last.line |= line;
                }
            }
            "strokecolor" | "fillcolor" | "fontcolor" | "alpha" | "fillalpha" | "strokealpha" | "strokewidth" | "dashed" | "dashpattern"
            | "linejoin" | "linecap" | "miterlimit" | "fontsize" | "fontstyle" | "fontfamily" | "text" | "image" | "include-shape" => {
                self.dropped = true;
            }
            _ => {}
        }
    }
}

/// The drawing of a `shape` element; `Broken` with no size, `TooLarge` when it would pass what a sheet holds.
fn read_shape(root: &El) -> Decoded {
    let (Some(w), Some(h)) = (size(root, "w"), size(root, "h")) else { return Decoded::Broken };
    let mut machine = Machine { w, h, ..Machine::default() };
    // A `strokewidth` of the root that is not the cell's own width, nor once it, is dropped too.
    if let Some(width) = root.attr("strokewidth")
        && width != "inherit"
        && parse_decimal(width) != Some(1.0)
    {
        machine.dropped = true;
    }
    for (name, background) in [("background", true), ("foreground", false)] {
        for part in root.elements().filter(|e| e.name == name) {
            for el in part.elements() {
                machine.element(el, background);
                if machine.too_large {
                    return Decoded::TooLarge;
                }
            }
        }
    }
    if let Some((figure, true)) = machine.waiting.take() {
        machine.push(figure, true, true);
    }
    if machine.too_large {
        return Decoded::TooLarge;
    }
    let mut connections = Vec::new();
    for constraint in root.elements().filter(|e| e.name == "connections").flat_map(El::elements).filter(|e| e.name == "constraint") {
        if connections.len() >= MOST_POINTS {
            break;
        }
        let (x, y) = (number(constraint, "x").unwrap_or(0.0), number(constraint, "y").unwrap_or(0.0));
        if x.abs() <= MOST_OUT && y.abs() <= MOST_OUT {
            connections.push(Cp { x, y, dx: 0.0, dy: 0.0 });
        }
    }
    let cost = machine.figures.iter().fold(0usize, |n, f| n.saturating_add(f.figure.held()).saturating_add(f.figure.rows()));
    Decoded::Read(Drawing {
        w,
        h,
        fixed: root.attr("aspect") == Some("fixed"),
        figures: machine.figures,
        connections,
        dropped: machine.dropped,
        cost: u64::try_from(cost).unwrap_or(u64::MAX),
    })
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------ building

/// A place in the box the stencil is built in (swapped for a quarter turn), as shares of it and multiples of the section's scale from its top-left corner, y down.
#[derive(Debug, Clone, Copy)]
struct At {
    ku: f64,
    uu: f64,
    kv: f64,
    uv: f64,
}

/// How a stencil's space goes into the box of a shape.
struct Space {
    w: f64,
    h: f64,
    fixed: bool,
    /// The box the stencil is built in, in px.
    frame: (f64, f64),
    direction: Direction,
    flip: (bool, bool),
}

impl Space {
    fn new(drawing: &Drawing, ctx: &Ctx<'_>, flip: (bool, bool)) -> Space {
        let frame = if ctx.quarter() { (ctx.h, ctx.w) } else { (ctx.w, ctx.h) };
        Space { w: drawing.w, h: drawing.h, fixed: drawing.fixed, frame, direction: ctx.direction, flip }
    }

    /// The place of the stencil's point `p`.
    fn at(&self, p: P) -> At {
        if self.fixed {
            At { ku: 0.5, uu: p.0 - self.w / 2.0, kv: 0.5, uv: p.1 - self.h / 2.0 }
        } else {
            At { ku: p.0 / self.w, uu: 0.0, kv: p.1 / self.h, uv: 0.0 }
        }
    }

    /// The scale `MIN(Width*a, Height*b)` given as shares `x` of the built frame's width and `y` of its height, which are the box's height and width after a quarter turn.
    fn scale(&self, x: f64, y: f64) -> Scale {
        match self.direction {
            Direction::South | Direction::North => Scale { w: y, h: x },
            Direction::East | Direction::West => Scale { w: x, h: y },
        }
    }

    /// The scale of a fixed stencil: the smaller of the two ratios.
    fn fixed_scale(&self) -> Scale {
        if self.fixed { self.scale(1.0 / self.w, 1.0 / self.h) } else { Scale::NONE }
    }

    /// A place of the built frame as a point of the model, turned and mirrored, y up.
    fn point(&self, a: At) -> Pnt {
        let (mut x, mut y) = match self.direction {
            Direction::East => ((a.ku, a.uu), (a.kv, a.uv)),
            Direction::South => ((1.0 - a.kv, -a.uv), (a.ku, a.uu)),
            Direction::West => ((1.0 - a.ku, -a.uu), (1.0 - a.kv, -a.uv)),
            Direction::North => ((a.kv, a.uv), (1.0 - a.ku, -a.uu)),
        };
        if self.flip.0 {
            x = (1.0 - x.0, -x.1);
        }
        if self.flip.1 {
            y = (1.0 - y.0, -y.1);
        }
        Pnt { x: Coord { k: x.0, u: x.1 }, y: Coord { k: 1.0 - y.0, u: -y.1 } }
    }

    fn map(&self, p: P) -> Pnt {
        self.point(self.at(p))
    }

    /// A direction `d` of the stencil's space as a direction of the model, in px, y up.
    fn vector(&self, d: P) -> P {
        let (sx, sy) = if self.fixed {
            let s = (self.frame.0 / self.w).min(self.frame.1 / self.h);
            (s, s)
        } else {
            (self.frame.0 / self.w, self.frame.1 / self.h)
        };
        let (u, v) = (d.0 * sx, d.1 * sy);
        let (mut x, mut y) = match self.direction {
            Direction::East => (u, v),
            Direction::South => (-v, u),
            Direction::West => (-u, -v),
            Direction::North => (v, -u),
        };
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        (x, -y)
    }

    /// The box's size in px, as the model has it: width and height.
    fn box_size(&self) -> (f64, f64) {
        match self.direction {
            Direction::South | Direction::North => (self.frame.1, self.frame.0),
            Direction::East | Direction::West => self.frame,
        }
    }
}

/// An ellipse about `centre` with half-axes `rx` and `ry`, turned by `phi`: the point at the angle `t`.
#[derive(Debug, Clone, Copy)]
struct ArcOf {
    centre: P,
    rx: f64,
    ry: f64,
    phi: f64,
    start: f64,
    sweep: f64,
}

impl ArcOf {
    fn at(&self, t: f64) -> P {
        let ((cos_p, sin_p), (cos_t, sin_t)) = ((self.phi.cos(), self.phi.sin()), (t.cos(), t.sin()));
        (self.centre.0 + self.rx * cos_p * cos_t - self.ry * sin_p * sin_t, self.centre.1 + self.rx * sin_p * cos_t + self.ry * cos_p * sin_t)
    }
}

/// What an `arc` command is.
enum ArcForm {
    /// The ends are the same place: nothing is drawn (SVG).
    Nothing,
    /// A radius of 0, or numbers that make none: a line (SVG).
    Line,
    Ellipse(ArcOf),
}

/// SVG's endpoint form of an arc as a centre and angles (SVG 2, the implementation notes of arcs), the radii scaled up when too small to reach. No division is by zero: the radii are
/// above 0 and the ends differ before any is made.
fn arc_form(from: P, rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: P) -> ArcForm {
    if from == to {
        return ArcForm::Nothing;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    // A radius that is 0 or no number.
    if rx.is_nan() || ry.is_nan() || rx <= 0.0 || ry <= 0.0 {
        return ArcForm::Line;
    }
    let phi = rotation.to_radians();
    let (cos, sin) = (phi.cos(), phi.sin());
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let reach = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    if reach > 1.0 {
        let grow = reach.sqrt();
        rx *= grow;
        ry *= grow;
    }
    let below = (rx * y1).powi(2) + (ry * x1).powi(2);
    if below.is_nan() || below <= 0.0 {
        return ArcForm::Line;
    }
    let above = (rx * ry).powi(2) - below;
    let mut factor = (above / below).max(0.0).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let (cx1, cy1) = (factor * rx * y1 / ry, -factor * ry * x1 / rx);
    let centre = (cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.0, sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.0);
    let angle = |x: f64, y: f64| y.atan2(x);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut turn = end - start;
    if sweep && turn < 0.0 {
        turn += TAU;
    } else if !sweep && turn > 0.0 {
        turn -= TAU;
    }
    let arc = ArcOf { centre, rx, ry, phi, start, sweep: turn };
    let finite = [centre.0, centre.1, rx, ry, start, turn].iter().all(|v| v.is_finite());
    if finite { ArcForm::Ellipse(arc) } else { ArcForm::Line }
}

/// The angle (`C`) and the ratio (`D`) of the ellipse that the arc is after the box has stretched and turned it: the principal axes of the image of its two half-axes (conjugate
/// diameters), the one nearest to x the first; and how the ratio, and the angle too, follow the box. `None` when it is too flat to be an arc.
fn axes(space: &Space, arc: &ArcOf) -> Option<(f64, Ratio)> {
    let (cos, sin) = (arc.phi.cos(), arc.phi.sin());
    let f = space.vector((arc.rx * cos, arc.rx * sin));
    let g = space.vector((-arc.ry * sin, arc.ry * cos));
    let dot = f.0 * g.0 + f.1 * g.1;
    let diff = (f.0 * f.0 + f.1 * f.1) - (g.0 * g.0 + g.1 * g.1);
    let t = 0.5 * (2.0 * dot).atan2(diff);
    let (c, s) = (t.cos(), t.sin());
    let mut first = (f.0 * c + g.0 * s, f.1 * c + g.1 * s);
    let mut second = (-f.0 * s + g.0 * c, -f.1 * s + g.1 * c);
    // An axis is the same turned a half: keep its angle in (-90, 90] degrees, then take the one nearer x as the first.
    let mut angle = first.1.atan2(first.0);
    if angle > FRAC_PI_2 {
        angle -= PI;
    } else if angle <= -FRAC_PI_2 {
        angle += PI;
    }
    if angle.abs() > FRAC_PI_4 {
        angle -= FRAC_PI_2.copysign(angle);
        std::mem::swap(&mut first, &mut second);
    }
    let (a, b) = (first.0.hypot(first.1), second.0.hypot(second.1));
    let d = a / b;
    if !(1.0 / MOST_RATIO..=MOST_RATIO).contains(&d) || !angle.is_finite() {
        return None;
    }
    let angle = if angle.abs() < 1.0e-9 { 0.0 } else { angle };
    let (width, height) = space.box_size();
    // A stencil that keeps its ratio is scaled alike both ways: its ellipses keep their angle and ratio.
    if space.fixed || width <= 0.0 || height <= 0.0 {
        return Some((angle, Ratio::Constant(d)));
    }
    // One that stretches: the ellipse as shares of the box, whose matrix is [[xx, xy], [xy, yy]], which a resize scales by the width and the height.
    let (fx, fy, gx, gy) = (f.0 / width, f.1 / height, g.0 / width, g.1 / height);
    let (xx, xy, yy) = (fx * fx + gx * gx, fx * fy + gx * gy, fy * fy + gy * gy);
    let (cross, aspect) = (xy / (xx * yy).sqrt(), (xx / yy).sqrt());
    if !cross.is_finite() || !aspect.is_finite() {
        return Some((angle, Ratio::Constant(d)));
    }
    if cross.abs() <= ALIGNED_CROSS {
        // Its axes are the box's at every size: the half-axes stretch with the sides.
        let (xs, ys) = (xx.sqrt(), yy.sqrt());
        return Some((0.0, Ratio::Sides(xs, ys, xs * width / (ys * height))));
    }
    Some((angle, Ratio::Tilted { aspect, cross, major: d >= 1.0, ratio: d }))
}

/// The rows of an arc from the pen `from`, as one row or two, or the lines it is when it is no arc.
fn arc_rows(space: &Space, rows: &mut Vec<FreeRow>, from: P, command: (f64, f64, f64, bool, bool), to: P) {
    let (rx, ry, rotation, large, sweep) = command;
    let arc = match arc_form(from, rx, ry, rotation, large, sweep, to) {
        ArcForm::Nothing => return,
        ArcForm::Line => return rows.push(FreeRow::Line(space.map(to))),
        ArcForm::Ellipse(arc) => arc,
    };
    // More than three quarters of the way, the ends come near one another: two rows keep the three points of each apart.
    let pieces: u32 = if arc.sweep.abs() > 1.5 * PI { 2 } else { 1 };
    let step = arc.sweep / f64::from(pieces);
    let limit = |p: P| (p.0.clamp(-MOST_OUT * space.w, MOST_OUT * space.w), p.1.clamp(-MOST_OUT * space.h, MOST_OUT * space.h));
    let flat = axes(space, &arc);
    for n in 1..=pieces {
        let begin = arc.start + step * f64::from(n - 1);
        let end = if n == pieces { to } else { limit(arc.at(arc.start + step * f64::from(n))) };
        let via = limit(arc.at(begin + step / 2.0));
        match flat {
            Some((angle, ratio)) => rows.push(FreeRow::Arc { to: space.map(end), via: space.map(via), angle, ratio }),
            None => {
                rows.push(FreeRow::Line(space.map(via)));
                rows.push(FreeRow::Line(space.map(end)));
            }
        }
    }
}

/// The rows of a `path`.
fn path_rows(space: &Space, commands: &[Command]) -> Vec<FreeRow> {
    let mut rows = Vec::new();
    // The pen and the start of the subpath; `None` until a `move`, before which nothing draws.
    let mut pen: Option<(P, P)> = None;
    for command in commands {
        if let Command::Move(p) = *command {
            rows.push(FreeRow::Move(space.map(p)));
            pen = Some((p, p));
            continue;
        }
        let Some((at, start)) = pen else { continue };
        let to = match *command {
            Command::Move(p) => p,
            Command::Line(p) => {
                rows.push(FreeRow::Line(space.map(p)));
                p
            }
            Command::Quad(c, p) => {
                rows.push(FreeRow::Quad { c: space.map(c), to: space.map(p) });
                p
            }
            Command::Curve(c1, c2, p) => {
                rows.push(FreeRow::Cubic { c1: space.map(c1), c2: space.map(c2), to: space.map(p) });
                p
            }
            Command::Arc { rx, ry, rotation, large, sweep, to } => {
                arc_rows(space, &mut rows, at, (rx, ry, rotation, large, sweep), to);
                to
            }
            Command::Close => {
                rows.push(FreeRow::Line(space.map(start)));
                start
            }
        };
        pen = Some((to, start));
    }
    rows
}

/// The rows of a rectangle, from its top-left corner and clockwise on the page.
fn rect_rows(space: &Space, x: f64, y: f64, w: f64, h: f64) -> Vec<FreeRow> {
    let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)];
    corners.iter().enumerate().map(|(i, p)| if i == 0 { FreeRow::Move(space.map(*p)) } else { FreeRow::Line(space.map(*p)) }).collect()
}

/// The rows of a rounded rectangle, with the section's scale: four sides and four arcs of a circle in px, whose radius is `share` of the shorter side of the rectangle as the box
/// stretches it.
fn round_rows(space: &Space, x: f64, y: f64, w: f64, h: f64, share: f64) -> (Vec<FreeRow>, Scale) {
    let (w, h) = (w.abs(), h.abs());
    // The unit the radius is counted in: for a stencil that stretches, the shorter side of the rectangle in the box; for a fixed one, the stencil's own scale.
    let (scale, radius) = if space.fixed { (space.fixed_scale(), share * w.min(h)) } else { (space.scale(w / space.w, h / space.h), share) };
    let at = |p: P, du: f64, dv: f64| {
        let a = space.at(p);
        space.point(At { uu: a.uu + du * radius, uv: a.uv + dv * radius, ..a })
    };
    let k = FRAC_1_SQRT_2;
    let (right, bottom) = (x + w, y + h);
    let arc = |to: Pnt, via: Pnt| FreeRow::Arc { to, via, angle: 0.0, ratio: Ratio::Constant(1.0) };
    let rows = vec![
        FreeRow::Move(at((x, y), 1.0, 0.0)),
        FreeRow::Line(at((right, y), -1.0, 0.0)),
        arc(at((right, y), 0.0, 1.0), at((right, y), k - 1.0, 1.0 - k)),
        FreeRow::Line(at((right, bottom), 0.0, -1.0)),
        arc(at((right, bottom), -1.0, 0.0), at((right, bottom), k - 1.0, k - 1.0)),
        FreeRow::Line(at((x, bottom), 1.0, 0.0)),
        arc(at((x, bottom), 0.0, -1.0), at((x, bottom), 1.0 - k, k - 1.0)),
        FreeRow::Line(at((x, y), 0.0, 1.0)),
        arc(at((x, y), 1.0, 0.0), at((x, y), 1.0 - k, 1.0 - k)),
    ];
    (rows, scale)
}

/// The sections of a drawing in the box of a shape.
fn paths(drawing: &Drawing, ctx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let space = Space::new(drawing, ctx, flip);
    let mut out = Vec::with_capacity(drawing.figures.len());
    for painted in &drawing.figures {
        let (rows, scale) = match &painted.figure {
            Figure::Path(commands) => (path_rows(&space, commands), space.fixed_scale()),
            Figure::Rect { x, y, w, h } => (rect_rows(&space, *x, *y, *w, *h), space.fixed_scale()),
            Figure::Round { x, y, w, h, share } => round_rows(&space, *x, *y, *w, *h, *share),
            Figure::Ellipse { x, y, w, h } => {
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                let row = FreeRow::Ellipse { centre: space.map((cx, cy)), a: space.map((x + w, cy)), b: space.map((cx, *y)) };
                (vec![row], space.fixed_scale())
            }
        };
        if !rows.is_empty() {
            out.push(Path::free(painted.fill, painted.line, Free { scale, rows }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use diacraft_doc::Document;

    use super::*;
    use crate::Limits;
    use crate::cells::{Link, Role};
    use crate::geom::Pt;
    use crate::style::CellKind;

    /// A drawing of the figures, with no more.
    fn drawing(figures: Vec<Painted>) -> Drawing {
        Drawing { w: 10.0, h: 10.0, fixed: false, figures, connections: Vec::new(), dropped: false, cost: 20_000 }
    }

    /// A shape of no box and no text, for the words of a warning.
    fn shape_cell() -> Cell {
        Cell {
            id: "2".to_owned(),
            renamed: false,
            parent: None,
            role: Role::Shape,
            depth: 2,
            vertex: true,
            edge: false,
            connectable: None,
            collapsed: false,
            visible: true,
            label: None,
            style: String::new(),
            source: Link::None,
            target: Link::None,
            user: None,
            geometry: None,
            frame: Pt { x: 0.0, y: 0.0 },
            rect: None,
        }
    }

    #[test]
    fn the_rows_of_a_stencil_are_held_against_the_models_budget_before_they_are_made() {
        let limits = Limits { max_model_bytes: 64 << 10, ..Limits::default() };
        let mut b = Builder::new(&mut Document::empty(), &limits);
        let mut reading = Reading::new(&limits);
        let commands = std::iter::once(Command::Move((0.0, 0.0))).chain(std::iter::repeat_n(Command::Line((1.0, 1.0)), 10_000)).collect();
        let lines = Painted { fill: false, line: true, figure: Figure::Path(commands) };
        b.stencils.texts.insert(Box::from("k"), Arc::new(Decoded::Read(drawing(vec![lines]))));
        let style = b.styles.resolve(Some("shape=stencil(k)"), CellKind::Shape, &mut reading).unwrap();
        let ctx = Ctx { style: &style, w: 100.0, h: 100.0, direction: Direction::East, body_filled: false };
        let made = outline(&mut b, &mut reading, &shape_cell(), &ctx, (false, false));
        assert_eq!(made.map(|paths| paths.map(|p| p.len())).unwrap_err().class, "out_of_memory");
    }

    #[test]
    fn the_rows_surely_made_are_counted_as_the_path_makes_them() {
        let arc = |to| Command::Arc { rx: 5.0, ry: 5.0, rotation: 0.0, large: false, sweep: true, to };
        let commands = vec![
            Command::Line((9.0, 9.0)),
            Command::Move((0.0, 0.0)),
            Command::Line((5.0, 0.0)),
            arc((5.0, 0.0)),
            arc((9.0, 4.0)),
            Command::Quad((1.0, 1.0), (2.0, 2.0)),
            Command::Close,
            arc((0.0, 0.0)),
        ];
        let space = Space { w: 10.0, h: 10.0, fixed: false, frame: (100.0, 100.0), direction: Direction::East, flip: (false, false) };
        let made = path_rows(&space, &commands).len();
        assert_eq!(Figure::Path(commands).least_rows(), made);
    }

    #[test]
    fn an_arc_is_found_for_every_finite_input_without_a_division_by_zero() {
        let numbers = [0.0, 1.0, -1.0, 1.0e-300, 1.0e7, -1.0e7, 5.0];
        for &rx in &numbers {
            for &ry in &numbers {
                for &x in &numbers {
                    for &y in &numbers {
                        match arc_form((0.0, 0.0), rx, ry, 30.0, true, false, (x, y)) {
                            ArcForm::Ellipse(a) => {
                                assert!([a.centre.0, a.centre.1, a.rx, a.ry, a.start, a.sweep].iter().all(|v| v.is_finite()), "{a:?}");
                            }
                            ArcForm::Nothing => assert_eq!((x, y), (0.0, 0.0)),
                            ArcForm::Line => {}
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_figure_is_counted_for_the_most_rows_its_arcs_can_make() {
        // A large arc whose axes are past 1,000 to 1 is two pieces of two lines each.
        let arc = Command::Arc { rx: 5_000.0, ry: 1.0, rotation: 0.0, large: true, sweep: true, to: (0.001, 0.0) };
        let commands = vec![Command::Move((0.0, 0.0)), arc];
        let space = Space { w: 10.0, h: 10.0, fixed: false, frame: (100.0, 100.0), direction: Direction::East, flip: (false, false) };
        let made = path_rows(&space, &commands).len();
        assert_eq!(made, 5, "the move and four lines");
        let counted = Figure::Path(commands).rows();
        assert!(counted >= made, "{counted} rows counted, {made} made");
    }

    #[test]
    fn a_half_circle_goes_round_the_way_the_sweep_flag_says() {
        let ArcForm::Ellipse(arc) = arc_form((0.0, 0.0), 5.0, 5.0, 0.0, false, true, (10.0, 0.0)) else { panic!("an arc") };
        let mid = arc.at(arc.start + arc.sweep / 2.0);
        assert!((mid.0 - 5.0).abs() < 1e-9 && (mid.1 + 5.0).abs() < 1e-9, "{mid:?}: positive angle, y down, goes over the top");
        let end = arc.at(arc.start + arc.sweep);
        assert!((end.0 - 10.0).abs() < 1e-9 && end.1.abs() < 1e-9, "{end:?}");
    }

    #[test]
    fn what_is_kept_counts_every_entry_and_the_bytes_of_its_key() {
        let mut stencils = Stencils::default();
        let nothing = Arc::new(Decoded::Read(drawing(Vec::new())));
        stencils.keep(Known::Def(0), &nothing);
        assert!(stencils.kept >= 1, "an entry of no figure still holds a place");
        let before = stencils.kept;
        stencils.keep(Known::Text(&"k".repeat(6_000)), &nothing);
        assert!(stencils.kept >= before + 100, "the key is 100 commands of bytes: {} after {before}", stencils.kept);
    }

    #[test]
    fn a_drawing_past_what_is_kept_is_not_kept_and_a_page_begins_empty() {
        let mut stencils = Stencils::default();
        let big = Arc::new(Decoded::Read(Drawing {
            w: 1.0,
            h: 1.0,
            fixed: false,
            figures: Vec::new(),
            connections: vec![Cp { x: 0.0, y: 0.0, dx: 0.0, dy: 0.0 }; MOST_KEPT + 1],
            dropped: false,
            cost: 0,
        }));
        stencils.keep(Known::Text("x"), &big);
        assert!(stencils.texts.is_empty());
        stencils.keep(Known::Text("y"), &Arc::new(Decoded::Broken));
        assert_eq!(stencils.texts.len(), 1);
        stencils.new_page(&["image=data".to_owned(), "stencil(abc)".to_owned()]);
        assert!(stencils.texts.is_empty() && stencils.kept == 0);
        assert_eq!(stencils.defs.get(&1).map(AsRef::as_ref), Some("abc"));
        assert_eq!(stencils.defs.len(), 1);
    }
}

#[cfg(kani)]
mod kani_k7;
