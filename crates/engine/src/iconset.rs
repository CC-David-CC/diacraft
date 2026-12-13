//! **Masters made from outline icons held as data.**
//!
//! An [`IconDef`] is one outline icon: a stable id, a name, a fixed GUID, the box it is drawn in, the weight of its stroke and its runs, each a start
//! and the lines and Bezier curves from there, as shares of the box (x to the right, y up). `cargo xtask icons` writes such data from the pinned files
//! of a permissively licensed set (`assets/icons/`; every file has its row in `ATTRIBUTION.md` and the set's notice is in `NOTICE`), so the program
//! reads no icon file and fetches nothing. [`icon_master`] makes the master of one definition and [`stencil_document`] a drawing of many, which is
//! written and opened like any stencil.
//!
//! **Editable ShapeSheet geometry, and no second picture.** A master has one `Geometry` section for each run, with `NoFill` 1, in the relative rows
//! (`RelMoveTo`, `RelLineTo`, `RelQuadBezTo`, `RelCubBezTo`), whose cells are shares of `Width` and `Height`: a resize of any proportion carries every
//! point with no formula, and each point is a cell a person can change. The line is the icon's own weight with round ends. No connection point is made:
//! which places a connector joins an icon at is not decided yet.
//!
//! **No built-in stencil holds an icon.** Nothing here is in the catalogue: a family of icons is added to it only when it is published.
//!
//! **The data is held to the caps of a master** ([`MAX_ICONS`] icons in a set, and the sections and rows of [`crate::stencil`]'s masters), though it is
//! generated: a definition out of bounds is refused and makes nothing.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, DocError, Document, Links, Master, RawAttrs, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use crate::stencil::{MASTER_SHAPE_ID, MAX_ROWS, MAX_SECTIONS, number_text};

/// The most icons of one set.
pub const MAX_ICONS: usize = 2_048;
/// The largest side of a master, in inches.
const MAX_SIDE: f64 = 100.0;
/// How far outside the box a point or a control point may be, as a share of the side.
const MARGIN: f64 = 0.5;

/// One outline icon as data.
#[derive(Clone, Copy, Debug)]
pub struct IconDef {
    /// A stable id: the set, a dot and the icon's name in the set (`tabler.bulb`).
    pub id: &'static str,
    /// The master's name.
    pub name: &'static str,
    /// The master's `UniqueID` and `BaseID`, in braces: fixed, so a drawing that holds the master is found again.
    pub guid: &'static str,
    /// The master's size, in inches.
    pub width: f64,
    pub height: f64,
    /// The weight of the line, in inches.
    pub stroke: f64,
    /// The runs, in the order they are drawn.
    pub paths: &'static [IconPath],
}

/// A run: where the pen starts and what it draws from there, at least one segment.
#[derive(Clone, Copy, Debug)]
pub struct IconPath {
    pub start: (f64, f64),
    pub segs: &'static [IconSeg],
}

/// A segment from the pen. Every number is a share of the master's box: x of its width, y of its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSeg {
    /// To (x, y).
    Line(f64, f64),
    /// A quadratic curve: the control point, then the end.
    Quad(f64, f64, f64, f64),
    /// A cubic curve: the two control points, then the end.
    Cubic(f64, f64, f64, f64, f64, f64),
}

/// One icon of a **filled** set as data: shapes filled in a few colours, and labels in words, in a labelled form and, where the set
/// has one, an unlabelled form. `cargo xtask icons` writes it from the pinned files of a filled set (`assets/icons/kubernetes/`): each form is the
/// picture as its colours stack it, one area for each colour from the bottom one up, so that the areas laid one on another in that order are the
/// picture. A family makes its masters of it; nothing here builds one.
#[derive(Clone, Copy, Debug)]
pub struct FilledIcon {
    /// A stable id: the set, a dot and the icon's name in the set (`kubernetes.pod`).
    pub id: &'static str,
    /// The icon's name in the set.
    pub name: &'static str,
    /// A fixed GUID made from the id, in braces.
    pub guid: &'static str,
    /// The box the forms are drawn in, in inches at the set's size: its proportions are the picture's.
    pub width: f64,
    pub height: f64,
    /// The form with its label.
    pub labelled: IconForm,
    /// The form without it, where the set draws one apart.
    pub unlabelled: Option<IconForm>,
}

/// One form of a filled icon: its areas, from the bottom colour up, and its labels.
#[derive(Clone, Copy, Debug)]
pub struct IconForm {
    pub layers: &'static [IconLayer],
    pub labels: &'static [IconLabel],
}

/// The area one colour shows: closed runs, each ending where it starts, filled together (an outline inside another is a hole in it).
#[derive(Clone, Copy, Debug)]
pub struct IconLayer {
    /// The colour, `0xRRGGBB`.
    pub colour: u32,
    pub paths: &'static [IconPath],
}

/// A label in words: where its line stands (shares of the box, y up, at the line's base), its size (a share of the box's height), how the line
/// stands on its point, its colour (`0xRRGGBB`) and whether it is bold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconLabel {
    pub text: &'static str,
    pub at: (f64, f64),
    pub size: f64,
    pub anchor: LabelAnchor,
    pub colour: u32,
    pub bold: bool,
}

/// Where a label's line stands on its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelAnchor {
    Start,
    Middle,
    End,
}

/// Why no master was made.
#[derive(Debug, thiserror::Error)]
pub enum IconError {
    /// A definition out of its bounds.
    #[error("icon `{id}`: {problem}")]
    Definition { id: String, problem: &'static str },
    /// No icon, or more than a set holds.
    #[error("a set holds at least 1 and at most {MAX_ICONS} icons")]
    Count,
    /// Two icons of a set that a drawing could not tell apart.
    #[error("two icons of the set have the same {0}")]
    Repeated(&'static str),
    /// The drawing did not take a master.
    #[error("the stencil cannot hold the icons: {0}")]
    Document(#[from] DocError),
}

impl IconSeg {
    /// The segment's row type and its cells, in the order of the cells: the end in `X` and `Y`, the controls in `A` to `D`.
    fn row(self) -> (&'static str, [Option<(&'static str, f64)>; 6]) {
        match self {
            IconSeg::Line(x, y) => ("RelLineTo", [Some(("X", x)), Some(("Y", y)), None, None, None, None]),
            IconSeg::Quad(a, b, x, y) => ("RelQuadBezTo", [Some(("X", x)), Some(("Y", y)), Some(("A", a)), Some(("B", b)), None, None]),
            IconSeg::Cubic(a, b, c, d, x, y) => {
                ("RelCubBezTo", [Some(("X", x)), Some(("Y", y)), Some(("A", a)), Some(("B", b)), Some(("C", c)), Some(("D", d))])
            }
        }
    }
}

/// A share is a finite number no more than [`MARGIN`] outside the box.
fn is_share(v: f64) -> bool {
    (-MARGIN..=1.0 + MARGIN).contains(&v)
}

/// A GUID in braces: `{8-4-4-4-12}` hexadecimal digits.
fn is_guid(text: &str) -> bool {
    let Some(inner) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else { return false };
    let groups: Vec<&str> = inner.split('-').collect();
    let lengths = [8, 4, 4, 4, 12];
    groups.len() == lengths.len() && groups.iter().zip(lengths).all(|(g, n)| g.len() == n && g.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// What is wrong with a definition, if anything is.
fn problem(def: &IconDef) -> Option<&'static str> {
    let plain_id = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-';
    if def.id.is_empty() || def.id.len() > 64 || !def.id.bytes().all(plain_id) {
        return Some("the id must be 1 to 64 lower case letters, digits, dots and hyphens");
    }
    if def.name.trim().is_empty() || def.name.chars().count() > 128 || def.name.chars().any(char::is_control) {
        return Some("the name must be 1 to 128 characters with no control character");
    }
    if !is_guid(def.guid) {
        return Some("the guid must be a GUID in braces");
    }
    let side = |v: f64| v > 0.0 && v <= MAX_SIDE;
    if !(side(def.width) && side(def.height)) {
        return Some("the size must be above 0 and at most 100 inches");
    }
    if !(def.stroke >= 0.0 && def.stroke <= def.width) {
        return Some("the stroke must be from 0 to the width");
    }
    outline_problem(def.paths)
}

/// What is wrong with the runs, if anything is. The caps are checked before the points are read, so a long run costs what the caps allow.
fn outline_problem(paths: &[IconPath]) -> Option<&'static str> {
    if paths.is_empty() {
        return Some("it has no path");
    }
    if paths.len() > MAX_SECTIONS {
        return Some("too many runs: a master holds at most 64");
    }
    let rows = paths.iter().fold(0_usize, |sum, p| sum.saturating_add(p.segs.len()).saturating_add(1));
    if rows > MAX_ROWS {
        return Some("too many rows: a master holds at most 1024");
    }
    for path in paths {
        if path.segs.is_empty() {
            return Some("a run draws no segment");
        }
        let numbers = path.segs.iter().flat_map(|s| s.row().1.into_iter().flatten().map(|(_, v)| v));
        if !(is_share(path.start.0) && is_share(path.start.1) && numbers.into_iter().all(is_share)) {
            return Some("a point is not a number within half a box of the box");
        }
    }
    None
}

/// The cells of a new sheet, section or row.
fn cells(list: impl IntoIterator<Item = (&'static str, Cell)>) -> Cells {
    list.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect()
}

/// A plain number constant.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length constant, in inches.
fn length(n: f64) -> Cell {
    plain(n).with_unit("IN")
}

/// A length that follows the size: a formula with the value it gives.
fn follows(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN")
}

/// A row of a section. The cells of a relative row are shares and have no unit.
fn row(ix: usize, kind: &str, shares: impl IntoIterator<Item = (&'static str, f64)>) -> Arc<Row> {
    // A run holds at most `MAX_ROWS` rows.
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    let cells = cells(shares.into_iter().map(|(name, value)| (name, plain(value))));
    Arc::new(Row { ix: Some(ix), row_type: Some(Arc::from(kind)), cells, ..Row::default() })
}

/// The `Geometry` section of run `ix`: stroked and not filled.
fn section(ix: usize, path: &IconPath) -> Arc<Section> {
    let flags = [("NoFill", 1.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 0.0), ("NoQuickDrag", 0.0)];
    let start = row(1, "RelMoveTo", [("X", path.start.0), ("Y", path.start.1)]);
    let segments = path.segs.iter().enumerate().map(|(n, seg)| {
        let (kind, shares) = seg.row();
        row(n + 2, kind, shares.into_iter().flatten())
    });
    Arc::new(Section {
        cells: cells(flags.map(|(name, on)| (name, plain(on)))),
        rows: std::iter::once(start).chain(segments).collect(),
        // A master holds at most `MAX_SECTIONS` sections.
        ..Section::new("Geometry", Some(u32::try_from(ix).unwrap_or(u32::MAX)))
    })
}

/// The one shape of an icon's master: its box at the master's origin, the text block over the whole box, its line and its runs.
fn shape(def: &IconDef) -> Shape {
    let (w, h) = (def.width, def.height);
    let still = ["Angle", "FlipX", "FlipY", "ResizeMode", "TxtAngle"].map(|name| (name, plain(0.0)));
    let placed = [
        ("PinX", follows("Width*0.5", w * 0.5)),
        ("PinY", follows("Height*0.5", h * 0.5)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", follows("Width*0.5", w * 0.5)),
        ("LocPinY", follows("Height*0.5", h * 0.5)),
        ("TxtPinX", follows("Width*0.5", w * 0.5)),
        ("TxtPinY", follows("Height*0.5", h * 0.5)),
        ("TxtLocPinX", follows("TxtWidth*0.5", w * 0.5)),
        ("TxtLocPinY", follows("TxtHeight*0.5", h * 0.5)),
        ("TxtWidth", follows("Width*1", w)),
        ("TxtHeight", follows("Height*1", h)),
        ("LineWeight", length(def.stroke)),
        // Round ends and joins, as the outline icons are drawn.
        ("LineCap", plain(0.0)),
    ];
    let sheet = Sheet {
        // Linked to the root style, as the shapes of real files are, so that the rest of the look is read from it.
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells(placed.into_iter().chain(still)),
        sections: def.paths.iter().enumerate().map(|(ix, path)| section(ix, path)).collect(),
        ..Sheet::default()
    };
    Shape {
        id: MASTER_SHAPE_ID,
        name: Some(Arc::from(def.name)),
        name_u: Some(Arc::from(def.name)),
        kind: ShapeType::Shape,
        sheet: Arc::new(sheet),
        ..Shape::new(MASTER_SHAPE_ID)
    }
}

/// The master of `def`, as it goes into a drawing under `id`. Nothing is made of a definition out of its bounds.
pub fn icon_master(def: &IconDef, id: u32) -> Result<Master, IconError> {
    if let Some(problem) = problem(def) {
        return Err(IconError::Definition { id: crate::shown(def.id, 64), problem });
    }
    let size = [("PageWidth", def.width), ("PageHeight", def.height), ("PageScale", 1.0), ("DrawingScale", 1.0)];
    let page = Sheet { cells: cells(size.map(|(name, value)| (name, length(value)))), ..Sheet::default() };
    let mut raw = RawAttrs::new();
    raw.push("BaseID", def.guid);
    Ok(Master {
        id,
        name: Some(Arc::from(def.name)),
        name_u: Some(Arc::from(def.name)),
        unique_id: Some(Arc::from(def.guid)),
        sheet: Arc::new(page),
        shapes: ShapeList::from_vec(vec![Arc::new(shape(def))]),
        raw,
        ..Master::default()
    })
}

/// A drawing that holds the master of each of `icons`, in order, with the `ID`s 1 up: what a stencil of them is written from. Two icons with one id, one
/// name (as a drop finds a master: without case, a space, a hyphen and an underscore alike) or one GUID are refused.
pub fn stencil_document(icons: &[IconDef]) -> Result<Document, IconError> {
    if icons.is_empty() || icons.len() > MAX_ICONS {
        return Err(IconError::Count);
    }
    let mut seen = BTreeSet::new();
    for def in icons {
        let name = def.name.trim().to_lowercase().replace([' ', '-'], "_");
        for (what, key) in [("id", def.id.to_owned()), ("name", name), ("GUID", def.guid.to_ascii_uppercase())] {
            if !seen.insert((what, key)) {
                return Err(IconError::Repeated(what));
            }
        }
    }
    let mut drawing = Document::new_blank();
    for (n, def) in icons.iter().enumerate() {
        // At most `MAX_ICONS` icons.
        let id = u32::try_from(n + 1).unwrap_or(u32::MAX);
        drawing.add_master(icon_master(def, id)?)?;
    }
    Ok(drawing)
}
