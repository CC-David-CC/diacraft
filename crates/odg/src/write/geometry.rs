//! A shape's outline written back:
//! the `Geometry` sections of the model as the attribute that holds the outline in the file.
//!
//! * **`draw:points`** of a polygon or polyline: integers in the element's own view box, from the section's `RelMoveTo` and `RelLineTo` rows (a polygon's
//!   closing row left out). A point that does not fall on the integer grid of the view box within 1E-6 of its width is refused in words (scaling the view
//!   box by a power of ten, as the table says, is not written yet).
//! * **`svg:d`** of a path: the sections as `M`, `L`, `C`, `Q` and `Z`, in the element's own view box, which stays. A section that ends where it began
//!   closes with `Z`, so that the reader finds it closed again.
//! * **`draw:enhanced-path`** of a custom shape: the rows of tier 1 (a `MoveTo` and `LineTo` outline in the forms DiaCraft's basic shapes use, a
//!   lone `Ellipse` in the form of V50) as `M`, `L`, `Z` and `U`, in the 21600 view box, as give them. Any other row is refused in words:
//!   its form is tier 2, which the tier-2 writer writes.
//! * **`draw:enhanced-path` of a new custom shape** ([`new_outline`]): the sets of R30 (a section that is not filled, not stroked or not shown goes in a set with
//!   `F`, `S` or both), the polylines of the table (an `L` for each vertex of a `PolylineTo` row's `A` cell and one for its end) and its arcs and ellipses (`A` and `W` on the
//!   ellipse's box, `U`; a turned arc or ellipse as curves), splines, and a line with no end as what of it is on the page, for a shape the save adds. [`enhanced_path`] stays the writer of the
//!   outline of a shape of the file whose geometry was edited, which writes only what the reader gives back as the same rows.
//! * **`draw:modifiers`**: the values a handle drag changed, in their places.
//!
//! Every function gives the text or the words of why not; none guesses.

use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Row, Section, Sheet};
use diacraft_formula::Expr;
use diacraft_geom::kurbo::{Point, Rect, Size as CurveSize};
use diacraft_geom::{Bound, DrawStep, GeomRow, InfiniteLine, Nurbs, Polyline, build_row_draws, elliptical_arc};
use diacraft_sort::SharedSort as _;

use crate::read::Affine;
use crate::read::geometry::ViewBox;
use crate::read::names::Ns;

/// Whether the kept standard markup draws the flipped shape's own outline. The save check uses this when the reader's plain rectangle or ellipse
/// element record comes back as a custom shape. Read the actual path even when carried rows would give DiaCraft the original outline on reopening.
pub fn matches_flipped_outline(sheet: &Sheet, children: &diacraft_doc::Passthrough) -> bool {
    let Some((x, y)) = super::own::flips_of(sheet) else { return false };
    let (horizontal, vertical) = (x < 0.0, y < 0.0);
    if !horizontal && !vertical {
        return false;
    }
    let mut geometries = children.iter().filter_map(|p| match &p.node {
        diacraft_doc::RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" => Some(el),
        _ => None,
    });
    let Some(el) = geometries.next() else { return false };
    let attrs = &el.attrs;
    // Only the writer's ordinary mirrored path. An additional effect or child could change what it draws.
    let only_path_attrs = attrs.len() <= 6
        && attrs.iter().all(|(name, _)| {
            matches!(
                name,
                "svg:viewBox" | "draw:type" | "draw:enhanced-path" | "draw:mirror-horizontal" | "draw:mirror-vertical" | "draw:text-rotate-angle"
            )
        });
    if geometries.next().is_some()
        || !el.children.is_empty()
        || !only_path_attrs
        || attrs.get("svg:viewBox") != Some("0 0 21600 21600")
        || attrs.get("draw:type") != Some("non-primitive")
        || attrs.get("draw:mirror-horizontal") != horizontal.then_some("true")
        || attrs.get("draw:mirror-vertical") != vertical.then_some("true")
        || attrs.get("draw:text-rotate-angle") != vertical.then_some("180")
    {
        return false;
    }
    // The plain shapes in question have one section of at most five rows. Bound the path reconstruction to that case.
    let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    if sections.next().is_none_or(|s| s.rows.len() > 5) || sections.next().is_some() {
        return false;
    }
    new_outline(sheet).is_ok_and(|shape| attrs.get("draw:enhanced-path") == Some(shape.path.as_str()))
}

/// The `Geometry` sections of a sheet in the order of their `IX`.
fn geometry_sections(sheet: &Sheet) -> Vec<&Section> {
    let mut sections: Vec<&Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s).collect();
    sections.shared_sort_by_key(|s| s.ix);
    sections
}

fn number(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite())
}

/// A number as the shortest decimal of at most six places, with no exponent and no `-0`.
pub(crate) fn num(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    if r == 0.0 { "0".to_owned() } else { format!("{r}") }
}

/// A point of a `Rel` row, as a share of the frame.
fn share_point(row: &Row) -> Option<(f64, f64)> {
    Some((number(row, "X")?, number(row, "Y")?))
}

fn view_point(vb: &ViewBox, (x, y): (f64, f64)) -> (f64, f64) {
    (vb.left + x * vb.width, vb.top + (1.0 - y) * vb.height)
}

/// The most a coordinate or a modifier may be when it is written: the bound `points_text` always had (a row of `Width*1e300`
/// was written as `inf`).
const MOST: f64 = 1e15;

const WORDS_RANGE: &str = "a coordinate or a modifier too large to write (past 1e15, or not a number)";

/// Whether `v` is a number the writer writes: finite and within [`MOST`].
fn within(v: f64) -> bool {
    v.is_finite() && v.abs() <= MOST
}

const WORDS_FORM: &str = "an outline whose rows are not the plain lines and curves the reader reads from a file (a later version writes tier 2)";

/// The points of the one section of a polygon or polyline, in the view box `vb`, as the text of `draw:points`.
pub(crate) fn points_text(sheet: &Sheet, vb: &ViewBox, closed: bool) -> Result<String, &'static str> {
    let sections = geometry_sections(sheet);
    let [section] = sections.as_slice() else { return Err("a polygon or polyline whose outline is not one section") };
    let mut points: Vec<(f64, f64)> = Vec::new();
    for (i, row) in section.rows.iter().enumerate() {
        let wanted = if i == 0 { "RelMoveTo" } else { "RelLineTo" };
        if row.row_type.as_deref() != Some(wanted) {
            return Err(WORDS_FORM);
        }
        points.push(share_point(row).ok_or("an outline row that holds no number")?);
    }
    // A polygon's last row goes back to its first point, which `draw:points` leaves implicit.
    if closed && points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let mut text = String::new();
    for p in points {
        let (x, y) = view_point(vb, p);
        let (rx, ry) = (x.round(), y.round());
        let tolerance = 1e-6 * vb.width.max(vb.height);
        if (x - rx).abs() > tolerance || (y - ry).abs() > tolerance || rx.abs() > MOST || ry.abs() > MOST {
            return Err("a point that does not fall on the integer grid of the view box (the view box is not scaled by a save yet)");
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("{},{}", num(rx), num(ry)));
    }
    Ok(text)
}

/// The sections of a path as the text of `svg:d`, in the view box `vb`.
pub(crate) fn path_text(sheet: &Sheet, vb: &ViewBox) -> Result<String, &'static str> {
    let mut d = String::new();
    for section in geometry_sections(sheet) {
        let rows: Vec<&Row> = section.rows.iter().map(|r| &**r).collect();
        let start = rows.first().and_then(|r| share_point(r));
        let mut last = start;
        for (i, row) in rows.iter().enumerate() {
            let kind = row.row_type.as_deref().unwrap_or_default();
            let point = |a: &str, b: &str| -> Result<(f64, f64), &'static str> {
                let p = (number(row, a).ok_or("an outline row that holds no number")?, number(row, b).ok_or("an outline row that holds no number")?);
                let (x, y) = view_point(vb, p);
                if !within(x) || !within(y) {
                    return Err(WORDS_RANGE);
                }
                Ok((x, y))
            };
            let at = |p: (f64, f64)| format!("{} {}", num(p.0), num(p.1));
            let end = share_point(row).ok_or("an outline row that holds no number")?;
            // A section begins with its move: a path that began with a line would read with no first point.
            if i == 0 && kind != "RelMoveTo" {
                return Err(WORDS_FORM);
            }
            let closes = kind == "RelLineTo" && Some(end) == start && i + 1 == rows.len();
            match (i, kind) {
                (0, "RelMoveTo") => d.push_str(&format!("{}M {}", if d.is_empty() { "" } else { " " }, at(point("X", "Y")?))),
                (_, "RelLineTo") if closes => d.push_str(" Z"),
                (_, "RelLineTo") => d.push_str(&format!(" L {}", at(point("X", "Y")?))),
                (_, "RelCubBezTo") => {
                    d.push_str(&format!(" C {} {} {}", at(point("A", "B")?), at(point("C", "D")?), at(point("X", "Y")?)));
                }
                (_, "RelQuadBezTo") => d.push_str(&format!(" Q {} {}", at(point("A", "B")?), at(point("X", "Y")?))),
                _ => return Err(WORDS_FORM),
            }
            last = Some(end);
        }
        // The reader makes an open subpath of a path unfilled, and a closed one filled: the flag must be what it would read.
        let open = last != start;
        let no_fill = section.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0;
        if open != no_fill && !rows.is_empty() {
            return Err("a section whose fill flag is not what its form, open or closed, gives when it is read");
        }
        if ["NoLine", "NoShow"].iter().any(|f| section.cells.get(*f).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0) {
            return Err("a section that has no line or is not shown (its form is tier 2, which a later version writes)");
        }
    }
    if d.is_empty() { Err("an outline with no row") } else { Ok(d) }
}

/// What a cell's formula and value say as a share of the frame along one axis (`size` is the shape's `Width` or `Height`, `axis` the name `Width` or
/// `Height`): the constant 0, the bare name, or the name times a number: the forms DiaCraft's basic shapes use. `None` for any other.
fn share_of(cell: Option<&Cell>, axis: &str) -> Option<f64> {
    let cell = cell?;
    match cell.formula.text() {
        None => cell.value.as_ref()?.number().filter(|n| *n == 0.0).map(|_| 0.0),
        Some(f) if f == axis => Some(1.0),
        Some(f) => f.strip_prefix(axis)?.strip_prefix('*')?.parse::<f64>().ok().filter(|k| k.is_finite()),
    }
}

/// The text of `draw:enhanced-path` of a shape whose rows are the plain outline of DiaCraft's basic shapes, or the words of why it is not.
pub(crate) fn enhanced_path(sheet: &Sheet) -> Result<String, &'static str> {
    let sections = geometry_sections(sheet);
    if sections.is_empty() {
        return Err("a custom shape with no geometry");
    }
    let mut out = String::new();
    for section in &sections {
        if ["NoFill", "NoLine", "NoShow"].iter().any(|f| section.cells.get(*f).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0) == 1.0) {
            return Err("a section that is not filled, not stroked or not shown (a later version writes its sets)");
        }
        let rows: Vec<&Row> = section.rows.iter().map(|r| &**r).collect();
        // An ellipse: one row in the form of V50.
        if let [row] = rows.as_slice()
            && row.row_type.as_deref() == Some("Ellipse")
        {
            let forms = [("X", "Width*0.5"), ("Y", "Height*0.5"), ("A", "Width"), ("B", "Height*0.5"), ("C", "Width*0.5"), ("D", "Height")];
            if forms.iter().all(|(name, f)| row.cells.get(*name).and_then(|c| c.formula.text()) == Some(*f)) {
                out.push_str("U 10800 10800 10800 10800 0 360 ");
                continue;
            }
            return Err(WORDS_FORM);
        }
        let mut points: Vec<(f64, f64)> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let wanted = if i == 0 { "MoveTo" } else { "LineTo" };
            if row.row_type.as_deref() != Some(wanted) {
                return Err(WORDS_FORM);
            }
            let x = share_of(row.cells.get("X"), "Width").ok_or(WORDS_FORM)?;
            let y = share_of(row.cells.get("Y"), "Height").ok_or(WORDS_FORM)?;
            let (px, py) = (x * 21600.0, (1.0 - y) * 21600.0);
            if !within(px) || !within(py) {
                return Err(WORDS_RANGE);
            }
            points.push((px, py));
        }
        let Some(first) = points.first().copied() else { return Err("a section with no row") };
        out.push_str(&format!("M {} {}", num(first.0), num(first.1)));
        if points.len() > 1 {
            out.push_str(" L");
            for p in &points[1..] {
                out.push_str(&format!(" {} {}", num(p.0), num(p.1)));
            }
        }
        if points.len() > 1 && points.last() == Some(&first) {
            out.push_str(" Z");
        }
        out.push(' ');
    }
    out.push('N');
    Ok(out)
}

// ---- the outline of a new custom shape: sets and arcs ------------------------------------------------------------------------------------

/// The view box a new custom shape's path is written in.
const VIEW: f64 = 21_600.0;

/// The most subpaths one outline writes: the reader makes a section of each and refuses a sheet at `MAX_SECTIONS_PER_SHEET - 4`, so a file with more is one it cannot read.
const MOST_SUBPATHS: usize = diacraft_doc::MAX_SECTIONS_PER_SHEET - 8;

/// The most rows an outline is written from (the second form of R30 writes each twice, and the reader spends a command on each).
const MOST_ROWS: usize = 100_000;

/// The multiplications the splines of an outline may spend for each row it may hold, and what is counted as a row of them.
const CURVE_WORK_A_ROW: u64 = 64;

const WORDS_TOO_MANY: &str = "an outline of more subpaths or rows than a file's reader reads in one shape";

const WORDS_POLYLINE: &str = "a polyline row whose A cell holds no POLYLINE of two types and finite pairs, of at most 50000 points";

/// What [`new_outline`] makes of the `Geometry` sections of a new custom shape.
#[derive(Debug)]
pub(crate) struct NewOutline {
    /// The text of `draw:enhanced-path`.
    pub path: String,
    /// The subpaths written, which the reader makes a section each of: what a program that rebuilds the shape from the path alone has.
    pub subpaths: usize,
    /// Whether the reader gives the model's own sections back from the path (the same rows, formulas, flags and numbers), so that none of them is tier 2.
    pub reader_form: bool,
    /// The rows looked at, for the work count of the save.
    pub rows: usize,
    /// Whether the sections a read makes of the path stand one for each of the model's, in order and by the model's numbers: a section a save does not carry is then read from the path as the
    /// model has it. Not so for a section written as more subpaths than one, or none, or for sets that change the sections' order.
    pub aligned: bool,
}

/// A point of the path in the view box, y down.
type Pt = (f64, f64);

/// What a run draws after its start.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Line(Pt),
    /// A cubic Bézier curve, by its two control points and its end (`C`).
    Cubic {
        c1: Pt,
        c2: Pt,
        to: Pt,
    },
    /// A quadratic Bézier curve, by its control point and its end (`Q`).
    Quad {
        c: Pt,
        to: Pt,
    },
    /// `A` (counterclockwise as seen) or `W` (clockwise): the ellipse in the box `bx` (left, top, right, bottom), from the ray through `from` to the ray through `to`.
    Arc {
        ccw: bool,
        bx: [f64; 4],
        from: Pt,
        to: Pt,
    },
}

/// The rows of a section from one `MoveTo` to the next: a run of the stroke.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    start: Pt,
    pieces: Vec<Piece>,
}

impl Run {
    fn end(&self) -> Pt {
        match self.pieces.last() {
            Some(Piece::Line(p) | Piece::Arc { to: p, .. } | Piece::Cubic { to: p, .. } | Piece::Quad { to: p, .. }) => *p,
            None => self.start,
        }
    }

    /// A run that goes on and ends where it began.
    fn closed(&self) -> bool {
        !self.pieces.is_empty() && self.end() == self.start
    }
}

#[derive(Debug)]
enum Body {
    Runs(Vec<Run>),
    /// A whole ellipse: its centre and half-axes in the view box.
    Ellipse([f64; 4]),
}

#[derive(Debug)]
struct Sec {
    body: Body,
    no_fill: bool,
    no_line: bool,
    no_show: bool,
    /// The reader gives this section back from the path as it is: numbered as it stands, its flags and rows in the forms the reader writes, one run.
    reproduced: bool,
}

/// What a section draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// Fills and strokes.
    Both,
    /// Fills and has no line.
    FillOnly,
    /// Strokes and does not fill.
    StrokeOnly,
    /// Draws nothing: `NoShow`, or neither fill nor line.
    Hidden,
}

impl Sec {
    fn class(&self) -> Class {
        match (self.no_show || (self.no_fill && self.no_line), self.no_fill, self.no_line) {
            (true, ..) => Class::Hidden,
            (false, false, false) => Class::Both,
            (false, false, true) => Class::FillOnly,
            (false, true, _) => Class::StrokeOnly,
        }
    }

    fn runs(&self) -> &[Run] {
        match &self.body {
            Body::Runs(runs) => runs,
            Body::Ellipse(_) => &[],
        }
    }

    fn fills(&self) -> bool {
        matches!(self.class(), Class::Both | Class::FillOnly)
    }

    fn strokes(&self) -> bool {
        matches!(self.class(), Class::Both | Class::StrokeOnly)
    }

    /// The single or closed: a section whose runs one ring through them fills as its subpaths do.
    fn fills_as_subpaths(&self) -> bool {
        self.runs().len() <= 1 || self.runs().iter().all(Run::closed)
    }
}

/// The `Width` and `Height` of the shape, where they are lengths above 0: what an arc, and a coordinate that is its value, are worked out in.
#[derive(Clone, Copy)]
struct Size {
    w: Option<f64>,
    h: Option<f64>,
    /// **A coordinate that has no share of its own is the share its saved value is** (the figure a group draws itself, [`drawn_outline`]): a path that draws what the rows draw now, for
    /// an element whose rows another carrier gives back. A coordinate has its share from its own formula first, whether or not a value is saved ([`coordinate`]): zero, the axis, or the axis times a
    /// number (`Width*0.5`, `Width*(0.5)`). A saved value that disagrees with such a formula is not used: taking the value first would lose a cell that has no saved value (CodeRabbit s3-05 #5).
    by_value: bool,
    /// Where the shape stands, for a line that has no end (an `InfiniteLine` row): no such row is written without it.
    page: Option<PageWindow>,
}

/// The page a shape stands on: the map of the shape's own frame to the page (inches, y up), and the page's size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PageWindow {
    pub to_page: Affine,
    pub size: (f64, f64),
}

impl PageWindow {
    /// The window of the shape of the sheet `sheet` in a frame whose map to the page is `outer`, on a page of `size`; `None` for a sheet with no frame of numbers.
    pub(crate) fn of(sheet: &Sheet, outer: &Affine, size: (f64, f64)) -> Option<PageWindow> {
        Some(PageWindow { to_page: super::own::compose(outer, &super::own::local_to_parent(sheet)?), size })
    }
}

impl Size {
    fn of(sheet: &Sheet) -> Size {
        let get = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite() && *v > 0.0);
        Size { w: get("Width"), h: get("Height"), by_value: false, page: None }
    }

    fn along(&self, axis: &str) -> Option<f64> {
        if axis == "Width" { self.w } else { self.h }
    }
}

/// Whether a cell's formula names a cell other than the shape's own size along `axis` (or calls a function): a formula that is neither a share of the size nor one of the
/// equation forms (a length beside the size), which a later version writes as an equation.
fn names_another(cell: &Cell, axis: &str) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(ast) = &formula.ast else { return false };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                let own = matches!(r.path.as_slice(), [s] if s.name.eq_ignore_ascii_case(axis) && s.index.is_none());
                if !r.qualifiers.is_empty() || !own {
                    return true;
                }
            }
            Expr::Call(_) => return true,
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            _ => {}
        }
    }
    false
}

/// A coordinate as a share of the frame, and whether the reader reproduces its formula.
/// Zero, the axis and the axis times a numeric factor give their shares directly. A reference to another cell
/// or a function uses the cached value at the written size. A length offset needs an equation and is refused.
fn coordinate(cell: Option<&Cell>, axis: &str, size: &Size) -> Result<(f64, bool), &'static str> {
    if let Some(k) = share_of(cell, axis) {
        let plain = cell.and_then(|c| c.formula.text()) == crate::read::cells::share_text(axis, k).as_deref();
        return Ok((k, plain));
    }
    let cell = cell.ok_or(WORDS_FORM)?;
    // These spell the same shares, but the reader rebuilds different formula text.
    // Keep the original rows beside the displayed path.
    let formula = cell.formula.text().unwrap_or_default();
    if formula == "0" {
        return Ok((0.0, false));
    }
    if let Some(factor) = formula.strip_prefix(axis).and_then(|f| f.strip_prefix("*(")).and_then(|f| f.strip_suffix(')'))
        && let Ok(k) = factor.parse::<f64>()
    {
        return k.is_finite().then_some((k, false)).ok_or(WORDS_RANGE);
    }
    if !size.by_value && !names_another(cell, axis) {
        return Err(WORDS_FORM);
    }
    let extent = size.along(axis).ok_or(WORDS_FORM)?;
    let value = cell.value.as_ref().and_then(|v| v.number()).filter(|v| v.is_finite()).ok_or(WORDS_FORM)?;
    Ok((value / extent, false))
}

/// A point at the shares (`x`, `y`) of the frame in the view box, refused past what is written.
fn view((x, y): (f64, f64)) -> Result<Pt, &'static str> {
    let p = (x * VIEW, (1.0 - y) * VIEW);
    if within(p.0) && within(p.1) { Ok(p) } else { Err(WORDS_RANGE) }
}

/// The first `draw:text-areas` rectangle (odg-shapes R32, reader-defaults R12) of a new shape with an explicitly sized,
/// turned text block. Its coordinates describe the block *before* the text turn. Horizontal lines may therefore extend
/// beyond the view box. The shape's mirrors also mirror its text area, so these coordinates stay in the shape's axes.
/// The original cells and formulas travel beside this rectangle at the saved size.
pub(crate) fn rotated_text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    if length("TxtAngle")? == 0.0 {
        return None;
    }
    text_area(sheet)
}

/// **The text block of a group's face as its `draw:text-areas`** (ORG.GROUPS.ODG): [`text_area`]'s rectangle, for a block of a size and a place of its own, and none for one
/// that is the whole frame (the block of a sheet that holds none of the four cells, or whose cells give the frame), which a custom shape has with no attribute. A face holds no DiaCraft data of
/// its block: the group's entry and its master carry the cells, and the attribute is how another program sets the words where DiaCraft does.
pub(crate) fn face_text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let (w, h) = (length("Width")?, length("Height")?);
    let whole = [("TxtWidth", w), ("TxtHeight", h), ("TxtPinX", w * 0.5), ("TxtPinY", h * 0.5)];
    if whole.iter().all(|(name, at)| length(name).is_none_or(|v| (v - at).abs() <= 1e-9)) {
        return None;
    }
    text_area(sheet)
}

/// **The path a save writes for a custom shape of the file whose outline changed, and whether the reader gives the model's sections back from it** (ORG.GROUPS.ODG): the plain path of DiaCraft's
/// basic shapes ([`enhanced_path`]) while the rows are its forms; else the path with the sets of R30 and the arcs of R33 ([`new_outline`]: a section not filled, not stroked or not shown, as an org
/// chart family hides a member's outline); else the path drawn by the rows' values ([`drawn_outline`]: a coordinate or a flag a formula gives). A path the reader does not give the rows back from
/// leaves them to DiaCraft's data on the shape's style (`compare.rs`, the shape's tier 2). The words of the plain path's refusal when none can be made.
pub(crate) fn file_outline(sheet: &Sheet) -> Result<(String, bool), &'static str> {
    file_outline_on(sheet, None)
}

/// [`file_outline`] of a shape that stands as `window` says, so that a line with no end is written as what of it is on the page.
pub(crate) fn file_outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<(String, bool), &'static str> {
    written_outline(sheet, window).map(|outline| (outline.path, outline.reader_form))
}

/// [`file_outline_on`] with what is known of the path: its subpaths and whether they stand for the model's sections. (The plain path's do, and are not counted.)
pub(crate) fn written_outline(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    match enhanced_path(sheet) {
        Ok(path) => Ok(NewOutline { path, subpaths: 0, reader_form: true, rows: 0, aligned: true }),
        Err(plain) => outline_on(sheet, window).map_err(|_| plain),
    }
}

/// **A path of the 21600 box as the same path in the view box `vb`** (an outline edited in a custom shape whose element keeps its own `svg:viewBox`; CodeRabbit s3-05 #11): each point of `M`, `L`, `C`,
/// `Q`, `A` and `W` is mapped, and of `U` its centre (a point) and its radii (lengths); its two angles stay. `Z`, `N`, `F` and `S` hold no numbers. `None` for a path of any other command or of numbers
/// that do not fit one, which the writer makes none of.
pub(crate) fn in_view_box(path: &str, vb: &ViewBox) -> Option<String> {
    let (kx, ky) = (vb.width / VIEW, vb.height / VIEW);
    let mut out = String::with_capacity(path.len());
    let mut command = "";
    // The place of the number in the command's group: x and y alternate for points, and `U` has six numbers a group.
    let mut at = 0usize;
    for token in path.split_ascii_whitespace() {
        let text = match token {
            "M" | "L" | "C" | "Q" | "A" | "W" | "U" | "Z" | "N" | "F" | "S" => {
                command = token;
                at = 0;
                token.to_owned()
            }
            _ => {
                let v: f64 = token.parse().ok().filter(|v: &f64| v.is_finite())?;
                let mapped = match command {
                    "M" | "L" | "C" | "Q" | "A" | "W" => {
                        if at.is_multiple_of(2) {
                            vb.left + v * kx
                        } else {
                            vb.top + v * ky
                        }
                    }
                    "U" => match at % 6 {
                        0 => vb.left + v * kx,
                        1 => vb.top + v * ky,
                        2 => v * kx,
                        3 => v * ky,
                        _ => v,
                    },
                    _ => return None,
                };
                at = at.checked_add(1)?;
                num(mapped)
            }
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&text);
    }
    Some(out)
}

/// The rectangle of a sheet's text block in its view box (`0 0 21600 21600`), as `draw:text-areas` holds it: the block's size and pin, its local pin at its middle. `None` for a
/// block whose cells are not numbers above 0, whose local pin is elsewhere, or that falls outside what view coordinates hold.
fn text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let (w, h) = (length("Width")?, length("Height")?);
    let (tw, th) = (length("TxtWidth")?, length("TxtHeight")?);
    let (cx, cy) = (length("TxtPinX")?, length("TxtPinY")?);
    if w <= 0.0 || h <= 0.0 || tw <= 0.0 || th <= 0.0 {
        return None;
    }
    // ODF rotates the rectangle about its centre. Other local pins keep their existing extension representation.
    // Defaults each missing local pin to half its extent. Cached lengths may be rounded to nine decimal places.
    for (name, centre) in [("TxtLocPinX", tw * 0.5), ("TxtLocPinY", th * 0.5)] {
        if sheet.cell(name).is_some() && (length(name)? - centre).abs() > 1e-9 {
            return None;
        }
    }
    // Leave a block outside the view-coordinate budget in its original cells, as for an unrepresentable glue point.
    let (left, top) = view(((cx - tw * 0.5) / w, (cy + th * 0.5) / h)).ok()?;
    let (right, bottom) = view(((cx + tw * 0.5) / w, (cy - th * 0.5) / h)).ok()?;
    if right - left < 1e-6 || bottom - top < 1e-6 {
        return None;
    }
    Some(format!("{} {} {} {}", num(left), num(top), num(right), num(bottom)))
}

/// `NoFill`, `NoLine` and `NoShow` of a section, and whether the reader gives the section's cells back as they are: no cell beside the flags and the two the reader never makes
/// (`NoSnap` and `NoQuickDrag`, which the constant 0 stands for), each a plain 0 or 1 with no formula, and at most one of the three set (a path says "not filled and not stroked" as
/// `NoShow`).
fn flags_of(section: &Section) -> ([bool; 3], bool) {
    let mut set = [false; 3];
    let mut exact = true;
    for (name, cell) in section.cells.iter() {
        let value = cell.value.as_ref().and_then(|v| v.number()).filter(|v| v.is_finite());
        let plain = matches!(cell.formula, FormulaSlot::Absent) && cell.extra.is_none() && cell.raw.is_empty();
        let at = match name.as_str() {
            "NoFill" => 0,
            "NoLine" => 1,
            "NoShow" => 2,
            "NoSnap" | "NoQuickDrag" => {
                exact &= plain && value == Some(0.0);
                continue;
            }
            _ => {
                exact = false;
                continue;
            }
        };
        if let Some(slot) = set.get_mut(at) {
            *slot = value.is_some_and(|v| v != 0.0);
        }
        exact &= plain && matches!(value, Some(v) if v == 0.0 || v == 1.0);
    }
    (set, exact && set.iter().filter(|s| **s).count() <= 1)
}

/// The circle through the pen `p0` and `p1` that a bow `bow` bends the chord to (`ArcTo`: the bow is how far the arc's middle stands from the chord's, to the right of the
/// way when it is above 0 in the sign gives, counterclockwise as seen), in the units of the points. `None` when the arc is its chord.
fn sagitta_circle(p0: Pt, p1: Pt, bow: f64) -> Option<(Pt, Pt, bool)> {
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let chord = dx.hypot(dy);
    if !bow.is_finite() || !chord.is_finite() || chord <= 0.0 || bow.abs() <= 1e-9 * chord {
        return None;
    }
    // The unit normal to the right of the way, and how far along it the centre is from the chord's middle.
    let (nx, ny) = (dy / chord, -dx / chord);
    let along = (bow * bow - chord * chord / 4.0) / (2.0 * bow);
    let radius = (chord * chord / 4.0 + bow * bow) / (2.0 * bow.abs());
    let centre = (p0.0 + dx / 2.0 + nx * along, p0.1 + dy / 2.0 + ny * along);
    (centre.0.is_finite() && centre.1.is_finite() && radius.is_finite()).then_some((centre, (radius, radius), bow > 0.0))
}

/// The ellipse with its axes along the frame's, `d` the length of the one along x over the one along y, through `p0`, `p1` and `p2` (`EllipticalArcTo` with `C` 0): the three
/// points with each x divided by `d` are on a circle, and the ellipse is that circle stretched by `d` along x. Its centre, its half-axes, and whether `p0` to `p2` through `p1` goes
/// counterclockwise as seen. `None` when the points are on a line (the row then draws its chord).
fn ellipse_through(p0: Pt, p1: Pt, p2: Pt, d: f64) -> Option<(Pt, Pt, bool)> {
    let (b, c) = ((p1.0 / d - p0.0 / d, p1.1 - p0.1), (p2.0 / d - p0.0 / d, p2.1 - p0.1));
    let det = 2.0 * (b.0 * c.1 - b.1 * c.0);
    if !det.is_finite() || det.abs() <= 1e-9 * b.0.hypot(b.1) * c.0.hypot(c.1) {
        return None;
    }
    let (b2, c2) = (b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let (ux, uy) = ((c.1 * b2 - b.1 * c2) / det, (b.0 * c2 - c.0 * b2) / det);
    let radius = ux.hypot(uy);
    let centre = ((p0.0 / d + ux) * d, p0.1 + uy);
    (centre.0.is_finite() && centre.1.is_finite() && radius.is_finite() && radius > 0.0).then_some((centre, (radius * d, radius), det > 0.0))
}

/// An arc row as the piece the path draws, and the shares its end is at: `A` or `W` on the ellipse's box with the pen and the end as the two rays (the table; drawn exactly at the size
/// written), or the chord when the three points are on a line. `ArcTo` is a circle by its bow and `EllipticalArcTo` an ellipse by its middle point and its ratio; an
/// `EllipticalArcTo` whose `C` is not 0, or whose `D` is not above 0, is refused (a later version writes it as curves).
fn arc_piece(row: &Row, by_bow: bool, pen: (f64, f64), size: &Size) -> Result<(Piece, (f64, f64)), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let end = (coordinate(row.cells.get("X"), "Width", size)?.0, coordinate(row.cells.get("Y"), "Height", size)?.0);
    let (from_v, to_v) = (view(pen)?, view(end)?);
    let inches = |p: (f64, f64)| (p.0 * w, p.1 * h);
    let found = if by_bow {
        sagitta_circle(inches(pen), inches(end), number(row, "A").ok_or(WORDS_FORM)?)
    } else {
        let via = (coordinate(row.cells.get("A"), "Width", size)?.0, coordinate(row.cells.get("B"), "Height", size)?.0);
        let (c, d) = (number(row, "C").ok_or(WORDS_FORM)?, number(row, "D").ok_or(WORDS_FORM)?);
        if c.abs() > 1e-9 || !d.is_finite() || d <= 0.0 {
            return Err(WORDS_FORM);
        }
        ellipse_through(inches(pen), inches(via), inches(end), d)
    };
    let Some((centre, (rx, ry), ccw)) = found else { return Ok((Piece::Line(to_v), end)) };
    let bx = [(centre.0 - rx) / w * VIEW, (1.0 - (centre.1 + ry) / h) * VIEW, (centre.0 + rx) / w * VIEW, (1.0 - (centre.1 - ry) / h) * VIEW];
    if !bx.iter().all(|v| within(*v)) {
        return Err(WORDS_RANGE);
    }
    Ok((Piece::Arc { ccw, bx, from: from_v, to: to_v }, end))
}

/// An `Ellipse` row as the whole ellipse in the view box: `U` where its axes are along the frame's, whichever of its two points is on the level one, and else the cubic curves of the
/// table ([`ellipse_run`]); a row of no size along an axis is written as the curves too (the formula of is followed). Whether it is DiaCraft's own form,
/// which the reader gives back as the same row.
fn ellipse_body(row: &Row, size: &Size) -> Result<(Body, bool), &'static str> {
    let forms = [("X", "Width*0.5"), ("Y", "Height*0.5"), ("A", "Width"), ("B", "Height*0.5"), ("C", "Width*0.5"), ("D", "Height")];
    let own = forms.iter().all(|(name, f)| row.cells.get(*name).and_then(|c| c.formula.text()) == Some(*f));
    let get = |name: &str, axis: &str| coordinate(row.cells.get(name), axis, size).map(|(k, _)| k);
    let (x, y) = (get("X", "Width")?, get("Y", "Height")?);
    let (a, b, c, d) = (get("A", "Width")?, get("B", "Height")?, get("C", "Width")?, get("D", "Height")?);
    let same = |p: f64, q: f64| (p - q).abs() <= 1e-9;
    // The first point on the level axis and the second on the upright one, or the other way round.
    let along = if same(b, y) && same(c, x) {
        Some(((a - x).abs(), (d - y).abs()))
    } else if same(a, x) && same(d, y) {
        Some(((c - x).abs(), (b - y).abs()))
    } else {
        None
    };
    let centre = view((x, y))?;
    let Some((rx, ry)) = along.filter(|(rx, ry)| *rx > 1e-9 && *ry > 1e-9) else {
        return Ok((Body::Runs(vec![ellipse_run(centre, view((a, b))?, view((c, d))?)?]), false));
    };
    let radii = (rx * VIEW, ry * VIEW);
    if !within(radii.0) || !within(radii.1) {
        return Err(WORDS_RANGE);
    }
    Ok((Body::Ellipse([centre.0, centre.1, radii.0, radii.1]), own))
}

/// The pieces of an ellipse written as curves: four a quarter turn (the table).
const ELLIPSE_PIECES: u32 = 16;

/// The ellipse of centre `centre` through `first` and `second`, the ends of two conjugate half-diameters (a map of the frame keeps them so), all points of the view box:
/// cubic curves from `first` towards `second` and back to it, with arms of 4/3 tan(step/4) of the ellipse's own derivative.
fn ellipse_run(centre: Pt, first: Pt, second: Pt) -> Result<Run, &'static str> {
    let (u, v) = ((first.0 - centre.0, first.1 - centre.1), (second.0 - centre.0, second.1 - centre.1));
    let step = std::f64::consts::TAU / f64::from(ELLIPSE_PIECES);
    let arm = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |t: f64| (centre.0 + u.0 * t.cos() + v.0 * t.sin(), centre.1 + u.1 * t.cos() + v.1 * t.sin());
    let way = |t: f64| (v.0 * t.cos() - u.0 * t.sin(), v.1 * t.cos() - u.1 * t.sin());
    let held = |p: Pt| if within(p.0) && within(p.1) { Ok(p) } else { Err(WORDS_RANGE) };
    let mut pieces = Vec::new();
    let mut from = first;
    for k in 1..=ELLIPSE_PIECES {
        let (t0, t1) = (step * (f64::from(k) - 1.0), step * f64::from(k));
        let to = if k == ELLIPSE_PIECES { first } else { held(at(t1))? };
        let (d0, d1) = (way(t0), way(t1));
        pieces.push(Piece::Cubic { c1: held((from.0 + arm * d0.0, from.1 + arm * d0.1))?, c2: held((to.0 - arm * d1.0, to.1 - arm * d1.1))?, to });
        from = to;
    }
    Ok(Run { start: first, pieces })
}

/// The share of the frame an end cell (`X`, `Y`) of a `PolylineTo` row is at: its formula as [`coordinate`] reads it, and a cell with no formula of its own as the length in the shape's frame it
/// holds, over the shape's size (a vertex of a constructor that says lengths is written the same way, so that a row of lengths is written whole).
fn polyline_end(cell: Option<&Cell>, axis: &str, size: &Size) -> Result<f64, &'static str> {
    coordinate(cell, axis, size).map(|(share, _)| share).or_else(|words| {
        let length = cell.filter(|c| !matches!(c.formula, FormulaSlot::Local(_))).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        length.zip(size.along(axis)).map(|(v, extent)| v / extent).ok_or(words)
    })
}

/// The lines of a `PolylineTo` row, added to `run`: one to each vertex of the `POLYLINE` of its `A` cell in turn, a share of the frame along an axis whose type is 0
/// and else a length in the shape's frame, and one to the row's end (`X`, `Y`). Gives the shares the end is at. Each vertex counts as a row of the outline (`rows_seen`).
fn polyline_to(row: &Row, size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let text = row.cells.get("A").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
    let polyline = Polyline::from_text(text).map_err(|_| WORDS_POLYLINE)?;
    *rows_seen = rows_seen.saturating_add(polyline.points.len());
    if *rows_seen > MOST_ROWS {
        return Err(WORDS_TOO_MANY);
    }
    let share = |v: f64, is_share: bool, axis: &str| if is_share { Some(v) } else { size.along(axis).map(|extent| v / extent) };
    run.pieces.reserve(polyline.points.len().saturating_add(1));
    for &(x, y) in &polyline.points {
        let (x, y) = (share(x, polyline.x_is_share, "Width"), share(y, polyline.y_is_share, "Height"));
        let (Some(x), Some(y)) = (x, y) else { return Err(WORDS_FORM) };
        run.pieces.push(Piece::Line(view((x, y))?));
    }
    let end = (polyline_end(row.cells.get("X"), "Width", size)?, polyline_end(row.cells.get("Y"), "Height", size)?);
    let at = view(end)?;
    // An end that goes back to where the run began closes it: the share of a length is a rounding away from the share the run starts at, which `Z` would not be written for.
    let at = if (at.0 - run.start.0).abs() <= 1e-6 && (at.1 - run.start.1).abs() <= 1e-6 { run.start } else { at };
    run.pieces.push(Piece::Line(at));
    Ok(end)
}

/// A curve row in shares of the frame added to `run` from the pen at the shares `pen`, and the shares its end is at: `RelCubBezTo` (`X`, `Y` the end, `A`, `B` and `C`, `D` the control points) and
/// `RelQuadBezTo` (`A`, `B` the control point) as they are, and `RelEllipticalArcTo` (`A`, `B` a point on the arc, `C` the turn of its axes, `D` their ratio) as an `A` or `W` arc where `C`
/// is 0 and else as cubic curves, four for each quarter turn (the table).
fn rel_curve(row: &Row, kind: &str, pen: (f64, f64), size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let get = |name: &str| number(row, name).ok_or(WORDS_FORM);
    let end = (get("X")?, get("Y")?);
    let to = view(end)?;
    match kind {
        "RelCubBezTo" => {
            run.pieces.push(Piece::Cubic { c1: view((get("A")?, get("B")?))?, c2: view((get("C")?, get("D")?))?, to });
        }
        "RelQuadBezTo" => run.pieces.push(Piece::Quad { c: view((get("A")?, get("B")?))?, to }),
        _ => {
            let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
            let via = (get("A")?, get("B")?);
            let (turn, ratio) = (get("C")?, get("D")?);
            if ratio <= 0.0 {
                return Err(WORDS_FORM);
            }
            let inches = |p: (f64, f64)| (p.0 * w, p.1 * h);
            if turn.abs() <= 1e-9 {
                let piece = ellipse_piece(inches(pen), inches(via), inches(end), ratio, (w, h), (view(pen)?, to))?;
                run.pieces.push(piece);
            } else {
                let at = |p: (f64, f64)| Point::new(p.0, p.1);
                match elliptical_arc(at(inches(pen)), at(inches(via)), at(inches(end)), turn, ratio) {
                    Ok(arc) => {
                        let pieces = turned_arc_pieces(&arc, (w, h), to)?;
                        *rows_seen = rows_seen.saturating_add(pieces.len());
                        if *rows_seen > MOST_ROWS {
                            return Err(WORDS_TOO_MANY);
                        }
                        run.pieces.extend(pieces);
                    }
                    // The renderer draws such an arc as its chord.
                    Err(_) => run.pieces.push(Piece::Line(to)),
                }
            }
        }
    }
    Ok(end)
}

/// The cubic curves of an arc of a turned ellipse (frame inches, y up) in the view box, ending at `end`: pieces of at most an eighth of a turn, each with arms of 4/3 tan(step/4) of the
/// ellipse's own derivative.
fn turned_arc_pieces(arc: &diacraft_geom::EllipseArc, (w, h): (f64, f64), end: Pt) -> Result<Vec<Piece>, &'static str> {
    use std::f64::consts::FRAC_PI_4;
    let (sin, cos) = arc.rotation.sin_cos();
    let (rx, ry) = (arc.radii.x, arc.radii.y);
    let turned = |x: f64, y: f64| (cos * x - sin * y, sin * x + cos * y);
    let point = |t: f64| {
        let (dx, dy) = turned(rx * t.cos(), ry * t.sin());
        (arc.center.x + dx, arc.center.y + dy)
    };
    let derivative = |t: f64| turned(-rx * t.sin(), ry * t.cos());
    let count = (arc.sweep.abs() / (FRAC_PI_4 / 2.0) - 1e-9).ceil().clamp(1.0, 64.0) as usize;
    let step = arc.sweep / count as f64;
    let arm = 4.0 / 3.0 * (step / 4.0).tan();
    let mut out = Vec::with_capacity(count);
    for k in 0..count {
        let (t0, t1) = (arc.start_angle + step * k as f64, arc.start_angle + step * (k + 1) as f64);
        let (p0, p1, d0, d1) = (point(t0), point(t1), derivative(t0), derivative(t1));
        let share = |p: (f64, f64)| view((p.0 / w, p.1 / h));
        let c1 = share((p0.0 + arm * d0.0, p0.1 + arm * d0.1))?;
        let c2 = share((p1.0 - arm * d1.0, p1.1 - arm * d1.1))?;
        let to = if k + 1 == count { end } else { share(p1)? };
        out.push(Piece::Cubic { c1, c2, to });
    }
    Ok(out)
}

/// The upright ellipse (its x axis `ratio` times its y axis) through three points of the frame in inches, as an `A` or `W` arc in the view box from `from` to `to`; the chord for points on a line.
fn ellipse_piece(p0: Pt, p1: Pt, p2: Pt, ratio: f64, (w, h): (f64, f64), (from, to): (Pt, Pt)) -> Result<Piece, &'static str> {
    let Some((centre, (rx, ry), ccw)) = ellipse_through(p0, p1, p2, ratio) else { return Ok(Piece::Line(to)) };
    let bx = [(centre.0 - rx) / w * VIEW, (1.0 - (centre.1 + ry) / h) * VIEW, (centre.0 + rx) / w * VIEW, (1.0 - (centre.1 - ry) / h) * VIEW];
    if !bx.iter().all(|v| within(*v)) {
        return Err(WORDS_RANGE);
    }
    Ok(Piece::Arc { ccw, bx, from, to })
}

/// **A corner of straight lines rounded** (the bullet on flips, item 2): the quarter ellipse tangent to the two sides at `radius` (inches, held to half the shorter side) from the corner,
/// as an `A` or `W` arc where the sides are the frame's own axes and else a cubic curve, with the point it starts at. `None` for a corner with no turn. The points are in the view box
/// (y down), `(w, h)` the frame's size in inches.
fn rounded_corner(before: Pt, corner: Pt, after: Pt, radius: f64, (w, h): (f64, f64)) -> Option<(Pt, Piece)> {
    let inches = |p: Pt| (p.0 * w / VIEW, p.1 * h / VIEW);
    let (a, b, c) = (inches(before), inches(corner), inches(after));
    let (into, out) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
    let (l1, l2) = (into.0.hypot(into.1), out.0.hypot(out.1));
    let (u1, u2) = ((into.0 / l1, into.1 / l1), (out.0 / l2, out.1 / l2));
    let turn = u1.0 * u2.1 - u1.1 * u2.0;
    let r = radius.min(l1 / 2.0).min(l2 / 2.0);
    if r.is_nan() || r <= 0.0 || !turn.is_finite() || turn.abs() <= 1e-9 {
        return None;
    }
    let to_view = |p: (f64, f64)| (p.0 / w * VIEW, p.1 / h * VIEW);
    let from = to_view((b.0 - u1.0 * r, b.1 - u1.1 * r));
    let to = to_view((b.0 + u2.0 * r, b.1 + u2.1 * r));
    let axis = |u: (f64, f64)| u.0.abs() <= 1e-9 || u.1.abs() <= 1e-9;
    let piece = if axis(u1) && axis(u2) {
        let centre = (from.0 + to.0 - corner.0, from.1 + to.1 - corner.1);
        let (rx, ry) = (r / w * VIEW, r / h * VIEW);
        // With y down the page, a turn of positive cross product is clockwise as seen.
        Piece::Arc { ccw: turn < 0.0, bx: [centre.0 - rx, centre.1 - ry, centre.0 + rx, centre.1 + ry], from, to }
    } else {
        // The quarter of a circle by its usual cubic, carried by the affine map of the two sides.
        const ARM: f64 = 0.552_284_749_830_793_4;
        let toward = |p: Pt| (p.0 + (corner.0 - p.0) * ARM, p.1 + (corner.1 - p.1) * ARM);
        Piece::Cubic { c1: toward(from), c2: toward(to), to }
    };
    Some((from, piece))
}

/// The run of straight lines `run` with each corner rounded by `radius` (inches), or `None` for a run with no corner to round, or with a curve or an arc.
fn rounded_run(run: &Run, radius: f64, size: (f64, f64)) -> Option<Run> {
    let mut points = vec![run.start];
    for piece in &run.pieces {
        let Piece::Line(to) = piece else { return None };
        // A side of no length is no side.
        if points.last().is_none_or(|last| (last.0 - to.0).abs() > 1e-9 || (last.1 - to.1).abs() > 1e-9) {
            points.push(*to);
        }
    }
    let closed = run.closed() && points.len() > 3;
    if closed {
        points.pop();
    }
    let n = points.len();
    let corner = |i: usize| -> Option<(Pt, Piece)> {
        if !closed && (i == 0 || i + 1 >= n) {
            return None;
        }
        rounded_corner(*points.get((i + n - 1) % n)?, *points.get(i)?, *points.get((i + 1) % n)?, radius, size)
    };
    let corners: Vec<Option<(Pt, Piece)>> = (0..n).map(corner).collect();
    if corners.iter().all(Option::is_none) {
        return None;
    }
    // The run starts where the first point's own corner ends (a closed run) or at the first point.
    let after = |piece: &Piece| match piece {
        Piece::Line(p) | Piece::Arc { to: p, .. } | Piece::Cubic { to: p, .. } | Piece::Quad { to: p, .. } => *p,
    };
    let first = corners.first().and_then(Option::as_ref);
    let start = first.map_or(*points.first()?, |(_, piece)| after(piece));
    let mut pieces: Vec<Piece> = Vec::new();
    let mut pen = start;
    let line_to = |pieces: &mut Vec<Piece>, pen: &mut Pt, to: Pt| {
        if (pen.0 - to.0).abs() > 1e-9 || (pen.1 - to.1).abs() > 1e-9 {
            pieces.push(Piece::Line(to));
            *pen = to;
        }
    };
    let round = |pieces: &mut Vec<Piece>, pen: &mut Pt, i: usize| match corners.get(i).and_then(Option::as_ref) {
        Some((from, piece)) => {
            line_to(pieces, pen, *from);
            pieces.push(*piece);
            *pen = after(piece);
        }
        None => {
            if let Some(p) = points.get(i) {
                line_to(pieces, pen, *p);
            }
        }
    };
    for i in 1..n {
        round(&mut pieces, &mut pen, i);
    }
    if closed {
        round(&mut pieces, &mut pen, 0);
    }
    Some(Run { start, pieces })
}

/// The runs of `sec` with the corners of its straight lines rounded by `radius` (inches), when it has only straight lines.
fn round_section(sec: &mut Sec, radius: f64, size: (f64, f64)) {
    let Body::Runs(runs) = &mut sec.body else { return };
    if runs.iter().any(|r| r.pieces.iter().any(|p| !matches!(p, Piece::Line(_)))) {
        return;
    }
    for run in runs {
        if let Some(rounded) = rounded_run(run, radius, size) {
            *run = rounded;
            sec.reproduced = false;
        }
    }
}

/// **The curve of a `NURBSTo` row, or of a `SplineStart` row and its `SplineKnot` rows**, from the pen at the shares `pen`, as the renderer draws it (the table):
/// a spline of degree 1 to 3 with equal weights cut into its Bézier pieces by knot insertion (a straight line, a quadratic or a cubic), any other as the
/// cubics the renderer fits to it. A new run starts where the curve does not start on the pen. Gives the shares the pen is at after it.
fn curve_rows(rows: &[Arc<Row>], pen: (f64, f64), size: &Size, rows_seen: &mut usize, runs: &mut Vec<Run>) -> Result<(f64, f64), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let mut list = Vec::with_capacity(rows.len() + 1);
    list.push(GeomRow::MoveTo { x: pen.0 * w, y: pen.1 * h });
    // A quadratic spline, which the renderer gives as the cubics that draw it: written as the quadratics it is.
    let mut quadratic = false;
    for row in rows {
        if row.del {
            return Err(WORDS_FORM);
        }
        let get = |name: &str| number(row, name).unwrap_or(0.0);
        let (x, y) = (number(row, "X").ok_or(WORDS_FORM)?, number(row, "Y").ok_or(WORDS_FORM)?);
        list.push(match row.row_type.as_deref() {
            Some("NURBSTo") => {
                let text = row.cells.get("E").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
                let nurbs = Nurbs::from_text(text).map_err(|_| WORDS_FORM)?;
                let (last, first) = (get("B"), get("D"));
                quadratic = nurbs.degree == 2.0 && nurbs.points.iter().all(|p| p.weight == first) && last == first;
                GeomRow::NurbsTo {
                    x,
                    y,
                    second_last_knot: get("A"),
                    last_weight: last,
                    first_knot: get("C"),
                    first_weight: first,
                    nurbs: Some(nurbs),
                }
            }
            Some("SplineStart") => {
                quadratic = get("D") == 2.0;
                GeomRow::SplineStart { x, y, second_knot: get("A"), first_knot: get("B"), last_knot: get("C"), degree: get("D") }
            }
            _ => GeomRow::SplineKnot { x, y, knot: get("A") },
        });
    }
    let bound = Bound { curve_work: CURVE_WORK_A_ROW * MOST_ROWS as u64, path_elements: MOST_ROWS };
    let drawn = build_row_draws(&list, CurveSize::new(w, h), bound).map_err(|_| WORDS_TOO_MANY)?;
    *rows_seen = rows_seen.saturating_add(usize::try_from(drawn.curve_work / CURVE_WORK_A_ROW).unwrap_or(usize::MAX));
    let share = |p: Point| (p.x / w, p.y / h);
    let mut at = Point::new(pen.0 * w, pen.1 * h);
    for step in drawn.rows.iter().filter(|r| r.first > 0).flat_map(|r| r.steps.iter()) {
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        let piece = match *step {
            DrawStep::Jump(to) => {
                runs.push(Run { start: view(share(to))?, pieces: Vec::new() });
                at = to;
                continue;
            }
            DrawStep::Line(to) => (Piece::Line(view(share(to))?), to),
            DrawStep::Quad(c, to) => (Piece::Quad { c: view(share(c))?, to: view(share(to))? }, to),
            // The cubic that draws a quadratic has its first control two thirds of the way to the quadratic's own.
            DrawStep::Cubic(c1, _, to) if quadratic => (Piece::Quad { c: view(share(at + (c1 - at) * 1.5))?, to: view(share(to))? }, to),
            DrawStep::Cubic(c1, c2, to) => (Piece::Cubic { c1: view(share(c1))?, c2: view(share(c2))?, to: view(share(to))? }, to),
        };
        runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(piece.0);
        at = piece.1;
    }
    Ok(share(at))
}

/// An `EllipticalArcTo` row whose ellipse is turned (`C` is not 0), as cubic curves, or the straight line of one whose ratio `D` is no length above 0, added to `run`. Gives the shares its end is at.
fn turned_arc_to(row: &Row, pen: (f64, f64), size: &Size, rows_seen: &mut usize, run: &mut Run) -> Result<(f64, f64), &'static str> {
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let end = (coordinate(row.cells.get("X"), "Width", size)?.0, coordinate(row.cells.get("Y"), "Height", size)?.0);
    let via = (coordinate(row.cells.get("A"), "Width", size)?.0, coordinate(row.cells.get("B"), "Height", size)?.0);
    let (turn, ratio) = (number(row, "C").ok_or(WORDS_FORM)?, number(row, "D").ok_or(WORDS_FORM)?);
    let to = view(end)?;
    let inches = |p: (f64, f64)| Point::new(p.0 * w, p.1 * h);
    match elliptical_arc(inches(pen), inches(via), inches(end), turn, ratio) {
        Ok(arc) if ratio > 0.0 => {
            let pieces = turned_arc_pieces(&arc, (w, h), to)?;
            *rows_seen = rows_seen.saturating_add(pieces.len());
            if *rows_seen > MOST_ROWS {
                return Err(WORDS_TOO_MANY);
            }
            run.pieces.extend(pieces);
        }
        // The renderer draws such an arc as its chord.
        _ => run.pieces.push(Piece::Line(to)),
    }
    Ok(end)
}

/// The part of the line of an `InfiniteLine` row that is on the page, as a run: none when the line misses the page, and an error where the page is not known.
fn infinite_run(row: &Row, size: &Size) -> Result<Option<Run>, &'static str> {
    let window = size.page.ok_or(WORDS_FORM)?;
    let (w, h) = (size.along("Width").ok_or(WORDS_FORM)?, size.along("Height").ok_or(WORDS_FORM)?);
    let get = |name: &str| number(row, name).ok_or(WORDS_FORM);
    let on_page = |(x, y): (f64, f64)| {
        let (x, y) = window.to_page.apply(x, y);
        Point::new(x, y)
    };
    let line = InfiniteLine { p0: on_page((get("X")?, get("Y")?)), p1: on_page((get("A")?, get("B")?)) };
    let Some(part) = line.clip(Rect::new(0.0, 0.0, window.size.0, window.size.1)) else { return Ok(None) };
    let m = window.to_page;
    let det = m.a * m.d - m.b * m.c;
    if !det.is_finite() || det.abs() <= 1e-12 {
        return Err(WORDS_FORM);
    }
    let in_view = |p: Point| {
        let (x, y) = (p.x - m.e, p.y - m.f);
        view(((m.d * x - m.c * y) / det / w, (m.a * y - m.b * x) / det / h))
    };
    Ok(Some(Run { start: in_view(part.p0)?, pieces: vec![Piece::Line(in_view(part.p1)?)] }))
}

/// The runs of the rows `rows` (a move starts one, a line, an arc go on), and whether every row is in the plain form the reader gives back as it is.
fn runs_of(rows: &[Arc<Row>], size: &Size, rows_seen: &mut usize) -> Result<(Vec<Run>, bool), &'static str> {
    let mut runs: Vec<Run> = Vec::new();
    let mut plain = true;
    let mut pen: Option<(f64, f64)> = None;
    // The `SplineKnot` rows a `SplineStart` before them took.
    let mut taken = 0usize;
    for (i, row) in rows.iter().enumerate() {
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        let kind = row.row_type.as_deref().unwrap_or_default();
        if row.del || (i == 0 && !matches!(kind, "MoveTo" | "RelMoveTo")) {
            return Err(WORDS_FORM);
        }
        if taken > 0 {
            taken -= 1;
            continue;
        }
        match kind {
            "NURBSTo" => {
                plain = false;
                pen = Some(curve_rows(std::slice::from_ref(row), pen.ok_or(WORDS_FORM)?, size, rows_seen, &mut runs)?);
            }
            "SplineStart" => {
                plain = false;
                let rest = rows.get(i..).unwrap_or_default();
                let knots = rest.iter().skip(1).take_while(|r| r.row_type.as_deref() == Some("SplineKnot")).count();
                let run = rest.get(..=knots).ok_or(WORDS_FORM)?;
                pen = Some(curve_rows(run, pen.ok_or(WORDS_FORM)?, size, rows_seen, &mut runs)?);
                taken = knots;
            }
            "EllipticalArcTo" if number(row, "C").is_some_and(|c| c.abs() > 1e-9) || number(row, "D").is_some_and(|d| d <= 0.0) => {
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(turned_arc_to(row, pen.ok_or(WORDS_FORM)?, size, rows_seen, run)?);
            }
            "MoveTo" | "LineTo" | "RelMoveTo" | "RelLineTo" => {
                // A row of shares (what the reader makes of a polygon's or a rectangle's outline) is its values. The path is read back as `MoveTo` and `LineTo`, so it is not the reader's form.
                let (x, y) = if kind.starts_with("Rel") {
                    plain = false;
                    share_point(row).ok_or(WORDS_FORM)?
                } else {
                    let ((x, px), (y, py)) = (coordinate(row.cells.get("X"), "Width", size)?, coordinate(row.cells.get("Y"), "Height", size)?);
                    plain &= px && py;
                    (x, y)
                };
                let at = view((x, y))?;
                if kind.ends_with("MoveTo") {
                    runs.push(Run { start: at, pieces: Vec::new() });
                } else {
                    runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(Piece::Line(at));
                }
                pen = Some((x, y));
            }
            "PolylineTo" => {
                // The reader gives the row back as `LineTo` rows, so it is not the reader's form.
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(polyline_to(row, size, rows_seen, run)?);
            }
            "ArcTo" | "EllipticalArcTo" => {
                plain = false;
                let (piece, end) = arc_piece(row, kind == "ArcTo", pen.ok_or(WORDS_FORM)?, size)?;
                runs.last_mut().ok_or(WORDS_FORM)?.pieces.push(piece);
                pen = Some(end);
            }
            // Curves in shares (what the reader makes of a path's, an arc's and a section's outline): drawn as they are, and carried beside the path.
            "RelCubBezTo" | "RelQuadBezTo" | "RelEllipticalArcTo" => {
                plain = false;
                let run = runs.last_mut().ok_or(WORDS_FORM)?;
                pen = Some(rel_curve(row, kind, pen.ok_or(WORDS_FORM)?, size, rows_seen, run)?);
            }
            _ => return Err(WORDS_FORM),
        }
    }
    Ok((runs, plain))
}

/// One `Geometry` section, the `at`th by `IX`, added to `secs` as what it draws: one part, but for a section that holds a line with no end ([`lined_section`]).
fn parse_section(section: &Section, at: usize, size: &Size, rows_seen: &mut usize, secs: &mut Vec<Sec>) -> Result<(), &'static str> {
    if section.del || section.rows.is_empty() {
        return Err(if section.del { WORDS_FORM } else { "a section with no row" });
    }
    let (flags, flags_exact) = flags_of(section);
    if section.rows.iter().any(is_endless) {
        return lined_section(section, flags, size, rows_seen, secs);
    }
    let numbered = section.ix.is_some_and(|ix| usize::try_from(ix).ok() == Some(at));
    let ellipse = match section.rows.as_slice() {
        [row] if row.row_type.as_deref() == Some("Ellipse") => Some(row),
        _ => None,
    };
    let (body, plain, single) = match ellipse {
        Some(row) => {
            let (body, own) = ellipse_body(row, size)?;
            let written = match &body {
                Body::Runs(runs) => runs.iter().map(|r| r.pieces.len()).sum(),
                Body::Ellipse(_) => 1,
            };
            *rows_seen = rows_seen.saturating_add(written);
            if *rows_seen > MOST_ROWS {
                return Err(WORDS_TOO_MANY);
            }
            (body, own, true)
        }
        None => {
            let (runs, plain) = runs_of(&section.rows, size, rows_seen)?;
            let single = runs.len() == 1;
            (Body::Runs(runs), plain, single)
        }
    };
    secs.push(Sec { body, no_fill: flags[0], no_line: flags[1], no_show: flags[2], reproduced: numbered && flags_exact && plain && single });
    Ok(())
}

fn is_endless(row: &Arc<Row>) -> bool {
    row.row_type.as_deref() == Some("InfiniteLine")
}

/// Whether the canvas draws nothing for the row where there is no pen: it draws from the pen.
fn draws_from_pen(row: &Arc<Row>) -> bool {
    matches!(
        row.row_type.as_deref().unwrap_or_default(),
        "LineTo"
            | "RelLineTo"
            | "PolylineTo"
            | "ArcTo"
            | "EllipticalArcTo"
            | "RelEllipticalArcTo"
            | "RelCubBezTo"
            | "RelQuadBezTo"
            | "NURBSTo"
            | "SplineStart"
            | "SplineKnot"
    )
}

/// **A section that holds a line with no end**, alone or beside other rows: each such line is what of it is on the page, stroked and not filled (the table), and the rows between two of
/// them are a part of their own with the section's flags. Such a line leaves no pen, so the rows after it that draw from the pen, up to the next move, draw nothing, as on the canvas.
fn lined_section(section: &Section, flags: [bool; 3], size: &Size, rows_seen: &mut usize, secs: &mut Vec<Sec>) -> Result<(), &'static str> {
    let mut rest: &[Arc<Row>] = &section.rows;
    let mut after_line = false;
    loop {
        let (between, tail) = rest.split_at(rest.iter().position(is_endless).unwrap_or(rest.len()));
        let lost = if after_line { between.iter().position(|row| !draws_from_pen(row)).unwrap_or(between.len()) } else { 0 };
        let (lost, drawn) = between.split_at(lost);
        if lost.iter().any(|row| row.del) {
            return Err(WORDS_FORM);
        }
        *rows_seen = rows_seen.saturating_add(lost.len());
        if !drawn.is_empty() {
            let (runs, _) = runs_of(drawn, size, rows_seen)?;
            secs.push(Sec { body: Body::Runs(runs), no_fill: flags[0], no_line: flags[1], no_show: flags[2], reproduced: false });
        }
        let Some((line, tail)) = tail.split_first() else { return Ok(()) };
        *rows_seen = rows_seen.saturating_add(1);
        if *rows_seen > MOST_ROWS {
            return Err(WORDS_TOO_MANY);
        }
        if line.del {
            return Err(WORDS_FORM);
        }
        let runs = infinite_run(line, size)?.into_iter().collect();
        secs.push(Sec { body: Body::Runs(runs), no_fill: true, no_line: flags[1], no_show: flags[2], reproduced: false });
        (rest, after_line) = (tail, true);
    }
}

/// A run as the text of a subpath: its move, its lines and arcs, and `Z` when it ends where it began and `close` says so.
fn run_text(run: &Run, close: bool) -> String {
    let mut text = format!("M {} {}", num(run.start.0), num(run.start.1));
    put_pieces(&mut text, &run.pieces);
    if close && run.closed() {
        text.push_str(" Z");
    }
    text
}

/// The commands of the pieces of a run, consecutive lines under one `L`.
fn put_pieces(text: &mut String, pieces: &[Piece]) {
    let mut lines = false;
    for piece in pieces {
        match piece {
            Piece::Line((x, y)) => {
                if !lines {
                    text.push_str(" L");
                    lines = true;
                }
                text.push_str(&format!(" {} {}", num(*x), num(*y)));
            }
            Piece::Cubic { c1, c2, to } => {
                lines = false;
                text.push_str(&format!(" C {} {} {} {} {} {}", num(c1.0), num(c1.1), num(c2.0), num(c2.1), num(to.0), num(to.1)));
            }
            Piece::Quad { c, to } => {
                lines = false;
                text.push_str(&format!(" Q {} {} {} {}", num(c.0), num(c.1), num(to.0), num(to.1)));
            }
            Piece::Arc { ccw, bx, from, to } => {
                lines = false;
                text.push_str(if *ccw { " A" } else { " W" });
                for v in [bx[0], bx[1], bx[2], bx[3], from.0, from.1, to.0, to.1] {
                    text.push(' ');
                    text.push_str(&num(v));
                }
            }
        }
    }
}

/// The runs of a section joined into one ring as the VSDX application fills them: each inner move a line, the whole closed with `Z`.
fn ring_text(runs: &[Run]) -> String {
    let mut text = String::new();
    for (i, run) in runs.iter().enumerate() {
        if i == 0 {
            text = format!("M {} {}", num(run.start.0), num(run.start.1));
        } else {
            text.push_str(&format!(" L {} {}", num(run.start.0), num(run.start.1)));
        }
        put_pieces(&mut text, &run.pieces);
    }
    text.push_str(" Z");
    text
}

/// A whole ellipse as a subpath: `U` from 0 to 360 degrees.
fn ellipse_text([cx, cy, rx, ry]: [f64; 4]) -> String {
    format!("U {} {} {} {} 0 360", num(cx), num(cy), num(rx), num(ry))
}

/// The subpaths of a section that stroke or fill it as it is: a subpath for each run (closed with `Z` where it is), or its ellipse.
fn subpaths_of(sec: &Sec) -> Vec<String> {
    match &sec.body {
        Body::Runs(runs) => runs.iter().map(|r| run_text(r, true)).collect(),
        Body::Ellipse(e) => vec![ellipse_text(*e)],
    }
}

/// The subpath of a section that fills as one ring.
fn ring_of(sec: &Sec) -> String {
    match &sec.body {
        Body::Runs(runs) => ring_text(runs),
        Body::Ellipse(e) => ellipse_text(*e),
    }
}

/// A set of subpaths and the flags it ends with before `N`.
type Set = (Vec<String>, &'static str);

/// The sets where one set holds every filling section as subpaths: the sections that fill (with neither flag, or with `S` when none strokes), those that only stroke (`F`) and
/// those that are not shown (`F` and `S`).
fn plain_sets(secs: &[Sec]) -> Vec<Set> {
    let filled: Vec<&Sec> = secs.iter().filter(|s| s.fills()).collect();
    let fill_flag = if filled.iter().all(|s| s.class() == Class::FillOnly) { " S" } else { "" };
    vec![
        (filled.iter().flat_map(|s| subpaths_of(s)).collect(), fill_flag),
        (secs.iter().filter(|s| s.class() == Class::StrokeOnly).flat_map(subpaths_of).collect(), " F"),
        (secs.iter().filter(|s| s.class() == Class::Hidden).flat_map(subpaths_of).collect(), " F S"),
    ]
}

/// The second form, where a fill-only and a fill-and-stroke section are both there or a fillable section is several runs not all closed: one set holds every filling section as one
/// ring (`S`), another the runs of every section that strokes (`F`), and the sections that are not shown are the last (`F` and `S`).
fn ring_sets(secs: &[Sec]) -> Vec<Set> {
    vec![
        (secs.iter().filter(|s| s.fills()).map(ring_of).collect(), " S"),
        (secs.iter().filter(|s| s.strokes()).flat_map(subpaths_of).collect(), " F"),
        (secs.iter().filter(|s| s.class() == Class::Hidden).flat_map(subpaths_of).collect(), " F S"),
    ]
}

/// The sets an outline is written in, and whether they are the plain ones.
fn sets_of(secs: &[Sec]) -> (Vec<Set>, bool) {
    let mixed = secs.iter().any(|s| s.class() == Class::FillOnly) && secs.iter().any(|s| s.class() == Class::Both);
    let open_runs = secs.iter().any(|s| s.fills() && !s.fills_as_subpaths());
    if mixed || open_runs { (ring_sets(secs), false) } else { (plain_sets(secs), true) }
}

/// Whether the sections are in the order the plain sets put them in, the one the reader numbers them in: those that fill, then those that only stroke, then those not shown.
fn in_set_order(secs: &[Sec]) -> bool {
    let rank = |s: &Sec| match s.class() {
        Class::Both | Class::FillOnly => 0u8,
        Class::StrokeOnly => 1,
        Class::Hidden => 2,
    };
    secs.windows(2).all(|w| matches!(w, [a, b] if rank(a) <= rank(b)))
}

/// The outline of a new custom shape as the text of `draw:enhanced-path`, or the words of why it is not written (the shape then keeps a
/// rectangle for other programs and its rows as tier 2).
///
/// * **Sets.** A section with neither flag, a section with `NoLine` and one with `NoFill` or `NoShow` each go in a set of their own kind: the sections that fill in one set
///   (with `S` when none of them strokes), the ones that only stroke in a set with `F`, and the ones not shown in a set with `F` and `S`; a section of runs is a subpath for each run.
///   Where a fill-only and a fill-and-stroke section are both there, or a section that fills is several runs not all closed, the fill would no longer match with separate sets: one
///   set holds every section that fills as one ring (`S`) and the next the runs of every section that strokes (`F`).
/// * **Rows.** `MoveTo` and `LineTo`, as `Geometry` rows have been written, and `RelMoveTo` and `RelLineTo`, whose values are shares of the frame; `PolylineTo` as an `L` for each vertex of
///   its `A` cell's `POLYLINE` and one for its end, drawn exactly at the size written (a vertex is a share of the frame or a length by the constructor's two types, and each counts as a row;
///   a row whose `A` cell holds no such constructor is refused); `ArcTo` and `EllipticalArcTo` with `C` 0 as `A` or `W` on the ellipse's box, drawn exactly at the size written; a section of one
///   `Ellipse` row as `U` where its axes are along the frame's and else as curves; curves in shares, turned arcs and splines as curves; an `InfiniteLine`, alone or beside other rows, as what of
///   its line is on the page, where the page is known. Any other row is refused.
/// * **Coordinates.** A share of the frame (`Width*k`) as that share, and the value of a row of shares; a formula that names another cell or calls a function as its value at the
///   size written; any other cell is refused, as the equation is not written yet. The end (`X`, `Y`) of a `PolylineTo` row that holds a length with no formula of its own is that length at the
///   size written, as its vertices that are lengths are.
///
/// The reader makes a section of each subpath; whether it gives back the model's own sections is [`NewOutline::reader_form`].
pub(crate) fn new_outline(sheet: &Sheet) -> Result<NewOutline, &'static str> {
    outline_at(sheet, Size::of(sheet))
}

/// [`new_outline`] of a shape that stands as `window` says: an `InfiniteLine` row is written as what of its line is on the page (the table).
pub(crate) fn new_outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    outline_at(sheet, Size { page: window, ..Size::of(sheet) })
}

/// **The path that draws what a sheet's `Geometry` rows draw now** (the figure a group draws itself, `groups::Face`): [`new_outline`]'s, but each coordinate the share of the frame
/// its value is, whatever its formula (a constant, or a formula of the size that is no share, as `Height-(Height)`): the element is drawn by other programs, and the rows themselves ride in the
/// group's entry of DiaCraft's document file, so nothing reads them back from this path. Its `reader_form` is false.
pub(crate) fn drawn_outline(sheet: &Sheet) -> Result<NewOutline, &'static str> {
    let mut outline = outline_at(sheet, Size { by_value: true, ..Size::of(sheet) })?;
    outline.reader_form = false;
    Ok(outline)
}

/// **The outline a plain element written anew as a custom shape takes** (the bullet on flips, item 2): [`new_outline`]'s, or [`drawn_outline`]'s where it has none, of a shape that stands as
/// `window` says, so that a line with no end is written as what of it is on the page (`None`: no such line is written).
pub(crate) fn outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    let size = Size { page: window, ..Size::of(sheet) };
    outline_at(sheet, size)
        .or_else(|_| outline_at(sheet, Size { by_value: true, ..size }).map(|outline| NewOutline { reader_form: false, ..outline }))
}

/// [`new_outline`] at `size`.
fn outline_at(sheet: &Sheet, size: Size) -> Result<NewOutline, &'static str> {
    let sections = geometry_sections(sheet);
    if sections.is_empty() {
        return Err("a custom shape with no geometry");
    }
    let mut rows = 0usize;
    let mut secs: Vec<Sec> = Vec::new();
    for (at, section) in sections.iter().enumerate() {
        if at >= MOST_SUBPATHS {
            return Err(WORDS_TOO_MANY);
        }
        parse_section(section, at, &size, &mut rows, &mut secs)?;
    }
    // A rounded shape's corners are drawn in the path (the bullet on flips, item 2), by the radius its `Rounding` cell holds.
    let rounding = sheet.cell("Rounding").and_then(|c| c.value.as_ref()?.number()).filter(|r| r.is_finite() && *r > 0.0);
    if let (Some(radius), Some(w), Some(h)) = (rounding, size.w, size.h) {
        for sec in &mut secs {
            round_section(sec, radius, (w, h));
        }
    }
    let (sets, plain) = sets_of(&secs);
    let subpaths: usize = sets.iter().map(|(s, _)| s.len()).sum();
    if subpaths > MOST_SUBPATHS {
        return Err(WORDS_TOO_MANY);
    }
    let mut path = String::new();
    for (parts, flags) in &sets {
        if parts.is_empty() {
            continue;
        }
        if !path.is_empty() {
            path.push(' ');
        }
        path.push_str(&parts.join(" "));
        path.push_str(flags);
        path.push_str(" N");
    }
    if path.is_empty() {
        return Err("an outline with no row");
    }
    // A reader takes an attribute of at most this many bytes. A longer path of polylines is not written, and its shape keeps the rectangle; an outline of other rows is written as before.
    let polylines = || sections.iter().any(|s| s.rows.iter().any(|r| r.row_type.as_deref() == Some("PolylineTo")));
    if path.len() > diacraft_container::limits::MAX_XML_ATTR_BYTES && polylines() {
        return Err(WORDS_TOO_MANY);
    }
    let reader_form = plain && in_set_order(&secs) && secs.iter().all(|s| s.reproduced);
    let numbered = sections.iter().enumerate().all(|(at, s)| s.ix.is_some_and(|ix| usize::try_from(ix).ok() == Some(at)));
    // (As many subpaths as sections, none of a section more than one: each is one.)
    let aligned = plain
        && numbered
        && in_set_order(&secs)
        && secs.len() == sections.len()
        && subpaths == secs.len()
        && secs.iter().all(|s| s.runs().len() <= 1);
    Ok(NewOutline { path, subpaths, reader_form, rows, aligned })
}

/// A glue point's coordinate as a share of the frame: the share its formula says (`0`, `Width`, `Width*k`), or, for any other cell, **its value** over the shape's size along the axis (CPDOUBLE.ODG:
/// a point a doubling put on a curve is `PNTX(POINTALONGPATH(...))`, a point on a straight edge of a shape whose corners are lengths is a length, and another program keeps such a point where
/// it stands, not by the formula; the formula rides in DiaCraft's data and the value is where the glue point is). `None` when the value is no number or the size no length.
fn glue_share(cell: Option<&Cell>, axis: &str, size: Option<f64>) -> Option<f64> {
    share_of(cell, axis).or_else(|| {
        let value = cell?.value.as_ref()?.number().filter(|n| n.is_finite())?;
        size.map(|s| value / s).filter(|share| share.is_finite())
    })
}

/// The connection points of a new custom shape as its geometry's own glue points (the case of rows that are not the four standard ones):
/// `draw:glue-points`, every row of the `Connection` section from row 0 in row order, in the view box `0 0 21600 21600` (a share *s* of the width is
/// 21600 *s*, of the height 21600 (1 − *s*)), and `draw:glue-point-leaving-directions` from `DirX` and `DirY` (degrees clockwise as seen from the x axis, as the reader reads
/// them) when every row has a way out. `None` when the rows are not `IX` 0, 1, 2, ... in order (the reader would not number them as the model does), or a coordinate is no
/// number. A coordinate in the forms DiaCraft's basic shapes use (the constant 0, `Width`, `Width*k`, and the same of `Height`) is written as that share, which LibreOffice keeps
/// when the frame is resized; any other is written from its value ([`glue_share`]), the share of the frame it stands at now, with its formula carried in DiaCraft's data.
pub(crate) fn glue_points_text(sheet: &Sheet) -> Option<(String, Option<String>)> {
    glue_points_listed(&glue_points_of(sheet)?)
}

/// The text of `draw:glue-points` and, when every point has a way out, of `draw:glue-point-leaving-directions` for `list` ([`glue_points_text`]); `None` when a place is out of range.
pub(crate) fn glue_points_listed(list: &[GluePoint]) -> Option<(String, Option<String>)> {
    let mut points = String::new();
    let mut angles = String::new();
    let mut every_way = true;
    for point in list {
        let (px, py) = (point.x * 21600.0, (1.0 - point.y) * 21600.0);
        if !within(px) || !within(py) {
            return None;
        }
        if !points.is_empty() {
            points.push(' ');
        }
        points.push_str(&format!("{} {}", num(px), num(py)));
        let Some((dx, dy)) = point.way else {
            every_way = false;
            continue;
        };
        // The angle the reader reads back as this way out: its unit vector with y flipped (`read::custom::listed_glue`).
        let degrees = (-dy).atan2(dx).to_degrees().rem_euclid(360.0);
        if !angles.is_empty() {
            angles.push(' ');
        }
        angles.push_str(&num(degrees));
    }
    Some((points, every_way.then_some(angles)))
}

/// A connection point as a glue point says it: its place as a share of the frame (`x` from the left, `y` from the bottom) and the way out its `DirX` and `DirY` give, `None` for none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GluePoint {
    pub x: f64,
    pub y: f64,
    pub way: Option<(f64, f64)>,
}

/// The most rows of a `Connection` section a save writes as glue points of the file (the engine's doubling stops at 256, a snap reads 256): a longer section is carried in DiaCraft's data
/// alone.
pub(crate) const MOST_GLUE_POINTS: usize = 4096;

/// The rows of the shape's `Connection` section as glue points, in row order: `None` when it has none, has more than [`MOST_GLUE_POINTS`], is not numbered `IX` 0, 1, 2, ... in order
/// with none deleted, or holds a coordinate that is no number (see [`glue_share`]).
pub(crate) fn glue_points_of(sheet: &Sheet) -> Option<Vec<GluePoint>> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
    if section.rows.is_empty() || section.rows.len() > MOST_GLUE_POINTS {
        return None;
    }
    let size = Size::of(sheet);
    let mut out = Vec::with_capacity(section.rows.len());
    for (k, row) in section.rows.iter().enumerate() {
        if row.ix != u32::try_from(k).ok() || row.del {
            return None;
        }
        let x = glue_share(row.cells.get("X"), "Width", size.w)?;
        // A line has a length and no height: a place on it is at the middle of its height, which has no length to say it in.
        let on_the_line = size.w.is_some() && size.h.is_none() && number(row, "Y") == Some(0.0);
        let y = if on_the_line { 0.5 } else { glue_share(row.cells.get("Y"), "Height", size.h)? };
        let (dx, dy) = (number(row, "DirX").unwrap_or(0.0), number(row, "DirY").unwrap_or(0.0));
        out.push(GluePoint { x, y, way: (dx != 0.0 || dy != 0.0).then_some((dx, dy)) });
    }
    Some(out)
}

/// `draw:escape-direction` for a way out: `left`, `right`, `up` or `down` along an axis, `auto` for none or any other way.
fn escape_direction(way: Option<(f64, f64)>) -> &'static str {
    match way {
        Some((dx, dy)) if dy == 0.0 && dx < 0.0 => "left",
        Some((dx, dy)) if dy == 0.0 && dx > 0.0 => "right",
        Some((dx, dy)) if dx == 0.0 && dy > 0.0 => "up",
        Some((dx, dy)) if dx == 0.0 && dy < 0.0 => "down",
        _ => "auto",
    }
}

/// How a shape's frame stands to the page and the box LibreOffice measures its glue points in: the shape's size, its turn and mirrors as the model has them
/// (`Angle`, `FlipX`, `FlipY`), and the box ([`crate::read::Boxed`]), which is what the reader places a `draw:glue-point` with ([`crate::read::Place`]). LibreOffice places such a point in the
/// page's axes, from the box the shape takes up on the page, so a turned or mirrored shape's point is written there and not at its share of its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlueFrame {
    pub place: crate::read::Place,
    pub size: (f64, f64),
}

impl GlueFrame {
    /// The frame of `sheet`, whose glue points LibreOffice measures in `boxed`: `None` for a size that is no length above 0.
    pub(crate) fn of(sheet: &Sheet, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        let size = Size::of(sheet);
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        let place =
            crate::read::Place { angle: number("Angle").unwrap_or(0.0), flip: (number("FlipX") == Some(1.0), number("FlipY") == Some(1.0)), boxed };
        Some(GlueFrame { place, size: (size.w?, size.h?) })
    }

    /// The frame of a line (`draw:line`) whose page pose is `turn`, whose points LibreOffice measures in the box of its two ends on the page ([`crate::read::Boxed::Line`]): the length of the
    /// line and a height that may be 0. `None` for a line of no length.
    ///
    /// A turn within [`super::own::NO_TURN`] of a quarter turn is that quarter turn: the model may hold an angle at nine places, and an upright line must have a box with no width. With the
    /// rounding left in, the box gets a width that small and the point gets a share of it, which says nothing and may have either sign.
    pub(crate) fn of_line(sheet: &Sheet, turn: super::own::PageTurn) -> Option<GlueFrame> {
        use std::f64::consts::FRAC_PI_2;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        let quarter = (turn.angle / FRAC_PI_2).round() * FRAC_PI_2;
        let angle = if (turn.angle - quarter).abs() <= super::own::NO_TURN { quarter } else { turn.angle };
        let place = crate::read::Place { angle, flip: turn.mirrors(), boxed: crate::read::Boxed::Line };
        Some(GlueFrame { place, size: (Size::of(sheet).w?, number("Height").filter(|h| *h > 0.0).unwrap_or(0.0)) })
    }

    /// [`GlueFrame::of`] for a shape whose page pose is `turn` (the elements are in the page's axes, so a member of a turned or flipped group is placed by its turn and
    /// flips on the page and not by its own cells).
    pub(crate) fn on_page(sheet: &Sheet, turn: super::own::PageTurn, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        let mut frame = GlueFrame::of(sheet, boxed)?;
        frame.place.angle = turn.angle;
        frame.place.flip = turn.mirrors();
        Some(frame)
    }

    /// Whether the shape is turned or mirrored in the model, or its box is not its frame's: the points are then written in the page's axes.
    pub(crate) fn turned(&self) -> bool {
        !self.place.is_own()
    }
}

/// The attributes of a `draw:glue-point` element for `point`, in LibreOffice's own form: `draw:id`, `svg:x` and `svg:y` as lengths in centimetres from the
/// centre of the box LibreOffice measures them in with no `draw:align` (a share *s* of the box from its centre is 10*s* cm; `y` runs down the page), and `draw:escape-direction`.
/// **For a shape turned or mirrored on the page the box and the axes are the page's**: the point is the one the reader's mapping takes back to the point's place in the
/// frame ([`crate::read::Place::page_share`]), and its way out is the page's own direction ([`crate::read::Place::page_direction`]). `None` when a length is not in range, or the frame
/// has no box to say a place in.
pub(crate) fn glue_point_attributes(id: usize, point: &GluePoint, frame: &GlueFrame) -> Option<[(&'static str, String); 4]> {
    let (x, y, way) = if frame.turned() {
        let (w, h) = frame.size;
        let (sx, sy) = frame.place.page_share((point.x * w, point.y * h), frame.size)?;
        (10.0 * sx, 10.0 * sy, point.way.map(|d| frame.place.page_direction(d)))
    } else {
        // The shape's own frame is the page's: a share of the frame from its centre, y down. A way out is the page's own too (the identity of the reader's mapping).
        (10.0 * (point.x - 0.5), 10.0 * (0.5 - point.y), point.way)
    };
    if !within(x) || !within(y) {
        return None;
    }
    Some([
        ("id", id.to_string()),
        ("x", format!("{}cm", num(x))),
        ("y", format!("{}cm", num(y))),
        ("escape-direction", escape_direction(way).to_owned()),
    ])
}

/// `draw:modifiers` with the values at `changes` (place and value) replaced, the others as they were written.
pub(crate) fn modifiers_text(old: &str, changes: &[(usize, f64)]) -> Result<String, &'static str> {
    let mut tokens: Vec<String> = old.split_ascii_whitespace().map(str::to_owned).collect();
    for &(at, value) in changes {
        let slot = tokens.get_mut(at).ok_or("a modifier the file does not list (a handle that names a modifier past the list)")?;
        if !within(value) {
            return Err(WORDS_RANGE);
        }
        *slot = num(value);
    }
    // What is kept as the file wrote it must be what the reader reads as a number, or the save is a text the reader refuses.
    if tokens.iter().any(|t| !crate::read::readback::reads(Ns::Draw, "modifiers", t)) {
        return Err(WORDS_MODIFIER_TEXT);
    }
    Ok(tokens.join(" "))
}

/// The words of the refusal of a `draw:modifiers` that holds a modifier the reader reads as 0 (it is not a number) beside one the save writes.
const WORDS_MODIFIER_TEXT: &str = "a modifier of the file that is not a number is kept as it is written only when no other modifier is written (it reads as 0, and the text would not read back)";

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{CellName, Value};

    use super::*;

    fn row(kind: &str, cells: &[(&str, &str, Option<&str>)]) -> Arc<Row> {
        let mut r = Row { row_type: Some(Arc::from(kind)), ..Row::default() };
        for (name, value, formula) in cells {
            let cell = match formula {
                Some(f) => Cell::read(Some(f), Some(value), None, None, &mut 1_000),
                None => Cell::constant(Value::from_text(value)),
            };
            r.cells.insert(CellName::new(name), cell);
        }
        Arc::new(r)
    }

    fn sheet(rows: Vec<Arc<Row>>) -> Sheet {
        let mut s = Sheet::default();
        let mut section = Section::new("Geometry", Some(0));
        for r in rows {
            section.rows.push(r);
        }
        s.sections.push(Arc::new(section));
        s
    }

    fn rel(kind: &str, x: &str, y: &str) -> Arc<Row> {
        row(kind, &[("X", x, None), ("Y", y, None)])
    }

    const VB: ViewBox = ViewBox { left: 0.0, top: 0.0, width: 1000.0, height: 1000.0 };

    #[test]
    fn text_area_maps_the_pin_and_both_extents_and_leaves_unsupported_blocks_in_their_cells() {
        let mut sheet = Sheet::default();
        let put = |s: &mut Sheet, name: &str, value: &str| {
            s.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
        };
        for (name, value) in
            [("TxtAngle", "0.5"), ("Width", "1"), ("Height", "4"), ("TxtPinX", "0.25"), ("TxtPinY", "2"), ("TxtWidth", "3"), ("TxtHeight", "1")]
        {
            put(&mut sheet, name, value);
        }
        assert_eq!(rotated_text_area(&sheet).as_deref(), Some("-27000 8100 37800 13500"));
        put(&mut sheet, "Width", "0");
        assert_eq!(rotated_text_area(&sheet), None);
        put(&mut sheet, "Width", "1e-30");
        assert_eq!(rotated_text_area(&sheet), None);
        put(&mut sheet, "Width", "1");
        put(&mut sheet, "TxtLocPinX", "1");
        assert_eq!(rotated_text_area(&sheet), None);
        put(&mut sheet, "TxtLocPinX", "1.5");
        put(&mut sheet, "TxtHeight", "-1");
        assert_eq!(rotated_text_area(&sheet), None);
    }

    #[test]
    fn a_polygon_gives_integer_points_in_its_view_box_and_leaves_its_closing_row_out() {
        // `0,0 1000,0 500,1000` read as (0, 1), (1, 1), (0.5, 0) and a closing row to (0, 1).
        let s = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.5", "0"), rel("RelLineTo", "0", "1")]);
        assert_eq!(points_text(&s, &VB, true).unwrap(), "0,0 1000,0 500,1000");
        assert_eq!(points_text(&s, &VB, false).unwrap(), "0,0 1000,0 500,1000 0,0", "a polyline keeps its last point");
        let moved = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.25", "0.25"), rel("RelLineTo", "0", "1")]);
        assert_eq!(points_text(&moved, &VB, true).unwrap(), "0,0 1000,0 250,750");
        let off_grid = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "0.3333333", "0")]);
        assert!(points_text(&off_grid, &VB, true).unwrap_err().contains("integer grid"));
        assert!(points_text(&sheet(vec![rel("RelMoveTo", "0", "0"), rel("LineTo", "1", "1")]), &VB, true).is_err());
    }

    #[test]
    fn a_path_is_m_l_c_q_and_z_and_a_closed_section_closes() {
        let square = sheet(vec![
            rel("RelMoveTo", "0", "1"),
            rel("RelLineTo", "1", "1"),
            rel("RelLineTo", "1", "0"),
            rel("RelLineTo", "0", "0"),
            rel("RelLineTo", "0", "1"),
        ]);
        assert_eq!(path_text(&square, &VB).unwrap(), "M 0 0 L 1000 0 L 1000 1000 L 0 1000 Z");
        // Five points (the fifth added): the section still closes where it began.
        let five = sheet(vec![
            rel("RelMoveTo", "0", "1"),
            rel("RelLineTo", "1", "1"),
            rel("RelLineTo", "1", "0"),
            rel("RelLineTo", "0.5", "-0.25"),
            rel("RelLineTo", "0", "0"),
            rel("RelLineTo", "0", "1"),
        ]);
        assert_eq!(path_text(&five, &VB).unwrap(), "M 0 0 L 1000 0 L 1000 1000 L 500 1250 L 0 1000 Z");
        let curve = sheet(vec![
            rel("RelMoveTo", "0", "0"),
            row("RelCubBezTo", &[("X", "1", None), ("Y", "1", None), ("A", "0.25", None), ("B", "0", None), ("C", "0.75", None), ("D", "1", None)]),
        ]);
        let mut open = curve.clone();
        Arc::make_mut(&mut open.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
        assert_eq!(path_text(&open, &VB).unwrap(), "M 0 1000 C 250 1000 750 0 1000 0");
        assert!(
            path_text(&curve, &VB).unwrap_err().contains("fill flag"),
            "an open section that is not marked unfilled is not what the reader would read"
        );
        let arc = sheet(vec![rel("RelMoveTo", "0", "0"), rel("RelEllipticalArcTo", "1", "1")]);
        assert!(path_text(&arc, &VB).is_err(), "an arc is not written");
    }

    #[test]
    fn dia_craft_s_rectangle_and_ellipse_are_written_as_give_them() {
        let w = |k: &str| (k.to_owned(), format!("Width*{k}"));
        let _ = w;
        // MoveTo (0, 0), LineTo (Width, 0), (Width, Height), (0, Height), (0, 0).
        let cell = |v: &'static str, f: Option<&'static str>| (v, f);
        let at = |x: (&'static str, Option<&'static str>), y: (&'static str, Option<&'static str>)| row("", &[("X", x.0, x.1), ("Y", y.0, y.1)]);
        let mut rows = vec![
            at(cell("0", None), cell("0", None)),
            at(cell("1.5", Some("Width")), cell("0", None)),
            at(cell("1.5", Some("Width")), cell("1", Some("Height"))),
            at(cell("0", None), cell("1", Some("Height"))),
            at(cell("0", None), cell("0", None)),
        ];
        for (i, r) in rows.iter_mut().enumerate() {
            Arc::make_mut(r).row_type = Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" }));
        }
        assert_eq!(enhanced_path(&sheet(rows)).unwrap(), "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
        let ellipse = row(
            "Ellipse",
            &[
                ("X", "0.75", Some("Width*0.5")),
                ("Y", "0.5", Some("Height*0.5")),
                ("A", "1.5", Some("Width")),
                ("B", "0.5", Some("Height*0.5")),
                ("C", "0.75", Some("Width*0.5")),
                ("D", "1", Some("Height")),
            ],
        );
        assert_eq!(enhanced_path(&sheet(vec![ellipse.clone()])).unwrap(), "U 10800 10800 10800 10800 0 360 N");
        // A row in another form (a `Rel` row, an arc, a formula the forms do not cover) is tier 2.
        assert!(enhanced_path(&sheet(vec![rel("RelMoveTo", "0", "0")])).is_err());
        let odd = row("MoveTo", &[("X", "0.3", Some("Width*0.2+0.1 in")), ("Y", "0", None)]);
        assert!(enhanced_path(&sheet(vec![odd])).is_err());
        assert!(enhanced_path(&Sheet::default()).is_err());
    }

    /// A sheet of one move row at the share (`x`, `y`) of the frame.
    fn one_point(x: &str, y: &str) -> Sheet {
        sheet(vec![rel("RelMoveTo", x, y)])
    }

    #[test]
    fn a_polygon_of_one_point_keeps_it_and_a_point_that_is_off_the_grid_by_no_more_than_a_millionth_of_the_view_box_is_on_it() {
        // One row is its own last: the closing row is only left out where there is a first row to go back to.
        assert_eq!(points_text(&one_point("0", "1"), &VB, true).unwrap(), "0,0");
        // 500.0001 is a tenth of a thousandth off 500: inside the tolerance of a millionth of 1,000; 500.002 is two thousandths off: outside it.
        assert_eq!(points_text(&one_point("0.5000001", "0"), &VB, false).unwrap(), "500,1000");
        assert!(points_text(&one_point("0.500002", "0"), &VB, false).is_err());
        assert_eq!(points_text(&one_point("0", "0.9999999"), &VB, false).unwrap(), "0,0");
        assert!(points_text(&one_point("0", "0.999998"), &VB, false).is_err());
    }

    #[test]
    fn each_of_the_four_conditions_of_a_point_refuses_it_alone() {
        // x off the grid and y on it, and the reverse; x or y past a thousand million million with the other on the grid.
        assert!(points_text(&one_point("0.0005", "0"), &VB, false).unwrap_err().contains("integer grid"));
        assert!(points_text(&one_point("0", "0.9995"), &VB, false).unwrap_err().contains("integer grid"));
        assert!(points_text(&one_point("2000000000000", "1"), &VB, false).is_err(), "x of 2e15");
        assert!(points_text(&one_point("0", "-1999999999999"), &VB, false).is_err(), "y of 2e15");
        // The limit is 1e15 itself, which is allowed.
        assert_eq!(points_text(&one_point("1000000000000", "1"), &VB, false).unwrap(), "1000000000000000,0");
        assert_eq!(points_text(&one_point("0", "-999999999999"), &VB, false).unwrap(), "0,1000000000000000");
    }

    #[test]
    fn a_point_exactly_the_tolerance_off_the_grid_is_on_it() {
        // A view box 500,000 wide: the tolerance is 0.5, and a point at 0.5 is exactly that far from the grid (rounding goes to 1).
        let wide = ViewBox { left: 0.5, top: 0.5, width: 500_000.0, height: 500_000.0 };
        assert_eq!(1e-6 * wide.width.max(wide.height), 0.5);
        assert_eq!(points_text(&one_point("0", "1"), &wide, false).unwrap(), "1,1", "x and y at 0.5 are on the grid at the tolerance");
        let tall = ViewBox { left: 0.5, top: 0.0, width: 500_000.0, height: 500_000.0 };
        assert_eq!(points_text(&one_point("0", "1"), &tall, false).unwrap(), "1,0", "x alone, at the tolerance");
        let flat = ViewBox { left: 0.0, top: 0.5, width: 500_000.0, height: 500_000.0 };
        assert_eq!(points_text(&one_point("0", "1"), &flat, false).unwrap(), "0,1", "y alone, at the tolerance");
    }

    #[test]
    fn a_path_writes_quadratic_curves_and_goes_back_to_its_start_in_the_middle_without_closing_there() {
        let mut quad =
            sheet(vec![rel("RelMoveTo", "0", "0"), row("RelQuadBezTo", &[("X", "1", None), ("Y", "1", None), ("A", "0.5", None), ("B", "0", None)])]);
        Arc::make_mut(&mut quad.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
        assert_eq!(path_text(&quad, &VB).unwrap(), "M 0 1000 Q 500 1000 1000 0");
        // A section that passes its first point, goes on, and ends elsewhere: its lines are lines and it does not close at the pass, nor at its end.
        let mut loopy = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0", "1"), rel("RelLineTo", "1", "0")]);
        Arc::make_mut(&mut loopy.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
        assert_eq!(path_text(&loopy, &VB).unwrap(), "M 0 0 L 1000 0 L 0 0 L 1000 1000");
        // A section whose first row is a line has no first point.
        assert_eq!(path_text(&sheet(vec![rel("RelLineTo", "0", "1")]), &VB).unwrap_err(), WORDS_FORM);
        assert_eq!(path_text(&sheet(vec![rel("RelLineTo", "0", "1"), rel("RelLineTo", "1", "1")]), &VB).unwrap_err(), WORDS_FORM);
    }

    #[test]
    fn a_custom_shape_path_of_one_point_is_a_move_and_one_of_two_is_open() {
        let at = |kind: &str, x: (&str, Option<&str>), y: (&str, Option<&str>)| row(kind, &[("X", x.0, x.1), ("Y", y.0, y.1)]);
        let (zero, wide, high) = (("0", None), ("1.5", Some("Width")), ("1", Some("Height")));
        assert_eq!(enhanced_path(&sheet(vec![at("MoveTo", zero, zero)])).unwrap(), "M 0 21600 N");
        assert_eq!(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", wide, high)])).unwrap(), "M 0 21600 L 21600 0 N");
    }

    /// A coordinate or a modifier past 1e15, or that is not a number, is refused in words, and each of a point's two numbers
    /// is looked at by itself, in a path, in a custom shape's path and in a modifier; 1e15 itself is written, whole.
    #[test]
    fn a_coordinate_or_a_modifier_past_what_is_written_is_refused_each_number_by_itself() {
        let range = |r: Result<String, &'static str>| assert!(r.as_ref().is_err_and(|w| w.contains("too large to write")), "{r:?}");
        for (x, y) in [("1e300", "0"), ("0", "1e300"), ("-1e300", "0"), ("0", "-1e300")] {
            range(path_text(&sheet(vec![rel("RelMoveTo", x, y)]), &VB));
        }
        let curve = |a: &str, b: &str, c: &str, d: &str| {
            sheet(vec![
                rel("RelMoveTo", "0", "0"),
                row("RelCubBezTo", &[("X", "1", None), ("Y", "1", None), ("A", a, None), ("B", b, None), ("C", c, None), ("D", d, None)]),
            ])
        };
        for control in [("1e300", "0", "0", "0"), ("0", "1e300", "0", "0"), ("0", "0", "1e300", "0"), ("0", "0", "0", "1e300")] {
            range(path_text(&curve(control.0, control.1, control.2, control.3), &VB));
        }
        let at = |kind: &str, x: (&str, Option<&str>), y: (&str, Option<&str>)| row(kind, &[("X", x.0, x.1), ("Y", y.0, y.1)]);
        let (zero, huge) = (("0", None), ("1", Some("Width*1e300")));
        range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", huge, zero)])));
        range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", zero, ("1", Some("Height*1e300")))])));
        range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", ("1", Some("Width*1e12")), zero)])));
        assert_eq!(
            enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", ("1", Some("Width*1e10")), zero)])).unwrap(),
            "M 0 21600 L 216000000000000 21600 N"
        );
        for bad in [f64::NAN, f64::INFINITY, 1e300, -1e16] {
            assert!(modifiers_text("1 2", &[(1, bad)]).is_err_and(|w| w.contains("too large to write")), "{bad}");
        }
        assert_eq!(modifiers_text("1 2", &[(1, 1e15)]).unwrap(), "1 1000000000000000");
        assert_eq!(modifiers_text("1 2", &[(1, -1e15)]).unwrap(), "1 -1000000000000000");
    }

    #[test]
    fn modifiers_are_replaced_in_their_places_and_the_rest_is_as_written() {
        assert_eq!(modifiers_text("5400 -10 7", &[(1, 2700.0)]).unwrap(), "5400 2700 7");
        assert_eq!(modifiers_text("0.5", &[(0, 0.25)]).unwrap(), "0.25");
        assert!(modifiers_text("1", &[(3, 1.0)]).is_err());
        // A modifier of the file that is no number is read as 0 with a warning, and kept as written it is a text the reader refuses: a save that writes another modifier
        // beside it is refused in words, and not given to the check of the bytes (the fuzz target found it with a handle's drag on a file that held an `x`).
        let refused = modifiers_text("5400 16200 x", &[(0, 0.0)]);
        assert!(refused.as_ref().is_err_and(|w| w.contains("is not a number")), "{refused:?}");
        assert_eq!(modifiers_text("5400 16200 x", &[(2, 3.0)]).unwrap(), "5400 16200 3", "the one that is no number is written over");
        assert_eq!(modifiers_text("5400 1e3 .5 -2", &[(0, 1.0)]).unwrap(), "1 1e3 .5 -2", "any text the reader reads as a number is kept as written");
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(0.1 + 0.2), "0.3");
        assert_eq!(num(250.0), "250");
    }

    // ---- the outline of a new custom shape: sets and arcs ---------------------------------------------------------------------------------

    /// A sheet 2 by 1 inches whose `Geometry` sections are `sections`: the frame the arcs and the coordinates that are values are worked out in.
    fn framed(sections: Vec<Section>) -> Sheet {
        let mut s = Sheet::default();
        for (name, v) in [("Width", "2"), ("Height", "1")] {
            s.cells.insert(CellName::new(name), Cell::read(None, Some(v), Some("IN"), None, &mut 1_000));
        }
        for g in sections {
            s.sections.push(Arc::new(g));
        }
        s
    }

    /// A `Geometry` section `ix` with the flags `flags` set (constants of 1) and rows of the shares given: (`kind`, x, y), x and y each a share of the frame in eighths.
    fn eighths(ix: u32, flags: &[&str], rows: &[(&str, u32, u32)]) -> Section {
        let share = |axis: &str, size: f64, n: u32| match n {
            0 => (String::from("0"), None),
            8 => (size.to_string(), Some(axis.to_owned())),
            n => ((f64::from(n) / 8.0 * size).to_string(), Some(format!("{axis}*{}", f64::from(n) / 8.0))),
        };
        let mut section = Section::new("Geometry", Some(ix));
        for f in flags {
            section.cells.insert(CellName::new(f), Cell::constant(Value::from_text("1")));
        }
        for (i, (kind, x, y)) in rows.iter().enumerate() {
            let (xv, xf) = share("Width", 2.0, *x);
            let (yv, yf) = share("Height", 1.0, *y);
            let mut r = Row { row_type: Some(Arc::from(*kind)), ix: Some(u32::try_from(i + 1).unwrap()), ..Row::default() };
            r.cells.insert(CellName::new("X"), Cell::read(xf.as_deref(), Some(&xv), Some("IN"), None, &mut 1_000));
            r.cells.insert(CellName::new("Y"), Cell::read(yf.as_deref(), Some(&yv), Some("IN"), None, &mut 1_000));
            section.rows.push(Arc::new(r));
        }
        section
    }

    const SQUARE: [(&str, u32, u32); 5] = [("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 8, 8), ("LineTo", 0, 8), ("LineTo", 0, 0)];
    const LINE: [(&str, u32, u32); 2] = [("MoveTo", 0, 4), ("LineTo", 8, 4)];

    #[test]
    fn a_formula_that_names_another_cell_or_a_function_is_told_from_a_share_and_from_a_length_beside_the_size() {
        let cell = |f: &str| Cell::read(Some(f), Some("1"), Some("IN"), None, &mut 1_000);
        for named in ["MIN(Width,Height)*0.1", "Width*0.5+Height*0.1", "Width-User.Radius", "Sheet.5!Width", "ABS(Width)", "Height*0.5", "Width[2]"] {
            assert!(names_another(&cell(named), "Width"), "{named}");
        }
        for own in ["Width", "Width*0.5", "Width*0.5+0.25", "-Width*2+0.1 in", "0.3", "(Width+1)/2"] {
            assert!(!names_another(&cell(own), "Width"), "{own}");
        }
        assert!(names_another(&cell("Width*0.5"), "Height"), "the other axis's size is another cell");
        assert!(!names_another(&Cell::constant(Value::from_text("1")), "Width"), "a constant names nothing");
        assert!(!names_another(&cell("(("), "Width"), "a formula that does not parse is not one that names another cell");
    }

    #[test]
    fn a_bow_and_three_points_make_the_circle_and_the_ellipse_the_arc_is_drawn_on() {
        // From (0, 0.5) to (2, 0.5) with the bow -0.5 (to the left of the way, clockwise), 0.5 (to the right, counterclockwise) and 0 (a chord).
        let (centre, radii, ccw) = sagitta_circle((0.0, 0.5), (2.0, 0.5), -0.5).unwrap();
        assert!((centre.0 - 1.0).abs() < 1e-12 && (centre.1 + 0.25).abs() < 1e-12 && radii == (1.25, 1.25) && !ccw, "{centre:?} {radii:?}");
        let (centre, radii, ccw) = sagitta_circle((0.0, 0.5), (2.0, 0.5), 0.5).unwrap();
        assert!((centre.0 - 1.0).abs() < 1e-12 && (centre.1 - 1.25).abs() < 1e-12 && radii == (1.25, 1.25) && ccw, "{centre:?}");
        assert!(sagitta_circle((0.0, 0.5), (2.0, 0.5), 0.0).is_none());
        assert!(sagitta_circle((0.0, 0.5), (2.0, 0.5), 1e-10).is_none(), "a bow of a thousand-millionth of the chord is a chord");
        assert!(sagitta_circle((1.0, 1.0), (1.0, 1.0), 0.5).is_none(), "no chord");
        assert!(sagitta_circle((0.0, 0.0), (1.0, 0.0), f64::NAN).is_none());
        // A bow past half the chord: the arc is more than half a circle and its centre is on the side it bulges to.
        let (centre, _, ccw) = sagitta_circle((0.0, 0.0), (0.0, 1.0), -1.0).unwrap();
        assert!(centre.0 < 0.0 && !ccw, "{centre:?}");
        // The ellipse through three points of a half circle, and of a flat half ellipse whose ratio is 2.
        let (centre, radii, ccw) = ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), 1.0).unwrap();
        assert!((centre.0 - 1.0).abs() < 1e-12 && centre.1.abs() < 1e-12 && (radii.0 - 1.0).abs() < 1e-12 && (radii.1 - 1.0).abs() < 1e-12 && !ccw);
        let (centre, radii, ccw) = ellipse_through((0.0, 0.0), (1.0, 0.5), (2.0, 0.0), 2.0).unwrap();
        assert!((centre.0 - 1.0).abs() < 1e-12 && centre.1.abs() < 1e-12 && (radii.0 - 1.0).abs() < 1e-12 && (radii.1 - 0.5).abs() < 1e-12 && !ccw);
        let (_, _, ccw) = ellipse_through((2.0, 0.0), (1.0, 0.5), (0.0, 0.0), 2.0).unwrap();
        assert!(ccw, "the same arc the other way goes counterclockwise");
        // Three points on a line, two the same, and a ratio that is not a number: no ellipse.
        assert!(ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 2.0), 1.0).is_none());
        assert!(ellipse_through((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), 1.0).is_none());
        assert!(ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), f64::NAN).is_none());
    }

    #[test]
    fn a_new_outline_writes_a_set_for_each_kind_of_section_and_a_subpath_for_each_run() {
        // A closed square and an open line with `NoFill`.
        let o = new_outline(&framed(vec![eighths(0, &[], &SQUARE), eighths(1, &["NoFill"], &LINE)])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N M 0 10800 L 21600 10800 F N");
        assert_eq!((o.subpaths, o.rows, o.reader_form), (2, 7, true));
        // A section with no line is a set with `S`; one not shown is the last, with `F` and `S`; one that does not fill goes before it.
        let o = new_outline(&framed(vec![eighths(0, &["NoLine"], &SQUARE), eighths(1, &["NoFill"], &LINE), eighths(2, &["NoShow"], &LINE)])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z S N M 0 10800 L 21600 10800 F N M 0 10800 L 21600 10800 F S N");
        assert!(o.reader_form);
        // Sections that are not in the order of the sets are written in it, and are not what the reader numbers them as.
        let o = new_outline(&framed(vec![eighths(0, &["NoFill"], &LINE), eighths(1, &[], &SQUARE)])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N M 0 10800 L 21600 10800 F N");
        assert!(!o.reader_form);
        // One section of two open runs is a ring with `S` and its runs with `F`.
        let runs = [("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 8, 8), ("MoveTo", 0, 4), ("LineTo", 4, 4)];
        let o = new_outline(&framed(vec![eighths(0, &[], &runs)])).unwrap();
        assert_eq!(
            o.path,
            "M 0 21600 L 21600 21600 21600 0 L 0 10800 L 10800 10800 Z S N M 0 21600 L 21600 21600 21600 0 M 0 10800 L 10800 10800 F N"
        );
        assert_eq!((o.subpaths, o.reader_form), (3, false));
        // Runs that are all closed stay in the set as subpaths, and are not one section for the reader.
        let closed = [("MoveTo", 0, 0), ("LineTo", 4, 0), ("LineTo", 0, 0), ("MoveTo", 4, 4), ("LineTo", 8, 4), ("LineTo", 4, 4)];
        let o = new_outline(&framed(vec![eighths(0, &[], &closed)])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 10800 21600 0 21600 Z M 10800 10800 L 21600 10800 10800 10800 Z N");
        assert_eq!((o.subpaths, o.reader_form), (2, false));
        // A fill-only section beside one that fills and strokes: the ring set and the strokes.
        let o = new_outline(&framed(vec![eighths(0, &[], &SQUARE), eighths(1, &["NoLine"], &SQUARE)])).unwrap();
        assert_eq!(
            o.path,
            "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z S N M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z F N"
        );
        assert!(!o.reader_form);
    }

    #[test]
    fn a_section_is_what_the_reader_gives_back_only_in_the_forms_it_writes() {
        let sheet_of = |section: Section| framed(vec![section]);
        let plain = |section: Section| new_outline(&sheet_of(section)).unwrap().reader_form;
        assert!(plain(eighths(0, &[], &SQUARE)));
        assert!(plain(eighths(0, &["NoFill"], &LINE)));
        // One flag at most: a section with neither fill nor line is read as `NoShow`, and a hidden one with another flag as `NoShow` alone.
        assert!(!plain(eighths(0, &["NoFill", "NoLine"], &LINE)));
        assert!(!plain(eighths(0, &["NoShow", "NoFill"], &LINE)));
        // A section that is not numbered as the reader numbers it.
        assert!(!plain(eighths(1, &[], &SQUARE)));
        // A cell beside the flags, a formula on a flag, a flag that is not 0 or 1, and `NoSnap` that is 1: the reader gives none of them back.
        let with = |name: &str, formula: Option<&str>, value: &str| {
            let mut s = eighths(0, &[], &SQUARE);
            s.cells.insert(CellName::new(name), Cell::read(formula, Some(value), None, None, &mut 1_000));
            plain(s)
        };
        assert!(with("NoSnap", None, "0") && with("NoQuickDrag", None, "0"), "the two the reader never makes, at 0, are its default");
        assert!(!with("NoSnap", None, "1") && !with("Comment", None, "1") && !with("NoFill", Some("1-1"), "0") && !with("NoFill", None, "2"));
        // A row the reader gives back with another formula (`Width*1`, `Width*0`), a coordinate that is a value, an arc.
        let mut starred = eighths(0, &[], &SQUARE);
        let row = Arc::make_mut(starred.rows.get_mut(1).unwrap());
        row.cells.insert(CellName::new("X"), Cell::read(Some("Width*1"), Some("2"), Some("IN"), None, &mut 1_000));
        assert!(!plain(starred.clone()), "the reader reads `Width*1` back as `Width`");
        assert!(new_outline(&sheet_of(starred)).is_ok(), "and the path is still written");
        let with_arc = {
            let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
            let mut r = Row { row_type: Some(Arc::from("EllipticalArcTo")), ix: Some(3), ..Row::default() };
            for (n, f, v) in [("X", "Width", "2"), ("Y", "Height*0.5", "0.5"), ("A", "Width*0.5", "1"), ("B", "Height*0.8", "0.8")] {
                r.cells.insert(CellName::new(n), Cell::read(Some(f), Some(v), Some("IN"), None, &mut 1_000));
            }
            for (n, v) in [("C", "0"), ("D", "1")] {
                r.cells.insert(CellName::new(n), Cell::constant(Value::from_text(v)));
            }
            s.rows.push(Arc::new(r));
            s
        };
        let o = new_outline(&sheet_of(with_arc)).unwrap();
        assert!(o.path.contains(" W ") || o.path.contains(" A "), "{}", o.path);
        assert!(!o.reader_form, "an arc comes back as another row");
    }

    #[test]
    fn a_row_of_shares_is_written_as_its_share_of_the_view_box_and_is_not_what_the_reader_gives_back() {
        // The basic rectangle as `RelMoveTo` and `RelLineTo` rows writes the path of the absolute rows; the reader reads that path as `MoveTo` and `LineTo`, so the rows are tier 2.
        let square = sheet(vec![
            rel("RelMoveTo", "0", "0"),
            rel("RelLineTo", "1", "0"),
            rel("RelLineTo", "1", "1"),
            rel("RelLineTo", "0", "1"),
            rel("RelLineTo", "0", "0"),
        ]);
        let o = new_outline(&square).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
        assert_eq!((o.subpaths, o.rows, o.reader_form), (1, 5, false));
        // The triangle the reader makes of `draw:points="0,0 4000,0 1000,3000"` in the view box 4000 by 3000: its y runs up.
        let triangle = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.25", "0"), rel("RelLineTo", "0", "1")]);
        assert_eq!(new_outline(&triangle).unwrap().path, "M 0 0 L 21600 0 5400 21600 0 0 Z N");
        // A section of shares that does not fill (a polyline) goes in the set with `F`, and one that begins with a line is no outline.
        let mut open = Section::new("Geometry", Some(0));
        open.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
        open.rows.push(rel("RelMoveTo", "0", "0"));
        open.rows.push(rel("RelLineTo", "0.5", "1"));
        assert_eq!(new_outline(&framed(vec![open])).unwrap().path, "M 0 21600 L 10800 0 F N");
        assert_eq!(new_outline(&sheet(vec![rel("RelLineTo", "0", "0")])).unwrap_err(), WORDS_FORM);
        // A share that is no number is refused, as is a share too large to write.
        assert_eq!(new_outline(&sheet(vec![rel("RelMoveTo", "x", "0")])).unwrap_err(), WORDS_FORM);
        assert_eq!(new_outline(&sheet(vec![rel("RelMoveTo", "1e300", "0")])).unwrap_err(), WORDS_RANGE);
    }

    #[test]
    fn new_outlines_keep_literal_zero_and_parenthesized_shares_as_formulas_beside_the_path() {
        let at = |f: &str| {
            let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
            let row = Arc::make_mut(s.rows.get_mut(1).unwrap());
            row.cells.insert(CellName::new("X"), Cell::read(Some(f), Some("1"), Some("IN"), None, &mut 1_000));
            new_outline(&framed(vec![s]))
        };
        for (f, x) in [("0", 0), ("Width*(0)", 0), ("Width*(0.25)", 5400), ("Width*(-0.5)", -10800)] {
            let outline = at(f).unwrap();
            assert!(outline.path.contains(&format!(" L {x} 21600")), "{}", outline.path);
            assert!(!outline.reader_form, "{f} must travel alongside the path");
        }
        assert_eq!(at("Width*(1e300)").unwrap_err(), WORDS_RANGE);
        for f in ["Width*(1e999)", "Width*(NaN)", "Width*(inf)", "Width*(0.25 in)", "Width*(0.25)+0.5", "Width*(0.25"] {
            assert!(at(f).is_err(), "{f}");
        }
    }

    #[test]
    fn a_coordinate_that_is_a_value_is_written_at_the_size_and_a_length_beside_the_size_is_refused() {
        let at = |x: &str, f: Option<&str>| {
            let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
            let row = Arc::make_mut(s.rows.get_mut(1).unwrap());
            row.cells.insert(CellName::new("X"), Cell::read(f, Some(x), Some("IN"), None, &mut 1_000));
            new_outline(&framed(vec![s]))
        };
        assert_eq!(at("0.5", Some("MIN(Width,Height)*0.5")).unwrap().path, "M 0 21600 L 5400 21600 N");
        assert_eq!(at("1", Some("Width*0.25+Height*0.5")).unwrap().path, "M 0 21600 L 10800 21600 N");
        assert!(!at("0.5", Some("MIN(Width,Height)*0.5")).unwrap().reader_form);
        for words in [at("0.5", Some("Width*0.25+0")), at("0.5", None), at("0.5", Some("Width*0.25+0.5 in"))] {
            assert_eq!(words.unwrap_err(), WORDS_FORM);
        }
        // A size that is not a length above 0 is no size to work a value out in.
        let mut s = framed(vec![eighths(0, &[], &[("MoveTo", 0, 0)])]);
        s.cells.insert(CellName::new("Width"), Cell::read(None, Some("0"), Some("IN"), None, &mut 1_000));
        let mut sec = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
        let row = Arc::make_mut(sec.rows.get_mut(1).unwrap());
        row.cells.insert(CellName::new("X"), Cell::read(Some("MIN(Width,Height)*0.5"), Some("0.5"), Some("IN"), None, &mut 1_000));
        s.sections = vec![Arc::new(sec)];
        assert_eq!(new_outline(&s).unwrap_err(), WORDS_FORM);
    }

    #[test]
    fn a_new_outline_is_refused_in_words_for_a_row_that_is_not_one_it_writes_and_past_what_the_reader_reads() {
        let refused = |rows: &[(&str, u32, u32)]| new_outline(&framed(vec![eighths(0, &[], rows)])).unwrap_err();
        assert_eq!(refused(&[("LineTo", 8, 0)]), WORDS_FORM, "a section begins with its move");
        assert_eq!(refused(&[("MoveTo", 0, 0), ("RelCubBezTo", 8, 0)]), WORDS_FORM, "a curve in shares");
        assert_eq!(refused(&[("MoveTo", 0, 0), ("NURBSTo", 8, 0)]), WORDS_FORM);
        assert!(refused(&[]).contains("no row"));
        assert!(new_outline(&Sheet::default()).unwrap_err().contains("no geometry"));
        let mut deleted = eighths(0, &[], &SQUARE);
        Arc::make_mut(deleted.rows.get_mut(1).unwrap()).del = true;
        assert_eq!(new_outline(&framed(vec![deleted])).unwrap_err(), WORDS_FORM);
        let mut gone = eighths(0, &[], &SQUARE);
        gone.del = true;
        assert_eq!(new_outline(&framed(vec![gone])).unwrap_err(), WORDS_FORM);
        // An arc row whose axis is turned or whose ratio is not above 0.
        let arc = |c: &str, d: &str| {
            let mut s = eighths(0, &[], &[("MoveTo", 0, 0)]);
            let mut r = Row { row_type: Some(Arc::from("EllipticalArcTo")), ix: Some(2), ..Row::default() };
            for (n, f, v) in [("X", Some("Width"), "2"), ("Y", None, "0"), ("A", Some("Width*0.5"), "1"), ("B", Some("Height"), "1")] {
                r.cells.insert(CellName::new(n), Cell::read(f, Some(v), Some("IN"), None, &mut 1_000));
            }
            r.cells.insert(CellName::new("C"), Cell::constant(Value::from_text(c)));
            r.cells.insert(CellName::new("D"), Cell::constant(Value::from_text(d)));
            s.rows.push(Arc::new(r));
            new_outline(&framed(vec![s]))
        };
        assert!(arc("0", "1").is_ok());
        // A turned ellipse is cubic curves the reader does not give the row back from, and an arc of no ratio above 0 the straight line the renderer draws (the table).
        let turned = arc("0.5", "1").unwrap();
        assert!(turned.path.contains(" C ") && !turned.reader_form, "{}", turned.path);
        for ratio in ["0", "-2"] {
            assert_eq!(arc("0", ratio).unwrap().path, "M 0 21600 L 21600 21600 N");
        }
        // Past what the reader reads in one shape: more sections than subpaths it makes, and more rows than a path is written from.
        let many: Vec<Section> = (0..MOST_SUBPATHS + 1).map(|i| eighths(u32::try_from(i).unwrap(), &[], &[("MoveTo", 0, 0)])).collect();
        assert_eq!(new_outline(&framed(many)).unwrap_err(), WORDS_TOO_MANY);
        let rows: Vec<(&str, u32, u32)> = std::iter::once(("MoveTo", 0, 0)).chain(std::iter::repeat_n(("LineTo", 1, 1), MOST_ROWS)).collect();
        assert_eq!(new_outline(&framed(vec![eighths(0, &[], &rows)])).unwrap_err(), WORDS_TOO_MANY);
        let fewer: Vec<(&str, u32, u32)> = std::iter::once(("MoveTo", 0, 0)).chain(std::iter::repeat_n(("LineTo", 1, 1), MOST_ROWS - 1)).collect();
        assert!(new_outline(&framed(vec![eighths(0, &[], &fewer)])).is_ok(), "the last row that is written");
        // A section of runs that are closed and many: more subpaths than the reader makes, though there is only one section.
        let mut runs: Vec<(&str, u32, u32)> = Vec::new();
        for _ in 0..MOST_SUBPATHS / 2 + 1 {
            runs.extend([("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 0, 0), ("MoveTo", 4, 4), ("LineTo", 8, 4), ("LineTo", 4, 4)]);
        }
        assert_eq!(new_outline(&framed(vec![eighths(0, &[], &runs)])).unwrap_err(), WORDS_TOO_MANY);
    }

    #[test]
    fn a_whole_ellipse_is_u_from_0_to_360_whatever_its_size_and_a_turned_one_is_curves() {
        // The cells of an `Ellipse` row: (name, value, formula).
        let ellipse = |cells: [(&str, &str, &str); 6]| {
            let mut s = Section::new("Geometry", Some(0));
            let mut r = Row { row_type: Some(Arc::from("Ellipse")), ix: Some(1), ..Row::default() };
            for (n, v, f) in cells {
                r.cells.insert(CellName::new(n), Cell::read(Some(f), Some(v), Some("IN"), None, &mut 1_000));
            }
            s.rows.push(Arc::new(r));
            new_outline(&framed(vec![s]))
        };
        let (x, y, b) = (("X", "1", "Width*0.5"), ("Y", "0.5", "Height*0.5"), ("B", "0.5", "Height*0.5"));
        let whole = ellipse([x, y, ("A", "2", "Width"), b, ("C", "1", "Width*0.5"), ("D", "1", "Height")]).unwrap();
        assert_eq!(whole.path, "U 10800 10800 10800 10800 0 360 N");
        assert!(whole.reader_form, "DiaCraft's own form comes back as the same row");
        let small = ellipse([x, y, ("A", "1.5", "Width*0.75"), b, ("C", "1", "Width*0.5"), ("D", "0.75", "Height*0.75")]).unwrap();
        assert_eq!(small.path, "U 10800 10800 5400 5400 0 360 N");
        assert!(!small.reader_form);
        // The point on the other axis is off its line: cubic curves from the first point, four a quarter turn. So for an axis of no length, from the centre.
        let turned = ellipse([x, y, ("A", "2", "Width"), b, ("C", "1.5", "Width*0.75"), ("D", "1", "Height")]).unwrap();
        assert!(turned.path.starts_with("M 21600 10800 C ") && !turned.reader_form, "{}", turned.path);
        assert_eq!(turned.path.matches(" C ").count(), 16, "{}", turned.path);
        let flat = ellipse([x, y, ("A", "1", "Width*0.5"), b, ("C", "1", "Width*0.5"), ("D", "1", "Height")]).unwrap();
        assert!(flat.path.starts_with("M 10800 10800 C "), "{}", flat.path);
        assert_eq!(flat.path.matches(" C ").count(), 16, "{}", flat.path);
    }

    /// A coordinate of a connection row in a test: its value and its formula.
    type Coordinate<'a> = (&'a str, Option<&'a str>);

    /// A shape 2 by 1 with the connection rows `rows` (X and Y as a coordinate each, then the way out).
    fn with_points(rows: &[(Coordinate<'_>, Coordinate<'_>, (f64, f64))]) -> Sheet {
        let mut sheet = Sheet::default();
        for (name, v) in [("Width", "2"), ("Height", "1")] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(v)));
        }
        let mut section = Section::new("Connection", None);
        for (i, ((xv, xf), (yv, yf), (dx, dy))) in rows.iter().enumerate() {
            let mut r = Row { ix: Some(i as u32), ..Row::default() };
            r.cells.insert(CellName::new("X"), Cell::read(*xf, Some(xv), Some("IN"), None, &mut 1_000));
            r.cells.insert(CellName::new("Y"), Cell::read(*yf, Some(yv), Some("IN"), None, &mut 1_000));
            r.cells.insert(CellName::new("DirX"), Cell::constant(Value::from_number(*dx).unwrap_or_else(|| Value::from_text("0"))));
            r.cells.insert(CellName::new("DirY"), Cell::constant(Value::from_number(*dy).unwrap_or_else(|| Value::from_text("0"))));
            section.rows.push(Arc::new(r));
        }
        sheet.sections.push(Arc::new(section));
        sheet
    }

    /// **A row that is not a share of the frame is written from its value** (CPDOUBLE.ODG): a point a doubling put on a curve (`PNTX(POINTALONGPATH(...))`) or a constant length is the
    /// share of the frame it stands at, and a row in the forms DiaCraft's basic shapes use is the share its formula says.
    #[test]
    fn a_connection_row_that_is_no_share_is_listed_from_its_value() {
        let sheet = with_points(&[
            (("1", Some("Width*0.5")), ("1", Some("Height")), (0.0, 1.0)),
            (("0.5", Some("PNTX(POINTALONGPATH(Geometry1.Path,0.125,0,1))")), ("0.75", None), (0.0, 1.0)),
            (("1.5", None), ("0", None), (0.0, -1.0)),
        ]);
        let (points, ways) = glue_points_text(&sheet).unwrap();
        assert_eq!(
            points, "10800 0 5400 5400 16200 21600",
            "a share, a point on a curve at a quarter across and three quarters up, a length of 1.5 inches in a frame 2 wide"
        );
        assert_eq!(ways.as_deref(), Some("270 270 90"), "every row has a way out");
        // A row with no value is no point.
        let mut broken = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
        Arc::make_mut(&mut Arc::make_mut(&mut broken.sections[0]).rows[0]).cells.insert(CellName::new("X"), Cell::constant(Value::from_text("text")));
        assert!(glue_points_text(&broken).is_none());
        // A frame with no width gives no share to a length.
        let mut flat = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
        flat.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("0")));
        assert!(glue_points_text(&flat).is_none());
    }

    /// The rows are a list from 0 with none deleted and not more than [`MOST_GLUE_POINTS`]; a way out is none for 0 and 0; one row without a way out leaves the list of ways out out.
    #[test]
    fn the_rows_are_glue_points_only_when_numbered_from_0_in_order_and_a_missing_way_leaves_the_directions_out() {
        let sheet = with_points(&[(("1", None), ("1", None), (0.0, 1.0)), (("0", None), ("0.5", None), (0.0, 0.0))]);
        let list = glue_points_of(&sheet).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], GluePoint { x: 0.5, y: 1.0, way: Some((0.0, 1.0)) });
        assert_eq!(list[1].way, None);
        assert_eq!(glue_points_text(&sheet).unwrap().1, None, "a row without a way out");
        let mut gap = with_points(&[(("1", None), ("1", None), (0.0, 1.0)), (("0", None), ("0.5", None), (1.0, 0.0))]);
        Arc::make_mut(&mut Arc::make_mut(&mut gap.sections[0]).rows[1]).ix = Some(3);
        assert!(glue_points_of(&gap).is_none(), "a row numbered 3 after row 0: the reader would not number them as the model does");
        let mut deleted = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
        Arc::make_mut(&mut Arc::make_mut(&mut deleted.sections[0]).rows[0]).del = true;
        assert!(glue_points_of(&deleted).is_none());
        let many: Vec<_> = (0..=MOST_GLUE_POINTS).map(|_| (("1", None), ("1", None), (0.0, 1.0))).collect();
        assert!(glue_points_of(&with_points(&many)).is_none(), "past the most a save writes");
        assert_eq!(glue_points_of(&with_points(&many[..MOST_GLUE_POINTS])).map(|l| l.len()), Some(MOST_GLUE_POINTS));
    }

    /// A frame that is the page's: no turn, no mirror.
    fn plain_frame() -> GlueFrame {
        GlueFrame { place: crate::read::Place { angle: 0.0, flip: (false, false), boxed: crate::read::Boxed::Frame }, size: (3.0, 2.0) }
    }

    /// A `draw:glue-point` element in LibreOffice's own form: lengths in centimetres from the frame's centre, 10 cm for a whole width or height, y down the
    /// page, and an escape direction along an axis or `auto`.
    #[test]
    fn a_glue_point_element_is_in_centimetres_from_the_centre_with_y_down_and_an_escape_direction() {
        let frame = plain_frame();
        let at = |x: f64, y: f64, way: Option<(f64, f64)>| glue_point_attributes(7, &GluePoint { x, y, way }, &frame).unwrap();
        let top = at(0.75, 1.0, Some((0.0, 1.0)));
        assert_eq!(top, [("id", "7".to_owned()), ("x", "2.5cm".to_owned()), ("y", "-5cm".to_owned()), ("escape-direction", "up".to_owned())]);
        let corner = at(0.0, 0.0, Some((-1.0, 0.0)));
        assert_eq!((corner[1].1.as_str(), corner[2].1.as_str(), corner[3].1.as_str()), ("-5cm", "5cm", "left"));
        let middle = at(0.5, 0.5, None);
        assert_eq!((middle[1].1.as_str(), middle[2].1.as_str(), middle[3].1.as_str()), ("0cm", "0cm", "auto"));
        assert_eq!(at(0.5, 0.5, Some((1.0, 0.0)))[3].1, "right");
        assert_eq!(at(0.5, 0.5, Some((0.0, -1.0)))[3].1, "down");
        assert_eq!(at(0.5, 0.5, Some((1.0, 1.0)))[3].1, "auto", "a way that is none of the four axes");
        assert!(glue_point_attributes(0, &GluePoint { x: 1e300, y: 0.5, way: None }, &frame).is_none(), "a place out of range is no element");
    }

    /// **A point of a turned or mirrored shape is written in the page's axes**, from the box the shape takes up on the page: a frame 3 by 2 inches turned a quarter turn
    /// takes up 2 by 3, and its top middle (the way out up) is on the page's left side, at the middle, going left; mirrored top to bottom, the same top middle is the page's bottom,
    /// going down. The shape's way out follows.
    #[test]
    fn a_point_of_a_turned_or_mirrored_shape_is_written_in_the_pages_axes() {
        let turned = |degrees: f64, flip: (bool, bool), boxed| GlueFrame {
            place: crate::read::Place { angle: degrees.to_radians(), flip, boxed },
            size: (3.0, 2.0),
        };
        let top = GluePoint { x: 0.5, y: 1.0, way: Some((0.0, 1.0)) };
        let quarter = glue_point_attributes(4, &top, &turned(90.0, (false, false), crate::read::Boxed::Frame)).unwrap();
        assert_eq!(
            [quarter[1].1.as_str(), quarter[2].1.as_str(), quarter[3].1.as_str()],
            ["-5cm", "0cm", "left"],
            "the top middle of a frame turned a quarter turn counterclockwise is the middle of the page's left side"
        );
        let half = glue_point_attributes(4, &top, &turned(180.0, (false, false), crate::read::Boxed::Frame)).unwrap();
        assert_eq!(
            [half[1].1.as_str(), half[2].1.as_str(), half[3].1.as_str()],
            ["0cm", "5cm", "down"],
            "turned half a turn it is the page's bottom middle"
        );
        let mirrored = glue_point_attributes(4, &top, &turned(0.0, (false, true), crate::read::Boxed::Frame)).unwrap();
        assert_eq!(
            [mirrored[1].1.as_str(), mirrored[2].1.as_str(), mirrored[3].1.as_str()],
            ["0cm", "5cm", "down"],
            "mirrored top to bottom the top middle is the bottom"
        );
        let side = GluePoint { x: 1.0, y: 0.5, way: Some((1.0, 0.0)) };
        let slanted = glue_point_attributes(4, &side, &turned(30.0, (false, false), crate::read::Boxed::Frame)).unwrap();
        // The box of a 3 by 2 frame turned 30 degrees is (3 cos 30 + 2 sin 30) by (3 sin 30 + 2 cos 30); the right middle is 1.5 along the turned x axis from the centre.
        let (c, s) = (30.0_f64.to_radians().cos(), 30.0_f64.to_radians().sin());
        let (bw, bh) = (3.0 * c + 2.0 * s, 3.0 * s + 2.0 * c);
        let want = (10.0 * 1.5 * c / bw, -10.0 * 1.5 * s / bh);
        let got = (slanted[1].1.trim_end_matches("cm").parse::<f64>().unwrap(), slanted[2].1.trim_end_matches("cm").parse::<f64>().unwrap());
        assert!((got.0 - want.0).abs() < 1e-5 && (got.1 - want.1).abs() < 1e-5, "{got:?} against {want:?}");
        assert_eq!(slanted[3].1, "auto", "a way out turned 30 degrees is along no axis of the page");
        // A whole ellipse's box is its own extent, tighter than its frame's.
        let ellipse = glue_point_attributes(4, &side, &turned(30.0, (false, false), crate::read::Boxed::Ellipse)).unwrap();
        let (ew, eh) = ((3.0 * c).hypot(2.0 * s), (3.0 * s).hypot(2.0 * c));
        let want = (10.0 * 1.5 * c / ew, -10.0 * 1.5 * s / eh);
        let got = (ellipse[1].1.trim_end_matches("cm").parse::<f64>().unwrap(), ellipse[2].1.trim_end_matches("cm").parse::<f64>().unwrap());
        assert!((got.0 - want.0).abs() < 1e-5 && (got.1 - want.1).abs() < 1e-5, "{got:?} against {want:?}");
        // A shape whose glue points are read in its own frame (an arc) is written there whatever its turn.
        let own = glue_point_attributes(4, &side, &turned(30.0, (true, false), crate::read::Boxed::Own)).unwrap();
        assert_eq!([own[1].1.as_str(), own[2].1.as_str(), own[3].1.as_str()], ["5cm", "0cm", "right"]);
    }

    /// The frame of a sheet: its size must be a length above 0, and its turn and mirrors are its cells'.
    #[test]
    fn the_glue_frame_of_a_sheet_is_its_size_turn_and_mirrors() {
        let mut sheet = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
        for (name, v) in [("Angle", "0.5"), ("FlipX", "1"), ("FlipY", "0")] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(v)));
        }
        let frame = GlueFrame::of(&sheet, crate::read::Boxed::Frame).unwrap();
        assert_eq!((frame.size, frame.place.angle, frame.place.flip), ((2.0, 1.0), 0.5, (true, false)));
        assert!(frame.turned());
        let plain = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
        assert!(!GlueFrame::of(&plain, crate::read::Boxed::Frame).unwrap().turned());
        sheet.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("0")));
        assert!(GlueFrame::of(&sheet, crate::read::Boxed::Frame).is_none(), "no width, no box");
    }

    // ---- PolylineTo (odg-shapes R33, sections-geometry) -------------------------------------------------------------------------------

    /// A `Geometry` section `ix` of a `RelMoveTo` to the share `start` and one `PolylineTo` to the end cells `end` (value, formula) through the constructor `a`.
    fn polyline_section(ix: u32, start: (&str, &str), end: [(&str, Option<&str>); 2], a: Option<&str>) -> Section {
        let mut section = Section::new("Geometry", Some(ix));
        section.rows.push(rel("RelMoveTo", start.0, start.1));
        let mut r = Row { row_type: Some(Arc::from("PolylineTo")), ix: Some(2), ..Row::default() };
        for (name, (value, formula)) in ["X", "Y"].into_iter().zip(end) {
            r.cells.insert(CellName::new(name), Cell::read(formula, Some(value), Some("IN"), None, &mut 1_000));
        }
        if let Some(a) = a {
            r.cells.insert(CellName::new("A"), Cell::constant(Value::from_text(a)).with_unit("POLYLINE"));
        }
        section.rows.push(Arc::new(r));
        section
    }

    /// The end cells at the right end of the bottom edge of a frame of 2 by 1, as formulas of the size.
    const BOTTOM_RIGHT: [(&str, Option<&str>); 2] = [("2", Some("Width")), ("0", None)];

    /// One path for a `PolylineTo` row of the points (0.25, 0.5) and (0.5, 0.25) of the frame to its bottom right corner, however its constructor says them: shares, lengths of the frame
    /// of 2 by 1 and one of each, with the end as a formula of the size, a formula of another cell, and a length.
    #[test]
    fn a_polyline_row_is_written_as_the_lines_it_draws() {
        let path = "M 0 21600 L 5400 10800 10800 16200 21600 21600 N";
        let ends: [[(&str, Option<&str>); 2]; 4] = [
            BOTTOM_RIGHT,
            [("2", None), ("0", None)],
            [("2", Some("Width*1")), ("0", Some("Height*0"))],
            [("2", Some("MIN(Width,Height)*2")), ("0", None)],
        ];
        for a in [
            "POLYLINE(0,0,0.25,0.5,0.5,0.25)",
            "POLYLINE(1,1,0.5,0.5,1,0.25)",
            "POLYLINE(0,1,0.25,0.5,0.5,0.25)",
            "POLYLINE(1,0,0.5,0.5,1,0.25)",
            "POLYLINE(7,-1,0.5,0.5,1,0.25)",
            "polyline ( 0 , 0 , 0.25 , 0.5 , 0.5 , 0.25 )",
        ] {
            for end in ends {
                let o = new_outline(&framed(vec![polyline_section(0, ("0", "0"), end, Some(a))])).unwrap();
                assert_eq!(o.path, path, "{a} to {end:?}");
                assert!(!o.reader_form, "the reader gives the row back as `LineTo` rows: {a}");
                assert_eq!((o.subpaths, o.rows), (1, 4), "{a}: the move, the polyline and its two points");
            }
        }
        // No point before the end: one line.
        let o = new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(0,0)"))])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 N");
        // An end that is a length beside the size is no end the writer writes, as it is none of a `LineTo` (an equation, which is not written yet).
        let beside = [("2", Some("Width*0.5+1 in")), ("0", None)];
        assert_eq!(new_outline(&framed(vec![polyline_section(0, ("0", "0"), beside, Some("POLYLINE(0,0,1,1)"))])).unwrap_err(), WORDS_FORM);
        // A polyline that begins a section has no pen.
        let mut first = Section::new("Geometry", Some(0));
        first.rows.push(Arc::clone(polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(0,0,1,1)")).rows.get(1).unwrap()));
        assert_eq!(new_outline(&framed(vec![first])).unwrap_err(), WORDS_FORM);
    }

    /// A polyline that goes back to where its section began closes with `Z`, whether its end says so as a share of the size or as a length whose share differs from the start's by a rounding.
    #[test]
    fn a_polyline_that_comes_back_to_its_start_closes() {
        let square = polyline_section(0, ("0", "0"), [("0", None), ("0", None)], Some("POLYLINE(0,0,1,0,1,1,0,1)"));
        let o = new_outline(&framed(vec![square])).unwrap();
        assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
        // 0.3 in of a frame 3 in wide is 0.09999999999999999 of it, a rounding away from the share 0.1 the section starts at.
        let mut sheet = framed(vec![polyline_section(0, ("0.1", "0.1"), [("0.3", None), ("0.1", None)], Some("POLYLINE(0,0,0.9,0.1)"))]);
        sheet.cells.insert(CellName::new("Width"), Cell::read(None, Some("3"), Some("IN"), None, &mut 1_000));
        let o = new_outline(&sheet).unwrap();
        assert_eq!(o.path, "M 2160 19440 L 19440 19440 2160 19440 Z N");
    }

    /// Three sections of closed polygons with `NoLine` 1, one inside another: one set of three closed subpaths that is not stroked, which fills by even-odd.
    #[test]
    fn a_filled_area_of_several_sections_of_polylines_is_one_set() {
        let square = |ix: u32, a: f64, b: f64| {
            let mut s = polyline_section(
                ix,
                (&a.to_string(), &a.to_string()),
                [(&format!("{}", a * 2.0), None), (&a.to_string(), None)],
                Some(&format!("POLYLINE(0,0,{b},{a},{b},{b},{a},{b})")),
            );
            s.cells.insert(CellName::new("NoLine"), Cell::constant(Value::from_text("1")));
            s
        };
        let o = new_outline(&framed(vec![square(0, 0.0, 1.0), square(1, 0.25, 0.75), square(2, 0.375, 0.625)])).unwrap();
        assert_eq!(
            o.path,
            "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z M 5400 16200 L 16200 16200 16200 5400 5400 5400 5400 16200 Z M 8100 13500 L 13500 13500 13500 8100 8100 8100 8100 13500 Z S N"
        );
        assert_eq!(o.subpaths, 3);
    }

    /// The text of `n` points, alternately the left bottom and the right top, as shares.
    fn corners(n: usize) -> String {
        let mut a = String::from("POLYLINE(0,0");
        for i in 0..n {
            a.push_str(if i % 2 == 0 { ",0,0" } else { ",1,1" });
        }
        a.push(')');
        a
    }

    /// The constructor's own cap of points and the writer's cap of rows, which counts each point as a row: past either, the outline is refused as any outline too long is today.
    #[test]
    fn the_point_caps_hold() {
        let one = |points: usize| new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&corners(points)))]));
        assert!(one(diacraft_geom::MAX_CONSTRUCTOR_POINTS).is_ok(), "as many points as a constructor holds");
        assert_eq!(one(diacraft_geom::MAX_CONSTRUCTOR_POINTS + 1).unwrap_err(), WORDS_POLYLINE);
        // Two sections: the move, the polyline and its points of each come to the writer's most rows exactly, and one point more.
        let two = |second: usize| {
            new_outline(&framed(vec![
                polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&corners(diacraft_geom::MAX_CONSTRUCTOR_POINTS))),
                polyline_section(1, ("0", "0"), BOTTOM_RIGHT, Some(&corners(second))),
            ]))
        };
        let room = MOST_ROWS - (2 + diacraft_geom::MAX_CONSTRUCTOR_POINTS) - 2;
        assert_eq!(two(room).map(|o| o.rows).unwrap(), MOST_ROWS);
        assert_eq!(two(room + 1).unwrap_err(), WORDS_TOO_MANY);
        // Many rows of many points are refused at the row that passes the cap, however many follow.
        let many: Vec<Section> = (0..50).map(|i| polyline_section(i, ("0", "0"), BOTTOM_RIGHT, Some(&corners(10_000)))).collect();
        assert_eq!(new_outline(&framed(many)).unwrap_err(), WORDS_TOO_MANY);
    }

    /// A path longer than one attribute of a file may be is not written: a file with it could not be read back. Only an outline of polylines is held to it (an outline of `LineTo` rows is as
    /// it was).
    #[test]
    fn a_polyline_path_longer_than_one_attribute_is_refused() {
        // 45,000 points of six decimals each: over a mebibyte of path.
        let mut a = String::from("POLYLINE(0,0");
        for i in 0..45_000u32 {
            let v = f64::from(i % 997) / 1013.0 + 1.0e-4;
            a.push_str(&format!(",{v},{v}"));
        }
        a.push(')');
        let long = new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&a))]));
        assert_eq!(long.unwrap_err(), WORDS_TOO_MANY);
    }

    /// A constructor that cannot be read is refused in words: an odd number of values, a number that is not finite or is out of range, an empty cell, a cell that is not there, a call of
    /// another name, and lengths on a shape with no size.
    #[test]
    fn an_unreadable_polyline_is_refused_in_words() {
        let at = |a: Option<&str>| new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, a)]));
        for a in [
            "POLYLINE(0,0,0.25)",
            "POLYLINE(0)",
            "POLYLINE(0,0,1e999,0)",
            "POLYLINE(0,0,NaN,0)",
            "POLYLINE(0,0,0,inf)",
            "POLYLINE(0,0,0,x)",
            "POLYLINE",
            "POLYLINE(0,0,1,1",
            "LINE(0,0,1,1)",
            "",
            "   ",
        ] {
            assert_eq!(at(Some(a)).unwrap_err(), WORDS_POLYLINE, "{a:?}");
        }
        assert_eq!(at(None).unwrap_err(), WORDS_POLYLINE, "no `A` cell");
        assert_eq!(at(Some("POLYLINE(0,0,1e300,0)")).unwrap_err(), WORDS_RANGE);
        assert_eq!(at(Some("POLYLINE(1,1,1e300,0)")).unwrap_err(), WORDS_RANGE);
        // Lengths on a shape with no size: nothing to work a share out in.
        let sheet = sheet(polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(1,1,1,1)")).rows.to_vec());
        assert_eq!(new_outline(&sheet).unwrap_err(), WORDS_FORM);
    }
}
