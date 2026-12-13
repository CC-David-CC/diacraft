//! How a design is drawn: lengths that follow the page, and the shape each piece becomes (`docs/editing-commands.md`, "Page designs").
//!
//! A design is drawn on a logical page of 400 by 300 units. One unit, `U`, is `MIN(PageWidth/400, PageHeight/300)` of the page the design is put on, so a share of the page's width or height
//! stretches with the page and a fixed number of units (a stroke, a title band, a cut corner) grows with the smaller of the two. Every length of every shape is a formula of the page's own cells,
//! so a page that changes size draws the design again with nothing rewritten.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Row, Section, Shape, ShapeType, Sheet, Text, TextPart, Value};

use crate::stencil::number_text;

/// The width of the logical page a design is drawn on, in units.
pub(super) const LOGICAL_WIDTH: f64 = 400.0;
/// The height of the logical page, in units.
pub(super) const LOGICAL_HEIGHT: f64 = 300.0;
/// `U`: the length of one logical unit, in the page's drawing units.
const UNIT: &str = "MIN(ThePage!PageWidth/400,ThePage!PageHeight/300)";
/// `U` times this is a length on paper (strokes and text): the page's scale divided out.
const PAPER: &str = "ThePage!PageScale/ThePage!DrawingScale";

/// A colour of the designs. Each design lists the inks it may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Paper,
    Black,
    Teal,
    Mist,
    Rust,
    Ochre,
    /// The pale ink of the Sketch Paper's fibres and specks.
    Fibre,
}

impl Ink {
    /// The ink as `(red, green, blue)`.
    pub const fn rgb(self) -> (u8, u8, u8) {
        match self {
            Ink::Paper => (0xEF, 0xE9, 0xDC),
            Ink::Black => (0x0B, 0x0B, 0x0C),
            Ink::Teal => (0x00, 0x7A, 0x8C),
            Ink::Mist => (0xC3, 0xDC, 0xD6),
            Ink::Rust => (0xAE, 0x65, 0x49),
            Ink::Ochre => (0xCC, 0xA2, 0x52),
            Ink::Fibre => (0xD9, 0xCF, 0xBC),
        }
    }

    /// The ink as `#RRGGBB`.
    pub fn hex(self) -> String {
        let (r, g, b) = self.rgb();
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    /// The cell that holds the ink: the call and its value, as the formatting commands write a colour.
    fn cell(self) -> Cell {
        let (r, g, b) = self.rgb();
        Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
    }
}

/// A length that follows the page: `w` times its width, plus `h` times its height, plus `u` logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Len {
    pub w: f64,
    pub h: f64,
    pub u: f64,
}

impl Len {
    pub(super) const fn new(w: f64, h: f64, u: f64) -> Len {
        Len { w, h, u }
    }

    pub(super) fn plus(self, other: Len) -> Len {
        Len::new(self.w + other.w, self.h + other.h, self.u + other.u)
    }

    pub(super) fn minus(self, other: Len) -> Len {
        self.plus(other.times(-1.0))
    }

    pub(super) fn times(self, k: f64) -> Len {
        Len::new(self.w * k, self.h * k, self.u * k)
    }

    /// The length on a page `(width, height)`, in drawing units.
    pub(super) fn value(self, page: (f64, f64)) -> f64 {
        self.w * page.0 + self.h * page.1 + self.u * unit_of(page)
    }

    /// The length as a formula of the page's cells with the value it gives on `page`, in inches.
    fn cell(self, page: (f64, f64)) -> Cell {
        let terms = [(self.w, "ThePage!PageWidth"), (self.h, "ThePage!PageHeight"), (self.u, UNIT)];
        formula_cell(&terms, self.value(page)).with_unit("IN")
    }
}

/// `U` of a page `(width, height)`.
pub(super) fn unit_of(page: (f64, f64)) -> f64 {
    (page.0 / LOGICAL_WIDTH).min(page.1 / LOGICAL_HEIGHT)
}

/// A cell holding the sum of `coefficient × reference` over `terms`, those whose coefficient is not 0; a constant 0 when there is none.
fn formula_cell(terms: &[(f64, &str)], value: f64) -> Cell {
    let mut formula = String::new();
    for (k, reference) in terms {
        let k_text = number_text(*k);
        if k_text == "0" {
            continue;
        }
        let (sign, magnitude) = k_text.strip_prefix('-').map_or(("+", k_text.as_str()), |m| ("-", m));
        if !formula.is_empty() || sign == "-" {
            formula.push_str(sign);
        }
        formula.push_str(reference);
        if magnitude != "1" {
            formula.push('*');
            formula.push_str(magnitude);
        }
    }
    let value = Value::from_text(&number_text(value));
    if formula.is_empty() { Cell::constant(value) } else { Cell::with_formula(&formula, Some(value)) }
}

/// A place along a shape's box, in the design's own sense (x to the right, y down): a share `f` of the box's side plus `u` logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Co {
    pub f: f64,
    pub u: f64,
}

/// A share of the box.
pub(super) const fn at(f: f64) -> Co {
    Co { f, u: 0.0 }
}

/// A share of the box and a fixed number of units past it.
pub(super) const fn past(f: f64, u: f64) -> Co {
    Co { f, u }
}

/// A segment of a path, in the box of its piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Seg {
    Move(Co, Co),
    Line(Co, Co),
    /// A circular arc through `via` to `to`.
    Arc {
        to: (Co, Co),
        via: (Co, Co),
    },
    /// A circular arc to `to` whose middle stands `bow` units off the chord's middle, to the right of travel when positive (an `ArcTo` row).
    Bow {
        to: (Co, Co),
        bow: f64,
    },
    /// A cubic Bézier in shares of the box: the two control points and the end.
    Curve {
        c1: (f64, f64),
        c2: (f64, f64),
        to: (f64, f64),
    },
    /// A whole circle: its centre, and its radius as a share of the box's width.
    Circle {
        x: Co,
        y: Co,
        radius: f64,
    },
    /// A whole circle of `radius` units about a centre. Its `Ellipse` row is the only row of its section, so a path holds one and no other segment.
    Speck {
        x: Co,
        y: Co,
        radius: f64,
    },
}

/// One path of a piece: a `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Path {
    pub segments: Vec<Seg>,
    pub filled: bool,
    pub stroked: bool,
}

/// The inside of a piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fill {
    Solid(Ink),
    /// A solid fill that is see-through by `transparency`, 0 to 1.
    Tinted {
        ink: Ink,
        transparency: f64,
    },
    /// A gradient from `from` to `to`: its `FillGradientDir` and, for the linear layout, its angle in radians.
    Gradient {
        from: Ink,
        to: Ink,
        dir: u8,
        angle: f64,
    },
}

/// The outline of a piece: its ink, its width in logical units and how see-through it is (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Line {
    pub ink: Ink,
    pub width: f64,
    pub transparency: f64,
}

/// The box of a piece on the page: its left and top edges, measured from the top left, and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    pub left: Len,
    pub top: Len,
    pub width: Len,
    pub height: Len,
}

/// One shape of a design.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    pub frame: Frame,
    pub paths: Vec<Path>,
    pub fill: Option<Fill>,
    pub line: Option<Line>,
}

/// Where a title stands, how it is read and the ink it is written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TitleBox {
    pub frame: Frame,
    pub ink: Ink,
    /// `HorzAlign`: 0 left, 1 centre.
    pub align: u8,
}

/// The size of a title's letters, in logical units.
const TITLE_SIZE: f64 = 13.0;
/// The room beside a title's letters, in logical units.
const TITLE_PADDING: f64 = 8.0;

fn cell_f(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value)))
}

fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

fn row(ix: u32, row_type: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell_name, cell) in cells {
        row.cells.insert(CellName::new(cell_name), cell);
    }
    Arc::new(row)
}

fn index_row(ix: u32, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// The two cells of a place in a box of `(width, height)` drawing units whose unit is `unit`: `x` from the left and `y`, in the design's sense, from the top.
struct Places {
    size: (f64, f64),
    unit: f64,
}

impl Places {
    fn x(&self, x: Co) -> Cell {
        formula_cell(&[(x.f, "Width"), (x.u, UNIT)], x.f * self.size.0 + x.u * self.unit).with_unit("IN")
    }

    /// A height of the shape, upwards: the box's height less the design's distance from the top.
    fn y(&self, y: Co) -> Cell {
        let (up, units) = (1.0 - y.f, -y.u);
        formula_cell(&[(up, "Height"), (units, UNIT)], up * self.size.1 + units * self.unit).with_unit("IN")
    }
}

/// The `Geometry` section of one path.
fn section(ix: u32, path: &Path, places: &Places) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (name, value) in [("NoFill", !path.filled), ("NoLine", !path.stroked)] {
        section.cells.insert(CellName::new(name), cell_f(f64::from(u8::from(value))));
    }
    for name in ["NoShow", "NoSnap", "NoQuickDrag"] {
        section.cells.insert(CellName::new(name), cell_f(0.0));
    }
    for (n, seg) in path.segments.iter().enumerate() {
        let ix = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let made = match *seg {
            Seg::Move(x, y) => row(ix, "MoveTo", vec![("X", places.x(x)), ("Y", places.y(y))]),
            Seg::Line(x, y) => row(ix, "LineTo", vec![("X", places.x(x)), ("Y", places.y(y))]),
            Seg::Arc { to, via } => row(
                ix,
                "EllipticalArcTo",
                vec![
                    ("X", places.x(to.0)),
                    ("Y", places.y(to.1)),
                    ("A", places.x(via.0)),
                    ("B", places.y(via.1)),
                    ("C", cell_f(0.0)),
                    ("D", cell_f(1.0)),
                ],
            ),
            Seg::Bow { to, bow } => row(
                ix,
                "ArcTo",
                vec![("X", places.x(to.0)), ("Y", places.y(to.1)), ("A", formula_cell(&[(bow, UNIT)], bow * places.unit).with_unit("IN"))],
            ),
            Seg::Curve { c1, c2, to } => row(
                ix,
                "RelCubBezTo",
                vec![
                    ("X", cell_f(to.0)),
                    ("Y", cell_f(1.0 - to.1)),
                    ("A", cell_f(c1.0)),
                    ("B", cell_f(1.0 - c1.1)),
                    ("C", cell_f(c2.0)),
                    ("D", cell_f(1.0 - c2.1)),
                ],
            ),
            Seg::Circle { x, y, radius } => {
                // The radius is a share of the width along both axes, so a box of any shape holds a circle.
                let across = Co { f: x.f + radius, u: x.u };
                let top = formula_cell(
                    &[(1.0 - y.f, "Height"), (-y.u, UNIT), (radius, "Width")],
                    (1.0 - y.f) * places.size.1 - y.u * places.unit + radius * places.size.0,
                )
                .with_unit("IN");
                row(
                    ix,
                    "Ellipse",
                    vec![("X", places.x(x)), ("Y", places.y(y)), ("A", places.x(across)), ("B", places.y(y)), ("C", places.x(x)), ("D", top)],
                )
            }
            Seg::Speck { x, y, radius } => row(
                ix,
                "Ellipse",
                vec![
                    ("X", places.x(x)),
                    ("Y", places.y(y)),
                    ("A", places.x(past(x.f, x.u + radius))),
                    ("B", places.y(y)),
                    ("C", places.x(x)),
                    // `y` runs down the box, so a radius up from the centre is that many units less.
                    ("D", places.y(past(y.f, y.u - radius))),
                ],
            ),
        };
        section.rows.push(made);
    }
    section
}

/// The `User` section that says which layer and which design a shape belongs to.
fn mark_section(mark: &str) -> Section {
    let mut user = Section::new("User", None);
    // A text a cell holds says `STR`.
    let value = Cell::with_formula(&format!("\"{mark}\""), Some(Value::from_text(mark))).with_unit("STR");
    user.rows.push(named_row(super::MARK_ROW, vec![("Value", value)]));
    user
}

/// The shape `id` with the pose cells of `frame` on `page`, linked to the root style and holding no fill or line.
pub(super) fn posed(id: u32, frame: &Frame, page: (f64, f64)) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let pin_x = frame.left.plus(frame.width.times(0.5));
    let pin_y = Len::new(0.0, 1.0, 0.0).minus(frame.top.plus(frame.height.times(0.5)));
    put(&mut sheet, "PinX", pin_x.cell(page));
    put(&mut sheet, "PinY", pin_y.cell(page));
    put(&mut sheet, "Width", frame.width.cell(page));
    put(&mut sheet, "Height", frame.height.cell(page));
    let size = (frame.width.value(page), frame.height.value(page));
    put(&mut sheet, "LocPinX", formula_cell(&[(0.5, "Width")], size.0 * 0.5).with_unit("IN"));
    put(&mut sheet, "LocPinY", formula_cell(&[(0.5, "Height")], size.1 * 0.5).with_unit("IN"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode", "ShdwPattern"] {
        put(&mut sheet, flat, cell_f(0.0));
    }
    for none in ["FillPattern", "LinePattern"] {
        put(&mut sheet, none, cell_f(0.0));
    }
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// A length on paper of `units` logical units: the page's scale divided out. `k` is the drawing units to a paper inch.
pub(super) fn paper_length(units: f64, page: (f64, f64), k: f64) -> Cell {
    let value = units * unit_of(page) / if k > 0.0 { k } else { 1.0 };
    let factor = format!("{UNIT}*{PAPER}");
    formula_cell(&[(units, &factor)], value).with_unit("PT")
}

/// The shape a piece becomes, marked `mark`.
pub(super) fn piece_shape(id: u32, piece: &Piece, mark: &str, page: (f64, f64), k: f64) -> Shape {
    let mut shape = posed(id, &piece.frame, page);
    let places = Places { size: (piece.frame.width.value(page), piece.frame.height.value(page)), unit: unit_of(page) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    match piece.fill {
        Some(Fill::Solid(ink)) => {
            put(sheet, "FillPattern", cell_f(1.0));
            put(sheet, "FillForegnd", ink.cell());
            put(sheet, "FillGradientEnabled", cell_f(0.0));
        }
        Some(Fill::Tinted { ink, transparency }) => {
            put(sheet, "FillPattern", cell_f(1.0));
            put(sheet, "FillForegnd", ink.cell());
            put(sheet, "FillForegndTrans", cell_f(transparency));
            put(sheet, "FillGradientEnabled", cell_f(0.0));
        }
        Some(Fill::Gradient { from, to, dir, angle }) => {
            put(sheet, "FillPattern", cell_f(1.0));
            put(sheet, "FillForegnd", from.cell());
            put(sheet, "FillBkgnd", to.cell());
            put(sheet, "FillGradientEnabled", cell_f(1.0));
            put(sheet, "FillGradientDir", cell_f(f64::from(dir)));
            put(sheet, "FillGradientAngle", cell_f(angle));
            put(sheet, "RotateGradientWithShape", cell_f(1.0));
            let mut stops = Section::new("FillGradient", None);
            for (n, ink) in [from, to].into_iter().enumerate() {
                let ix = u32::try_from(n).unwrap_or(0);
                stops.rows.push(index_row(
                    ix,
                    vec![("GradientStopColor", ink.cell()), ("GradientStopColorTrans", cell_f(0.0)), ("GradientStopPosition", cell_f(f64::from(ix)))],
                ));
            }
            sheet.sections.push(Arc::new(stops));
        }
        None => {}
    }
    if let Some(line) = piece.line {
        put(sheet, "LinePattern", cell_f(1.0));
        put(sheet, "LineColor", line.ink.cell());
        put(sheet, "LineWeight", paper_length(line.width, page, k));
        put(sheet, "LineColorTrans", cell_f(line.transparency));
    }
    for (n, path) in piece.paths.iter().enumerate() {
        sheet.sections.push(Arc::new(section(u32::try_from(n).unwrap_or(u32::MAX), path, &places)));
    }
    sheet.sections.push(Arc::new(mark_section(mark)));
    shape
}

/// The text a title shape starts with, or the words of the one it takes the place of: its characters and its fields, without the formatting runs of the shape that went.
#[derive(Clone, Debug, Default)]
pub(super) struct TitleWords {
    pub parts: Vec<TextPart>,
    /// The `Field` section the fields of the words read.
    pub fields: Option<Arc<Section>>,
}

/// The title shape: words in a box with no fill and no line, in the ink and place of the design.
pub(super) fn title_shape(id: u32, title: &TitleBox, words: &TitleWords, mark: &str, page: (f64, f64), k: f64) -> Shape {
    let mut shape = posed(id, &title.frame, page);
    let places = Places { size: (title.frame.width.value(page), title.frame.height.value(page)), unit: unit_of(page) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(sheet, "VerticalAlign", cell_f(1.0));
    for side in ["LeftMargin", "RightMargin"] {
        put(sheet, side, paper_length(TITLE_PADDING, page, k));
    }
    for side in ["TopMargin", "BottomMargin"] {
        put(sheet, side, cell_f(0.0));
    }
    let mut characters = Section::new("Character", None);
    characters.rows.push(index_row(0, vec![("Color", title.ink.cell()), ("Size", paper_length(TITLE_SIZE, page, k))]));
    sheet.sections.push(Arc::new(characters));
    let mut paragraphs = Section::new("Paragraph", None);
    paragraphs.rows.push(index_row(0, vec![("HorzAlign", cell_f(f64::from(title.align)))]));
    sheet.sections.push(Arc::new(paragraphs));
    if let Some(fields) = &words.fields {
        sheet.sections.push(Arc::clone(fields));
    }
    let outline = Path {
        segments: vec![
            Seg::Move(at(0.0), at(0.0)),
            Seg::Line(at(1.0), at(0.0)),
            Seg::Line(at(1.0), at(1.0)),
            Seg::Line(at(0.0), at(1.0)),
            Seg::Line(at(0.0), at(0.0)),
        ],
        filled: false,
        stroked: false,
    };
    sheet.sections.push(Arc::new(section(0, &outline, &places)));
    sheet.sections.push(Arc::new(mark_section(mark)));
    if !words.parts.is_empty() {
        shape.text = Some(Arc::new(Text { parts: words.parts.clone(), ..Text::default() }));
    }
    shape
}
