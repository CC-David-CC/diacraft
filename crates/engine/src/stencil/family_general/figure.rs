//! **The builder of the General batch's observed figures**: the Basic, Blocks, Decorative, Graph and Math and Venn Diagram masters whose facts `/` records.
//!
//! A family module holds two things. Its `facts.rs` is the numbers and words the spec records for each master: its sizes by units, its connection points, its control handles, its locks, its
//! menu rows and its search words. Its drawing functions are **our own geometry**, written from the spec's words about the look (M18) and nothing else: nothing is traced from, or measured on,
//! another application's drawing.
//!
//! A drawing function writes into a [`Pen`]. [`apply`] puts what the pen holds on a master's shape: the `Geometry` sections, the `Connection` points, the `Control` rows, the `User` rows,
//! the protection cells and the members of a group, and it finishes the shortcut-menu rows the catalogue has written (their flyouts, separators and ticks). Every coordinate that is no
//! constant is a **formula** (`Width*0.5`, `Controls.Row_1`), with no cached value: the master's build works it out, so a table never repeats a number a formula computes, and a resize or
//! a handle moved reshapes the figure.
//!
//! * Our rule: a control handle is a row of the `Control` section at the place the spec records, with the behaviour codes (`XCon`, `YCon`) it records. A figure reads the
//!   handle, held to its limits, so that a handle written beyond the box leaves a figure that still draws. DiaCraft's window drags no control handle yet (a gap of `docs/gaps.md`): the cell
//!   is edited in the ShapeSheet.
//! * Our rule: the menu rows are the catalogue's. A row declares an effect (`tables.rs`) only where it is a write of a cell our own geometry reads, or the
//!   Shape Data card; its tick follows that cell. No row holds an `Action` formula: the declared effects run when the shared dispatch of the shortcut menu runs them, and a row with no
//!   known effect stays greyed.
//! * Our rule: a fixed length (a corner radius, a depth) is written times the factor that a drop beyond the range of eight of the page's drawing scale wrote.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Rows, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::maths::SameMaths;
use crate::stencil::meta::{Units, exact_length};
use crate::stencil::{MASTER_SHAPE_ID, number_text};

/// What kind of shape a master is (spec M4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Kind {
    TwoD,
    /// A group of that many members.
    Group(u8),
    /// A shape with begin and end points, of that many members (0 for a shape of one piece).
    OneD(u8),
}

/// A connection point as the spec records it (M7): the place as shares of the box (in inches in the shape's own frame for a one-dimensional master), and the way a connector arrives, in
/// degrees anticlockwise from the x axis (`None` for no direction).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Mark {
    pub x: f64,
    pub y: f64,
    pub arrival: Option<f64>,
    /// An inward and outward point (`Type` 2); the rest are inward (`Type` 0).
    pub both: bool,
    /// The name of the row, for a point the spec names.
    pub row: Option<&'static str>,
}

/// A control handle as the spec records it (M8): the place as shares of the box (inches for a one-dimensional master) and its two behaviour codes.
#[allow(dead_code, reason = "a transcription of the spec: whether a handle shows is held by its codes")]
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Handle {
    pub name: Option<&'static str>,
    pub hidden: bool,
    pub x: f64,
    pub y: f64,
    pub xcon: u8,
    pub ycon: u8,
    pub glue: bool,
}

/// A shortcut-menu row as the spec records it (M11): its label and how the menu shows it.
#[allow(dead_code, reason = "a transcription of the spec: the catalogue writes how a row shows")]
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Act {
    pub label: &'static str,
    pub hidden: bool,
    pub flyout: bool,
    pub separator: bool,
    pub checked: bool,
}

/// What the spec records of a master. The drawing reads the points, handles, locks, rows and `User` values; the family's tests hold the catalogue's names, sizes and order to the rest.
#[allow(dead_code, reason = "the names, places and sizes are an independent transcription that the tests hold the catalogue's tables to")]
#[derive(Debug)]
pub(in crate::stencil) struct Facts {
    pub id: &'static str,
    /// The name a person reads (M1).
    pub name: &'static str,
    /// The universal name of the reference master, the key that maps a drawing's master to DiaCraft's.
    pub imported: &'static str,
    /// The place in DiaCraft's order, from 1.
    pub place: u16,
    /// The place in the reference stencil, from 1: its first ones are the stencil's Quick Shapes.
    pub reference_place: u16,
    pub kind: Kind,
    /// The width and height in millimetres (M5, the metric file); for a one-dimensional master, the frame it reads, whose height may be 0.
    pub metric_mm: (f64, f64),
    /// The size in inches of the US file with the number of repositories it rests on, where M5 gives one: `None` means unknown.
    pub us_in: Option<(f64, f64, u16)>,
    /// For a one-dimensional master, the way from its begin to its end in the metric file, in millimetres.
    pub vector_mm: Option<(f64, f64)>,
    pub points: &'static [Mark],
    pub handles: &'static [Handle],
    /// The protection cells that are on (M9).
    pub locks: &'static [&'static str],
    pub actions: &'static [Act],
    /// The `User` values the tester read (M12), as the spec writes them.
    pub user: &'static [(&'static str, &'static str)],
    pub search: &'static str,
}

impl Facts {
    /// The width and height of the metric file's drop, in inches.
    pub(in crate::stencil) fn metric_inches(&self) -> (f64, f64) {
        (self.metric_mm.0 / MM_PER_INCH, self.metric_mm.1 / MM_PER_INCH)
    }

    /// The size in the US file, in inches: the one the spec gives, and the metric size where it gives none (ours: an unknown US size stays unknown in the facts, and a drop
    /// on a US page takes the metric size until a tester reads it).
    #[cfg(test)]
    pub(in crate::stencil) fn us_inches(&self) -> (f64, f64) {
        self.us_in.map_or_else(|| self.metric_inches(), |(w, h, _)| (w, h))
    }

    pub(in crate::stencil) fn one_d(&self) -> bool {
        matches!(self.kind, Kind::OneD(_))
    }

    /// A one-dimensional figure with no height of its own.
    #[cfg(test)]
    pub(in crate::stencil) fn flat(&self) -> bool {
        self.one_d() && self.metric_mm.1 == 0.0
    }
}

const MM_PER_INCH: f64 = 25.4;

/// A coordinate: a constant number of inches, a share of the width or the height, or a formula.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum E {
    N(f64),
    W(f64),
    H(f64),
    F(String),
}

/// `Width*k`.
pub(in crate::stencil) fn w(k: f64) -> E {
    E::W(k)
}

/// `Height*k`.
pub(in crate::stencil) fn h(k: f64) -> E {
    E::H(k)
}

/// A formula.
pub(in crate::stencil) fn f(text: impl Into<String>) -> E {
    E::F(text.into())
}

/// The share of the side `of` (`Width` or `Height`) that `text` says (`0`, the side, the side times a number, either with a minus), if it says one.
fn share_of_side(text: &str, of: &str) -> Option<f64> {
    let mut rest = text;
    let mut negative = false;
    while let Some(after) = rest.strip_prefix('-') {
        negative = !negative;
        rest = after;
    }
    let share = match rest {
        "0" => 0.0,
        _ if rest == of => 1.0,
        _ => rest.strip_prefix(of)?.strip_prefix('*')?.parse().ok()?,
    };
    Some(if negative { -share } else { share })
}

/// The share `k` of the side `of`.
fn side(of: &str, k: f64) -> E {
    if of == "Width" { w(k) } else { h(k) }
}

/// The place `text` along `of`, seen from the other side of the box. A place that is a share of the side stays one, which a writer reads as the box's own point.
pub(in crate::stencil) fn mirrored_place(text: &str, of: &str) -> E {
    share_of_side(text, of).map_or_else(|| f(format!("{of}-({text})")), |k| side(of, 1.0 - k))
}

/// The place `offset` from the middle of the side `of`, a share of the side where the offset is one.
pub(in crate::stencil) fn from_middle(offset: &str, of: &str) -> E {
    share_of_side(offset, of).map_or_else(|| f(format!("{of}*0.5+{offset}")), |k| side(of, 0.5 + k))
}

/// The constant 0.
pub(in crate::stencil) const Z: E = E::N(0.0);

impl E {
    /// The text of the expression, which a formula can hold.
    pub(in crate::stencil) fn text(&self) -> String {
        let share = |of: &str, k: f64| {
            if k == 0.0 {
                "0".to_owned()
            } else if k == 1.0 {
                of.to_owned()
            } else {
                format!("{of}*{}", number_text(k))
            }
        };
        match self {
            E::N(n) => number_text(*n),
            E::W(k) => share("Width", *k),
            E::H(k) => share("Height", *k),
            E::F(text) => text.clone(),
        }
    }

    /// The sum of two expressions, as one share of the box where both are shares of the same side: a point beside another says `Width`, not `Width*0.5+Width*0.5`, which a writer
    /// reads as the box's own point.
    fn plus(&self, other: &E) -> E {
        match (self, other) {
            (E::N(a), E::N(b)) => E::N(a + b),
            (E::W(a), E::W(b)) => E::W(a + b),
            (E::H(a), E::H(b)) => E::H(a + b),
            (E::N(zero), e) | (e, E::N(zero)) if *zero == 0.0 => e.clone(),
            (a, b) => E::F(format!("{}+{}", a.text(), b.text())),
        }
    }

    /// The cell: the formula with no value yet, or the constant.
    fn cell(&self) -> Cell {
        match self {
            E::N(n) => constant_length(*n),
            // A formula that is a number alone is that number.
            E::F(text) if text.parse::<f64>().is_ok() => constant_length(text.parse().unwrap_or_default()),
            E::W(k) | E::H(k) if *k == 0.0 => constant_length(0.0),
            other => Cell::with_formula(&other.text(), None).with_unit("IN"),
        }
    }

    /// A plain number cell: a formula with no unit.
    fn number_cell(&self) -> Cell {
        match self {
            E::N(n) => Cell::constant(Value::from_text(&number_text(*n))),
            other => Cell::with_formula(&other.text(), None),
        }
    }
}

fn constant_length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

/// A length of `n` inches that shows points, as line weights and text sizes do, on a metric page too.
fn points_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("PT")
}

fn constant_number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// One row of a path.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum Seg {
    Move(E, E),
    Line(E, E),
    /// An elliptical arc to `to` through `via`, whose axes are along the box's and have the ratio `ratio` (x over y).
    Arc {
        to: (E, E),
        via: (E, E),
        ratio: E,
    },
    /// The ellipse about `centre` with the half axes `rx` and `ry`; it is the whole path.
    Ellipse {
        centre: (E, E),
        rx: E,
        ry: E,
    },
}

/// A `Geometry` section.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Path {
    pub segs: Vec<Seg>,
    pub fill: bool,
    pub stroke: bool,
    /// A formula that hides the section (`NoShow`).
    pub hidden: Option<String>,
}

impl Path {
    /// A filled and stroked path from `at`.
    pub(in crate::stencil) fn from(x: E, y: E) -> Path {
        Path { segs: vec![Seg::Move(x, y)], fill: true, stroke: true, hidden: None }
    }

    pub(in crate::stencil) fn line(mut self, x: E, y: E) -> Path {
        self.segs.push(Seg::Line(x, y));
        self
    }

    pub(in crate::stencil) fn arc(mut self, to: (E, E), via: (E, E), ratio: E) -> Path {
        self.segs.push(Seg::Arc { to, via, ratio });
        self
    }

    /// Strokes only: no fill (`NoFill` 1).
    pub(in crate::stencil) fn open(mut self) -> Path {
        self.fill = false;
        self
    }

    /// Fills only: no line (`NoLine` 1).
    pub(in crate::stencil) fn unlined(mut self) -> Path {
        self.stroke = false;
        self
    }

    /// Hidden while `formula` is true.
    pub(in crate::stencil) fn hidden_when(mut self, formula: impl Into<String>) -> Path {
        self.hidden = Some(formula.into());
        self
    }

    /// A closed polygon through `points`, which comes back to its first.
    pub(in crate::stencil) fn polygon(points: Vec<(E, E)>) -> Path {
        let mut rest = points.into_iter();
        let Some((x, y)) = rest.next() else { return Path { segs: Vec::new(), fill: true, stroke: true, hidden: None } };
        let mut path = Path::from(x.clone(), y.clone());
        for (px, py) in rest {
            path = path.line(px, py);
        }
        path.line(x, y)
    }

    /// A closed polygon through shares of the box.
    pub(in crate::stencil) fn shares(points: &[(f64, f64)]) -> Path {
        Path::polygon(points.iter().map(|(x, y)| (w(*x), h(*y))).collect())
    }

    /// The ellipse about `centre` with the half axes `rx` and `ry`.
    pub(in crate::stencil) fn ellipse(centre: (E, E), rx: E, ry: E) -> Path {
        Path { segs: vec![Seg::Ellipse { centre, rx, ry }], fill: true, stroke: true, hidden: None }
    }

    /// The ellipse that fills the box.
    pub(in crate::stencil) fn full_ellipse() -> Path {
        Path::ellipse((w(0.5), h(0.5)), w(0.5), h(0.5))
    }
}

/// A member of a group figure: what it draws and how it differs from the group. Its frame is the group's whole box unless it says otherwise.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Member {
    pub name: &'static str,
    pub paths: Vec<Path>,
    /// The frame, as formulas of the group (`Sheet.5!`): pin, width and height. `None` for the whole box of the group.
    pub frame: Option<[String; 4]>,
    /// Cells of the member's own: its fill, its line pattern.
    pub cells: Vec<(&'static str, Cell)>,
    /// The words the member shows when it is dropped.
    pub text: Option<&'static str>,
    /// The size of its text, in inches.
    pub text_height: Option<f64>,
    /// A control handle of the member's own that sets where its words stand: where it starts, as formulas of the member.
    pub text_handle: Option<(&'static str, String)>,
}

impl Member {
    /// A member over the group's whole box that draws `paths`.
    pub(in crate::stencil) fn new(name: &'static str, paths: Vec<Path>) -> Member {
        Member { name, paths, frame: None, cells: Vec::new(), text: None, text_height: None, text_handle: None }
    }

    /// A fill of a tint of the group's fill: lighter for a positive `percent`, darker for a negative one, which follows the group's colour and its theme.
    pub(in crate::stencil) fn tinted(mut self, percent: i32) -> Member {
        let call = if percent >= 0 { "TINT" } else { "SHADE" };
        self.cells
            .push(("FillForegnd", Cell::with_formula(&format!("{call}(Sheet.{MASTER_SHAPE_ID}!FillForegnd,{})", percent.unsigned_abs()), None)));
        self
    }

    pub(in crate::stencil) fn cell(mut self, name: &'static str, cell: Cell) -> Member {
        self.cells.push((name, cell));
        self
    }

    /// The size of the member's text, in points.
    pub(in crate::stencil) fn text_size(mut self, points: f64) -> Member {
        self.text_height = Some(points / 72.0);
        self
    }
}

/// A `User` row: its name and its value.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum UserValue {
    Number(E),
    Length(E),
    Flag(bool),
    /// A point, `PNT(x,y)`, held as it is written.
    Point(&'static str),
}

/// What a drawing function writes.
pub(in crate::stencil) struct Pen {
    pub facts: &'static Facts,
    /// Whether the shape being built is a member of a group, whose length factor is the group's.
    pub paths: Vec<Path>,
    pub members: Vec<Member>,
    users: Vec<(&'static str, UserValue)>,
    handles: Vec<(usize, E, E)>,
    points: Vec<(usize, E, E)>,
    /// The rows whose tick follows a cell: the label and the formula.
    ticks: Vec<(&'static str, String)>,
    cells: Vec<(&'static str, Cell)>,
    text_size: Option<f64>,
    /// The words the shape shows on drop.
    words: Option<&'static str>,
}

impl Pen {
    pub(in crate::stencil) fn new(facts: &'static Facts) -> Pen {
        Pen {
            facts,
            paths: Vec::new(),
            members: Vec::new(),
            users: Vec::new(),
            handles: Vec::new(),
            points: Vec::new(),
            ticks: Vec::new(),
            cells: Vec::new(),
            text_size: None,
            words: None,
        }
    }

    /// Adds a path of the shape's own geometry.
    pub(in crate::stencil) fn path(&mut self, path: Path) {
        self.paths.push(path);
    }

    /// Adds a member of the group.
    pub(in crate::stencil) fn member(&mut self, member: Member) {
        self.members.push(member);
    }

    /// Draws the members over the group's own figure, which a group draws over them without it (`DisplayMode` 1): a face's eyes on its disc, a lid on its cylinder.
    pub(in crate::stencil) fn members_over(&mut self) {
        self.number("DisplayMode", 1.0);
    }

    /// The text of the name of the `Controls` row of handle `at` (from 0).
    pub(in crate::stencil) fn row_of(&self, at: usize) -> String {
        match self.facts.handles.get(at).and_then(|h| h.name) {
            Some(name) => name.to_owned(),
            None => format!("Row_{}", at.saturating_add(1)),
        }
    }

    /// The x of handle `at` in a formula of the top shape.
    pub(in crate::stencil) fn hx(&self, at: usize) -> String {
        format!("Controls.{}", self.row_of(at))
    }

    /// The y of handle `at` in a formula of the top shape.
    pub(in crate::stencil) fn hy(&self, at: usize) -> String {
        format!("Controls.{}.Y", self.row_of(at))
    }

    /// Sets the formulas a handle starts with, in the place of the shares the spec records: a handle that holds a fixed length from an edge is written with it.
    pub(in crate::stencil) fn handle_at(&mut self, at: usize, x: E, y: E) {
        self.handles.push((at, x, y));
    }

    /// Sets the formulas of connection point `at` (from 0), in the place of the shares the spec records: a point that follows a handle reads it.
    pub(in crate::stencil) fn point_at(&mut self, at: usize, x: E, y: E) {
        self.points.push((at, x, y));
    }

    pub(in crate::stencil) fn user(&mut self, name: &'static str, value: UserValue) {
        self.users.push((name, value));
    }

    /// The menu row of `label` shows a tick while `checked` is true. What a row does is the catalogue's declaration (`tables.rs`).
    pub(in crate::stencil) fn tick(&mut self, label: &'static str, checked: impl Into<String>) {
        self.ticks.push((label, checked.into()));
    }

    pub(in crate::stencil) fn set(&mut self, name: &'static str, cell: Cell) {
        self.cells.push((name, cell));
    }

    /// A cell holding a number with no unit.
    pub(in crate::stencil) fn number(&mut self, name: &'static str, value: f64) {
        self.set(name, constant_number(value));
    }

    /// A cell holding a formula in inches.
    pub(in crate::stencil) fn length(&mut self, name: &'static str, formula: impl Into<String>) {
        self.set(name, E::F(formula.into()).cell());
    }

    /// The words the shape shows when it is dropped.
    pub(in crate::stencil) fn words(&mut self, words: &'static str) {
        self.words = Some(words);
    }

    /// The line weight of the master's shape, in points.
    pub(in crate::stencil) fn line_points(&mut self, points: f64) {
        self.set("LineWeight", points_cell(points / 72.0));
    }

    /// The text size of the master, in points.
    pub(in crate::stencil) fn text_points(&mut self, points: f64) {
        self.text_size = Some(points / 72.0);
    }

    /// The text block as shares of the box (width and height), centred.
    pub(in crate::stencil) fn text_block(&mut self, width: f64, height: f64) {
        for (name, formula) in [
            ("TxtPinX", "Width*0.5".to_owned()),
            ("TxtPinY", "Height*0.5".to_owned()),
            ("TxtWidth", format!("Width*{}", number_text(width))),
            ("TxtHeight", format!("Height*{}", number_text(height))),
            ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
            ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
        ] {
            self.length(name, formula);
        }
    }
}

/// The text of a fixed length of `mm` millimetres on the master's paper, which follows the page's drop scale.
pub(in crate::stencil) fn mm(mm: f64) -> String {
    format!("{}*{}", number_text(mm / MM_PER_INCH), drop_factor(Factor::Shape))
}

/// A place of a one-dimensional master, given in inches of its own frame, which follows the page's drop scale as a fixed length does.
pub(in crate::stencil) fn own_inches(inches: f64) -> E {
    if inches == 0.0 { E::N(0.0) } else { E::F(mm(inches * MM_PER_INCH)) }
}

/// The same inside a member of a group, whose factor is the group's.
pub(in crate::stencil) fn mm_member(mm: f64) -> String {
    format!("{}*{}", number_text(mm / MM_PER_INCH), drop_factor(Factor::Group))
}

fn section_of(name: &str, ix: Option<u32>, flags: Vec<(&str, Cell)>, rows: Vec<Arc<Row>>) -> Section {
    let cells = flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Section { cells, rows: Rows::from(rows), ..Section::new(name, ix) }
}

fn row_of(ix: Option<u32>, name: Option<&str>, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let cells = cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Arc::new(Row { ix, name: name.map(Arc::from), row_type: row_type.map(Arc::from), cells, ..Row::default() })
}

fn seg_row(ix: u32, seg: &Seg) -> Arc<Row> {
    match seg {
        Seg::Move(x, y) => row_of(Some(ix), None, Some("MoveTo"), vec![("X", x.cell()), ("Y", y.cell())]),
        Seg::Line(x, y) => row_of(Some(ix), None, Some("LineTo"), vec![("X", x.cell()), ("Y", y.cell())]),
        Seg::Arc { to, via, ratio } => row_of(
            Some(ix),
            None,
            Some("EllipticalArcTo"),
            vec![
                ("X", to.0.cell()),
                ("Y", to.1.cell()),
                ("A", via.0.cell()),
                ("B", via.1.cell()),
                ("C", constant_number(0.0)),
                ("D", ratio.number_cell()),
            ],
        ),
        Seg::Ellipse { centre, rx, ry } => {
            // The centre, a point to its right and a point above it.
            let right = centre.0.plus(rx);
            let above = centre.1.plus(ry);
            row_of(
                Some(ix),
                None,
                Some("Ellipse"),
                vec![
                    ("X", centre.0.cell()),
                    ("Y", centre.1.cell()),
                    ("A", right.cell()),
                    ("B", centre.1.cell()),
                    ("C", centre.0.cell()),
                    ("D", above.cell()),
                ],
            )
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` 0 up.
pub(in crate::stencil) fn geometry(paths: &[Path]) -> Vec<Arc<Section>> {
    paths
        .iter()
        .enumerate()
        .map(|(n, path)| {
            let flag = |on: bool| constant_number(if on { 1.0 } else { 0.0 });
            let no_show = path.hidden.as_ref().map_or_else(|| constant_number(0.0), |formula| Cell::with_formula(formula, None));
            let flags = vec![
                ("NoFill", flag(!path.fill)),
                ("NoLine", flag(!path.stroke)),
                ("NoShow", no_show),
                ("NoSnap", flag(false)),
                ("NoQuickDrag", flag(false)),
            ];
            let rows = path.segs.iter().enumerate().map(|(i, seg)| seg_row(u32::try_from(i + 1).unwrap_or(u32::MAX), seg)).collect();
            Arc::new(section_of("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)), flags, rows))
        })
        .collect()
}

/// The way a connector leaves a point that one arrives at going `arrival` degrees (`DirX`, `DirY`); no direction is 0, 0.
pub(in crate::stencil) fn leaving(arrival: Option<f64>) -> (f64, f64) {
    match arrival {
        None => (0.0, 0.0),
        Some(degrees) => {
            let turn = (degrees + 180.0).to_radians();
            // Six places keep an axis an axis: the cosine of 90 degrees is not left a hair from 0.
            let tidy = |v: f64| {
                let v = (v * 1.0e6).round() / 1.0e6;
                if v == 0.0 { 0.0 } else { v }
            };
            (tidy(turn.same_cos()), tidy(turn.same_sin()))
        }
    }
}

/// The `Connection` section: the points the spec records, at the formulas the pen set for the ones that follow a handle.
fn connections(pen: &Pen) -> Option<Arc<Section>> {
    if pen.facts.points.is_empty() {
        return None;
    }
    let one_d = pen.facts.one_d();
    let rows = pen
        .facts
        .points
        .iter()
        .enumerate()
        .map(|(i, mark)| {
            let ix = u32::try_from(i).unwrap_or(u32::MAX);
            let (x, y) = match pen.points.iter().rev().find(|(at, _, _)| *at == i) {
                Some((_, x, y)) => (x.cell(), y.cell()),
                None if one_d => (own_inches(mark.x).cell(), own_inches(mark.y).cell()),
                None => (w(mark.x).cell(), h(mark.y).cell()),
            };
            let (dx, dy) = leaving(mark.arrival);
            let kind = if mark.both { 2.0 } else { 0.0 };
            let cells = vec![("X", x), ("Y", y), ("DirX", constant_number(dx)), ("DirY", constant_number(dy)), ("Type", constant_number(kind))];
            match mark.row {
                Some(name) => row_of(None, Some(name), None, cells),
                None => row_of(Some(ix), None, None, cells),
            }
        })
        .collect();
    Some(Arc::new(section_of("Connection", None, Vec::new(), rows)))
}

/// The `Control` section (a formula spells it `Controls.`): a row for each handle the spec records.
fn controls(pen: &Pen) -> Option<Arc<Section>> {
    if pen.facts.handles.is_empty() {
        return None;
    }
    let one_d = pen.facts.one_d();
    let rows = pen
        .facts
        .handles
        .iter()
        .enumerate()
        .map(|(i, handle)| {
            let name = pen.row_of(i);
            let (x, y) = match pen.handles.iter().rev().find(|(at, _, _)| *at == i) {
                Some((_, x, y)) => (x.clone(), y.clone()),
                None => default_place(handle, one_d, pen.facts.metric_inches()),
            };
            let cells = vec![
                ("X", x.cell()),
                ("Y", y.cell()),
                ("XDyn", E::F(format!("Controls.{name}")).cell()),
                ("YDyn", E::F(format!("Controls.{name}.Y")).cell()),
                ("XCon", constant_number(f64::from(handle.xcon))),
                ("YCon", constant_number(f64::from(handle.ycon))),
                ("CanGlue", constant_number(if handle.glue { 1.0 } else { 0.0 }).with_unit("BOOL")),
            ];
            row_of(None, Some(&name), None, cells)
        })
        .collect();
    Some(Arc::new(section_of("Control", None, Vec::new(), rows)))
}

/// The formulas a handle starts with when the drawing sets none: shares of the box, and where the spec says it keeps a distance (codes 2 to 4), that distance.
fn default_place(handle: &Handle, one_d: bool, metric: (f64, f64)) -> (E, E) {
    if one_d {
        return (own_inches(handle.x), own_inches(handle.y));
    }
    let axis = |code: u8, share: f64, size: f64, of: &str| {
        let millimetres = |share_of: f64| mm(share_of * size * MM_PER_INCH);
        match code % 5 {
            // Moves with the shape in proportion.
            0 | 1 => {
                if of == "Width" {
                    w(share)
                } else {
                    h(share)
                }
            }
            // Keeps its distance from the left edge or the bottom.
            2 => E::F(millimetres(share)),
            // Keeps its distance from the centre.
            3 => E::F(format!("{of}*0.5+{}", millimetres(share - 0.5))),
            // Keeps its distance from the right edge or the top.
            _ => E::F(format!("{of}-{}", millimetres(1.0 - share))),
        }
    };
    (axis(handle.xcon, handle.x, metric.0, "Width"), axis(handle.ycon, handle.y, metric.1, "Height"))
}

/// The row name of a menu label: its letters and digits.
pub(in crate::stencil) fn row_name(label: &str) -> String {
    label.chars().filter(char::is_ascii_alphanumeric).collect()
}

/// Gives a one-dimensional figure that has a height, or whose ends are not level, or that places its own text block, a frame of its own (**GEN-1D-1**, ours; a drop keeps it):
/// its ends the master's vector apart (the US length where the spec records one, along the same line), the pin midway between them, the width their distance, the angle
/// theirs, and the height the figure's, a fixed length. Another level figure of no height keeps the frame every link of that kind drops with. A drop would write that frame
/// over a text block of the figure's own, which then no longer follows its handles.
pub(in crate::stencil) fn frame(facts: &Facts, units: Units, shape: &mut Shape) {
    let (_, metric_high) = facts.metric_mm;
    let own_text = shape.sheet.cell("TxtPinX").is_some();
    let Some((vx, vy)) = facts.vector_mm.filter(|(_, vy)| facts.one_d() && (metric_high != 0.0 || *vy != 0.0 || own_text)) else { return };
    // The metric vector is the spec's own; a US length is laid along the same line.
    let (scale, high) = match (units, facts.us_in) {
        (Units::Us, Some((long, high, _))) => (long * MM_PER_INCH / vx.same_hypot(vy), high * MM_PER_INCH),
        _ => (1.0, metric_high),
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The ends keep every digit of the vector, which a drop reads from these cells.
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", vx * scale / MM_PER_INCH), ("EndY", vy * scale / MM_PER_INCH)] {
        put(sheet, &CellAddr::direct(name), exact_length(value));
    }
    let height = if high == 0.0 { "0".to_owned() } else { mm(high) };
    for (name, formula) in [
        ("PinX", "GUARD((BeginX+EndX)/2)"),
        ("PinY", "GUARD((BeginY+EndY)/2)"),
        ("Width", "GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))"),
        ("Height", height.as_str()),
        ("LocPinX", "Width*0.5"),
        ("LocPinY", "Height*0.5"),
        ("Angle", "GUARD(ATAN2(EndY-BeginY,EndX-BeginX))"),
    ] {
        let cell = Cell::with_formula(formula, None);
        put(sheet, &CellAddr::direct(name), if name == "Angle" { cell } else { cell.with_unit("IN") });
    }
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none; a write it does refuse (a row a drawing
/// deleted) is reported and leaves the sheet as it was, never taking the build down.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a built cell at {addr:?} was refused: {why}");
    }
}

/// Finishes the shortcut-menu rows the catalogue has written: a flyout item, a separator above an item, and the tick of a row whose effect follows a cell.
fn finish_menu(pen: &Pen, sheet: &mut Sheet) {
    let Some(section) = sheet.sections.iter().find(|s| s.name.as_str() == "Actions") else { return };
    let rows: Vec<Arc<str>> = section.rows.iter().filter_map(|row| row.name.clone()).collect();
    for name in rows {
        let Some(act) = pen.facts.actions.iter().find(|act| *name == *row_name(act.label)) else { continue };
        let checked = pen.ticks.iter().find(|(label, _)| *label == act.label).map(|(_, formula)| formula.as_str());
        let mut boolean =
            |cell: &str, value: Cell| put(sheet, &CellAddr::in_row("Actions", None, RowKey::name(name.as_ref()), cell), value.with_unit("BOOL"));
        if act.flyout {
            boolean("FlyoutChild", constant_number(1.0));
        }
        if act.separator {
            boolean("BeginGroup", constant_number(1.0));
        }
        if let Some(formula) = checked {
            boolean("Checked", Cell::with_formula(formula, None));
        }
    }
}

/// The `User` section: the rows the drawing holds.
fn users(pen: &Pen) -> Option<Arc<Section>> {
    if pen.users.is_empty() {
        return None;
    }
    let rows = pen
        .users
        .iter()
        .map(|(name, value)| {
            let cell = match value {
                UserValue::Number(e) => e.number_cell(),
                UserValue::Length(e) => e.cell(),
                UserValue::Flag(on) => constant_number(if *on { 1.0 } else { 0.0 }).with_unit("BOOL"),
                UserValue::Point(text) => Cell::constant(Value::from_text(text)).with_unit("PNT"),
            };
            row_of(None, Some(name), None, vec![("Value", cell)])
        })
        .collect();
    Some(Arc::new(section_of("User", None, Vec::new(), rows)))
}

/// A `Character` section of one row that gives the text its size, in inches.
fn character(size: f64) -> Arc<Section> {
    let row = row_of(Some(0), None, None, vec![("Size", points_cell(size))]);
    Arc::new(section_of("Character", None, Vec::new(), vec![row]))
}

/// The row of a member's text handle.
const TEXT_HANDLE: &str = "Row_1";

/// The `Control` section of a member whose handle sets where its words stand: moved in both directions, gluing to nothing (codes 0, 0).
fn text_control(x: E, y: E) -> Arc<Section> {
    let cells = vec![
        ("X", x.cell()),
        ("Y", y.cell()),
        ("XDyn", E::F(format!("Controls.{TEXT_HANDLE}")).cell()),
        ("YDyn", E::F(format!("Controls.{TEXT_HANDLE}.Y")).cell()),
        ("XCon", constant_number(0.0)),
        ("YCon", constant_number(0.0)),
        ("CanGlue", constant_number(0.0).with_unit("BOOL")),
    ];
    Arc::new(section_of("Control", None, Vec::new(), vec![row_of(None, Some(TEXT_HANDLE), None, cells)]))
}

/// A member's shape: its frame as guarded formulas of the group, its paths and its own cells.
fn member_shape(place: usize, member: &Member) -> Shape {
    let id = MASTER_SHAPE_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let frame = member
        .frame
        .clone()
        .unwrap_or_else(|| [format!("{group}!Width*0.5"), format!("{group}!Height*0.5"), format!("{group}!Width"), format!("{group}!Height")]);
    let mut cells: Vec<(&str, Cell)> = Vec::new();
    for (name, text) in ["PinX", "PinY", "Width", "Height"].into_iter().zip(frame.iter()) {
        cells.push((name, Cell::with_formula(&format!("GUARD({text})"), None).with_unit("IN")));
    }
    cells.push(("LocPinX", Cell::with_formula("Width*0.5", None).with_unit("IN")));
    cells.push(("LocPinY", Cell::with_formula("Height*0.5", None).with_unit("IN")));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        cells.push((flat, constant_number(0.0)));
    }
    for (name, cell) in &member.cells {
        cells.push((name, cell.clone()));
    }
    let handle = member.text_handle.as_ref().map(|(x, y)| {
        cells.push(("TxtPinX", E::F(format!("Controls.{TEXT_HANDLE}")).cell()));
        cells.push(("TxtPinY", E::F(format!("Controls.{TEXT_HANDLE}.Y")).cell()));
        text_control(E::F((*x).to_owned()), E::F(y.clone()))
    });
    let sheet = Sheet {
        links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        sections: geometry(&member.paths).into_iter().chain(member.text_height.map(character)).chain(handle).collect(),
        ..Sheet::default()
    };
    let text = member.text.map(|words| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    Shape {
        id,
        name: Some(Arc::from(member.name)),
        name_u: Some(Arc::from(member.name)),
        kind: ShapeType::Shape,
        sheet: Arc::new(sheet),
        text,
        ..Shape::new(id)
    }
}

/// Puts what the pen holds on the shape of a master, in the place of whatever geometry and points it had.
pub(in crate::stencil) fn apply(pen: Pen, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let sized = pen.text_size.is_some();
    sheet.remove_sections(|s| matches!(s.name.as_str(), "Geometry" | "Connection" | "Control") || (sized && s.name.as_str() == "Character"));
    let made = geometry(&pen.paths).into_iter().chain(connections(&pen)).chain(controls(&pen)).chain(users(&pen)).chain(pen.text_size.map(character));
    for section in made {
        sheet.push_section(section);
    }
    finish_menu(&pen, sheet);
    for lock in pen.facts.locks {
        put(sheet, &CellAddr::direct(lock), constant_number(1.0));
    }
    for (name, cell) in &pen.cells {
        put(sheet, &CellAddr::direct(name), cell.clone());
    }
    if let Some(words) = pen.words {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }
    if !pen.members.is_empty() {
        let members: Vec<Arc<Shape>> = pen.members.iter().enumerate().map(|(place, m)| Arc::new(member_shape(place, m))).collect();
        shape.kind = ShapeType::Group;
        shape.children = ShapeList::from_vec(members);
    }
}

#[cfg(test)]
pub(crate) mod harness_tests;
