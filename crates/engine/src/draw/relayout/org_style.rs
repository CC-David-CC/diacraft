//! An organization chart style family applied to the cards of a page: `stencil/orgchart/families.rs` says what each family is, `docs/editing-commands.md` ("Org chart style
//! families") lists the rules.
//!
//! A family is **cells of the position's own**, over its master's: the shape keeps its `ID`, text, Shape Data, picture, connection points, glue and layout cells, and one undo takes a family away
//! whole. A card is drawn by its own `Geometry` sections (the silhouette, the portrait slot, the tick), its fill (one ink, or a gradient of hard-edged bands), its line (one ink and weight for the
//! outline, the slot and the tick), a shadow for the sheet behind a card, a text block and the characters' colour and size. Every length of the drawing is a formula of the card's own `Width` and
//! `Height` by way of the user cell `User.DiaCraftOrgUnit`, so a resize keeps the proportions (the size of the words is a number of paper points). The chart's connectors
//! become the ink bus.
//!
//! * A change styles **every position of the page** and every connector that links two of them, as one undo step: the connectors become the ink bus.
//! * The cells of the shape's own that a family writes over are kept in the user rows `User.DiaCraftOrgKept_*`, and the **default** gives them back; a cell the shape inherited
//!   inherits again.
//! * The picture of a position is its own and stays: it is drawn in the family's slot, or held and not shown by a family with none.
//! * A tall family ([`Family::tall`]) makes a card that is as wide as it is high or wider into a card four wide to five high: `Height` times 1.25, `Width` the old `Height`; the pin
//!   stays. The next family gives the size back unless the person has resized the card. Drawing a card again for its picture never changes its size.
//! * The change is refused whole, in words that name the shape, when a position or a connector it would write is on a locked layer, has `LockFormat`, or holds
//!   a `GUARD` formula in a cell it writes (or, for a tall family, has `LockWidth`, `LockHeight` or `LockAspect`); it is for the chart of one page.
//! * The name and the title are at most [`TEXT_MOST`] on paper (the recipe's 11 px at 96 to the inch). Where the card's text does not stand in its block with every word
//!   whole at that size, as the renderer lays it out, the family takes the largest size down to [`TEXT_LEAST`] at which it does; where none does, the least, or the most on a card that
//!   holds a size of a person's own. It is worked out when the family is chosen and written as a number. A size is a family's to set when the shape inherits it, when it is the number a
//!   family wrote (kept in `User.DiaCraftOrgText`), or, on a card with no family, when it is the size a position drops with for that line. Any other size is a person's own: no family and
//!   no default changes it, and no lock of its cell is asked. The default gives a family's sizes back.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use std::sync::{Arc, OnceLock};

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, Cells, Document, FormulaSlot, Lookup, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeRef,
    SheetRef, Text, TextPart, Value,
};
use diacraft_fonts::FontDb;
use diacraft_render::{TextMeasurer, with_text_measurer};
use diacraft_sort::SharedSort as _;

use super::super::settle::settle;
use super::super::{End, Problem, add_connector_above, drop_shape, layers, shape_mut, units_per_inch, write_cells};
use super::org::{self, Position};
use super::org_group::{self, Form, Member, Part, Parts, Role, TextHomes};
use super::org_picture;
use crate::draw::decor::Ink;
use crate::stencil::orgchart::DROPPED_SIZE;
use crate::stencil::orgchart::families::{
    At, Backing, Bands, CardFill, Family, Line, NOMINAL, Silhouette, Slot, SlotKind, Stop, TALL, TEXT_LEAST, TEXT_MOST, TEXT_STEPS, Tick, Words,
    family,
};
use crate::stencil::{self, number_text};

/// The user row that names a shape's family.
pub const STYLE_ROW: &str = "DiaCraftOrgStyle";

/// The user row that holds a card's unit, and the one that holds the radius of a capsule's ends.
const UNIT_ROW: &str = "DiaCraftOrgUnit";
const ROUND_ROW: &str = "DiaCraftOrgRound";

/// The user row that holds the size a family gave the words, by which that size is told from one a person set.
const TEXT_ROW: &str = "DiaCraftOrgText";

/// The user rows that remember the size a tall family gave.
const TALL_WIDTH_ROW: &str = "DiaCraftOrgTallWidth";
const TALL_HEIGHT_ROW: &str = "DiaCraftOrgTallHeight";

/// The user row that says the position had an outline of its own before the first family (a file read again holds one; a dropped position inherits its master's).
const OUTLINE_ROW: &str = "DiaCraftOrgHadOutline";

/// The start of the user rows that keep a cell a family wrote over.
const KEPT_PREFIX: &str = "DiaCraftOrgKept_";

/// The word for no family, and for a page whose positions wear different ones.
pub const DEFAULT: &str = "default";
pub const MIXED: &str = "mixed";

/// The most positions one change styles.
pub const MAX_STYLED: usize = 5_000;

/// The most characters and parts of a card's text that are measured: no card holds a longer text whole, and a position's name and title are a few parts. A master's text is shared by every
/// position, so a card reads no more of it than this.
const MAX_FITTED_CHARS: usize = 512;
const MAX_FITTED_PARTS: usize = 1_024;

/// The most characters one change lays out to fit words. The cards left when it is spent take the most size without being measured.
const MAX_MEASURED_CHARS: usize = 1_000_000;

/// The most rows of a `Character` or a `Paragraph` section whose colour or alignment is set.
const ROWS_MOST: usize = 256;

/// The cells a style writes on one shape of a position's tree, on average, its kept rows counted ((7)): a look's outlines' `NoShow`, `HideText` and
/// `ShdwPattern`; a frame's six pose cells and its outlines; a word's six pose and eleven text-block cells and its runs' colour, alignment and size; each cell held of the
/// shape's own kept once in a kept row, and the style's row. DiaCraft's own positions write about twenty for each shape (Belt's band, name and frame, about 45 a position).
pub const MAX_PART_CELLS: usize = 64;

/// The most cells of members one change writes on one position ((7)): [`MAX_PART_CELLS`] for each of the [`org_group::MAX_PART_SHAPES`] shapes its
/// tree is read to. A position past it (a member drawing thousands of outlines) is refused in words, before anything is written.
pub const MAX_POSITION_CELLS: usize = org_group::MAX_PART_SHAPES * MAX_PART_CELLS;

/// The most cells of members one change writes in all ((7)): [`MAX_PART_CELLS`] for each of the [`MAX_STYLED`] positions a change styles at the most, the
/// org chart's page holding no more (`MAX_PAGE_SHAPES`, 60,000 shapes at its top). A chart of positions each within its own budget passes it unless many of them
/// are near their [`MAX_POSITION_CELLS`]; past it the change is refused in words before anything is written.
pub const MAX_MEMBER_CELLS: usize = MAX_STYLED * MAX_PART_CELLS;

/// The most `Geometry` sections, and rows of them, a card's outline holds for a style to read it, its own, its master's and its style's counted: the guard
/// check reads them and hiding the master's outline walks them, once for each position. A card past either is refused in words, with nothing changed.
pub const MAX_OUTLINE_SECTIONS: usize = ROWS_MOST;
pub const MAX_OUTLINE_ROWS: usize = 4_096;

/// The longest name of a family read from a shape, in characters.
const MAX_STYLE_CHARS: usize = 64;

/// The cells directly under a position that a family writes.
const DIRECT: [&str; 34] = [
    "FillPattern",
    "FillForegnd",
    "FillForegndTrans",
    "FillBkgnd",
    "FillBkgndTrans",
    "FillGradientEnabled",
    "FillGradientDir",
    "FillGradientAngle",
    "RotateGradientWithShape",
    "LinePattern",
    "LineColor",
    "LineColorTrans",
    "LineWeight",
    "LineGradientEnabled",
    "Rounding",
    "ShdwPattern",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwBlur",
    "ShapeShdwScaleFactor",
    "VerticalAlign",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
];

/// The cells of a picture's box.
const PICTURE_CELLS: [&str; 4] = ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"];

/// The cells of a connector that a family writes.
const BUS_CELLS: [&str; 7] = ["LineColor", "LineColorTrans", "LineWeight", "LinePattern", "Rounding", "BeginArrow", "EndArrow"];

/// The weight of the bus: 1.5 units of the 1.8 by 0.8 inch Position card, in paper inches.
const BUS_WEIGHT: f64 = 1.5 * min_of(1.8 / NOMINAL.0, 0.8 / NOMINAL.1);

const fn min_of(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}

// ------------------------------------------------------------------------------------------------------------------ cells

fn constant(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A colour cell: the call and its value, as the formatting commands write a colour.
fn ink_cell(ink: Ink) -> Cell {
    let (r, g, b) = ink.rgb();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

/// A colour as a value alone, for a text run: an `.odg` saved into itself writes no formula of a run's cell.
fn ink_value(ink: Ink) -> Cell {
    let (r, g, b) = ink.rgb();
    Cell::constant(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}")))
}

/// What the lengths of a card are worked out against: its width and height in drawing units, its unit, its capsule's radius and the drawing units to a paper inch.
#[derive(Clone, Copy, Debug)]
struct Sizes {
    w: f64,
    h: f64,
    u: f64,
    r: f64,
    k: f64,
}

impl Sizes {
    fn of(family: &Family, w: f64, h: f64, k: f64) -> Sizes {
        let nominal = if family.tall { TALL } else { NOMINAL };
        Sizes { w, h, u: (w / nominal.0).min(h / nominal.1), r: w.min(h) * 0.5, k }
    }

    fn at(self, at: At) -> f64 {
        at.width * self.w + at.height * self.h + at.units * self.u + at.round * self.r
    }
}

/// A formula that adds `coefficient * reference` over `terms`, those whose coefficient is not 0; `None` when there are none.
fn sum(terms: &[(f64, &str)]) -> Option<String> {
    let mut formula = String::new();
    for (k, reference) in terms {
        let k_text = number_text(*k);
        if k_text == "0" {
            continue;
        }
        let (sign, size) = k_text.strip_prefix('-').map_or(("+", k_text.as_str()), |m| ("-", m));
        if !formula.is_empty() || sign == "-" {
            formula.push_str(sign);
        }
        formula.push_str(reference);
        if size != "1" {
            formula.push('*');
            formula.push_str(size);
        }
    }
    (!formula.is_empty()).then_some(formula)
}

/// The formula of a distance along a card.
fn formula_of(at: At) -> Option<String> {
    let user = |row: &str| format!("User.{row}");
    let (unit, round) = (user(UNIT_ROW), user(ROUND_ROW));
    sum(&[(at.width, "Width"), (at.height, "Height"), (at.units, &unit), (at.round, &round)])
}

/// A length cell: the formula of `at` and the value it gives for the card, in inches of the drawing.
fn length(at: At, sizes: Sizes) -> Cell {
    let value = Value::from_text(&number_text(sizes.at(at)));
    formula_of(at).map_or_else(|| Cell::constant(value.clone()), |f| Cell::with_formula(&f, Some(value.clone()))).with_unit("IN")
}

/// A length on paper of `units` units of the card: the page's scale divided out.
fn paper(units: f64, sizes: Sizes) -> Cell {
    if number_text(units) == "0" {
        return constant(0.0).with_unit("IN");
    }
    let factor = format!("User.{UNIT_ROW}*ThePage!PageScale/ThePage!DrawingScale");
    let value = units * sizes.u / sizes.k;
    sum(&[(units, &factor)]).map_or_else(|| constant(value), |f| Cell::with_formula(&f, Some(Value::from_text(&number_text(value))))).with_unit("PT")
}

/// A user cell of ours, `Value` holding a formula with the value it gives.
fn user_formula(row: &str, formula: &str, value: f64) -> (CellAddr, Cell) {
    (user_addr(row), Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN"))
}

fn user_addr(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

// ------------------------------------------------------------------------------------------------------------------ geometry

#[derive(Clone, Copy, Debug)]
enum Seg {
    Move(At, At),
    Line(At, At),
    /// A circular arc through `via` to `to`.
    Arc {
        to: (At, At),
        via: (At, At),
    },
    /// A whole circle: its middle and its radius.
    Circle {
        x: At,
        y: At,
        radius: At,
    },
}

/// One path of a card: a `Geometry` section.
struct Path {
    segments: Vec<Seg>,
    filled: bool,
    stroked: bool,
    /// Whether the picture of the position, when it is shown, stands in this path's place.
    gives_way: bool,
}

const ZERO: At = At::units(0.0);
const WIDE: At = At::new(1.0, 0.0, 0.0);
const HIGH: At = At::new(0.0, 1.0, 0.0);
const MIDDLE: At = At::new(0.0, 0.5, 0.0);

/// The corners of a polygon, closed.
fn polygon(points: &[(At, At)]) -> Vec<Seg> {
    let mut out: Vec<Seg> = points.iter().enumerate().map(|(n, (x, y))| if n == 0 { Seg::Move(*x, *y) } else { Seg::Line(*x, *y) }).collect();
    if let Some((x, y)) = points.first() {
        out.push(Seg::Line(*x, *y));
    }
    out
}

/// The outline of a card.
fn outline(silhouette: Silhouette) -> Vec<Seg> {
    // The middle of a quarter circle of radius `r` stands this far in from the two sides of its corner.
    let inset = |r: f64| At::units(r * (1.0 - FRAC_1_SQRT_2));
    let units = At::units;
    match silhouette {
        Silhouette::Square => polygon(&[(ZERO, ZERO), (WIDE, ZERO), (WIDE, HIGH), (ZERO, HIGH)]),
        Silhouette::Rounded(r) => {
            let k = inset(r);
            vec![
                Seg::Move(units(r), ZERO),
                Seg::Line(WIDE.minus(units(r)), ZERO),
                Seg::Arc { to: (WIDE, units(r)), via: (WIDE.minus(k), k) },
                Seg::Line(WIDE, HIGH.minus(units(r))),
                Seg::Arc { to: (WIDE.minus(units(r)), HIGH), via: (WIDE.minus(k), HIGH.minus(k)) },
                Seg::Line(units(r), HIGH),
                Seg::Arc { to: (ZERO, HIGH.minus(units(r))), via: (k, HIGH.minus(k)) },
                Seg::Line(ZERO, units(r)),
                Seg::Arc { to: (units(r), ZERO), via: (k, k) },
            ]
        }
        Silhouette::RoundedTop(r) => {
            let k = inset(r);
            vec![
                Seg::Move(ZERO, ZERO),
                Seg::Line(WIDE, ZERO),
                Seg::Line(WIDE, HIGH.minus(units(r))),
                Seg::Arc { to: (WIDE.minus(units(r)), HIGH), via: (WIDE.minus(k), HIGH.minus(k)) },
                Seg::Line(units(r), HIGH),
                Seg::Arc { to: (ZERO, HIGH.minus(units(r))), via: (k, HIGH.minus(k)) },
                Seg::Line(ZERO, ZERO),
            ]
        }
        Silhouette::Capsule => {
            let r = At::round(1.0);
            vec![
                Seg::Move(r, HIGH),
                Seg::Line(WIDE.minus(r), HIGH),
                Seg::Arc { to: (WIDE.minus(r), ZERO), via: (WIDE, MIDDLE) },
                Seg::Line(r, ZERO),
                Seg::Arc { to: (r, HIGH), via: (ZERO, MIDDLE) },
            ]
        }
        Silhouette::Chamfer(c) => polygon(&[(ZERO, ZERO), (WIDE, ZERO), (WIDE, HIGH.minus(units(c))), (WIDE.minus(units(c)), HIGH), (ZERO, HIGH)]),
        Silhouette::Trapezoid(i) => polygon(&[(ZERO, ZERO), (WIDE, ZERO), (WIDE.minus(units(i)), HIGH), (units(i), HIGH)]),
    }
}

fn slot_path(slot: Slot) -> Path {
    let (x, y, h) = (slot.x, slot.y, At::units(slot.half));
    let segments = match slot.kind {
        // A filled disk is a ring of the shape's line as wide as its radius, so that it needs no second colour of fill.
        SlotKind::Disk => vec![Seg::Circle { x, y, radius: At::units(if slot.filled { slot.half * 0.5 } else { slot.half }) }],
        SlotKind::Square => polygon(&[(x.minus(h), y.minus(h)), (x.plus(h), y.minus(h)), (x.plus(h), y.plus(h)), (x.minus(h), y.plus(h))]),
        SlotKind::Diamond => polygon(&[(x, y.plus(h)), (x.plus(h), y), (x, y.minus(h)), (x.minus(h), y)]),
    };
    Path { segments, filled: false, stroked: true, gives_way: slot.filled }
}

fn tick_path(tick: Tick) -> Path {
    Path { segments: vec![Seg::Move(tick.x, tick.from), Seg::Line(tick.x, tick.to)], filled: false, stroked: true, gives_way: false }
}

/// The paths of a family: the card, then the slot or the tick.
fn paths(family: &Family) -> Vec<Path> {
    let mut out = vec![Path { segments: outline(family.silhouette), filled: true, stroked: family.outlined, gives_way: false }];
    out.extend(family.slot.map(slot_path));
    out.extend(family.tick.map(tick_path));
    out
}

fn row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Result<Arc<Row>, Problem> {
    let mut made = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        made.put_cell(&CellName::new(name), cell)?;
    }
    Ok(Arc::new(made))
}

/// The `Geometry` section of one path. `picture` is `None` for a position with no picture and else whether it is hidden.
fn geometry_section(ix: u32, path: &Path, sizes: Sizes, picture: Option<bool>) -> Result<Section, Problem> {
    let mut section = Section::new("Geometry", Some(ix));
    let no_show = match picture {
        Some(hidden) if path.gives_way => {
            let value = Value::from_text(if hidden { "0" } else { "1" });
            Cell::with_formula(&format!("IF(User.{}=1,0,1)", org_picture::HIDDEN_ROW), Some(value))
        }
        _ => constant(0.0),
    };
    for (name, cell) in [
        ("NoFill", constant(f64::from(u8::from(!path.filled)))),
        ("NoLine", constant(f64::from(u8::from(!path.stroked)))),
        ("NoShow", no_show),
        ("NoSnap", constant(0.0)),
        ("NoQuickDrag", constant(0.0)),
    ] {
        section.put_cell(&CellName::new(name), cell)?;
    }
    for (n, seg) in path.segments.iter().enumerate() {
        let n = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let made = match *seg {
            Seg::Move(x, y) => row(n, Some("MoveTo"), vec![("X", length(x, sizes)), ("Y", length(y, sizes))])?,
            Seg::Line(x, y) => row(n, Some("LineTo"), vec![("X", length(x, sizes)), ("Y", length(y, sizes))])?,
            Seg::Arc { to, via } => row(
                n,
                Some("EllipticalArcTo"),
                vec![
                    ("X", length(to.0, sizes)),
                    ("Y", length(to.1, sizes)),
                    ("A", length(via.0, sizes)),
                    ("B", length(via.1, sizes)),
                    ("C", constant(0.0)),
                    ("D", constant(1.0)),
                ],
            )?,
            Seg::Circle { x, y, radius } => row(
                n,
                Some("Ellipse"),
                vec![
                    ("X", length(x, sizes)),
                    ("Y", length(y, sizes)),
                    ("A", length(x.plus(radius), sizes)),
                    ("B", length(y, sizes)),
                    ("C", length(x, sizes)),
                    ("D", length(y.plus(radius), sizes)),
                ],
            )?,
        };
        section.append_row(made);
    }
    Ok(section)
}

/// The section of a master-based shape that makes a row or a section the family does not draw hidden, so that the master's rows beyond the family's own do not show.
fn hide_inherited(sections: &mut Vec<Section>, master: &Shape) {
    for inherited in master.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        match sections.iter_mut().find(|s| s.ix == inherited.ix) {
            Some(own) => {
                let held: HashSet<u32> = own.rows.iter().filter_map(|r| r.ix).collect();
                for ix in inherited.rows.iter().filter_map(|r| r.ix).filter(|ix| !held.contains(ix)) {
                    own.append_row(Arc::new(Row { ix: Some(ix), del: true, ..Row::default() }));
                }
            }
            None => {
                let mut gone = Section::new("Geometry", inherited.ix);
                gone.del = true;
                sections.push(gone);
            }
        }
    }
}

/// The `FillGradient` section of a banded fill: the stops, each at a share of the card's extent plus a number of units.
fn gradient_section(bands: Bands, stops: &[Stop], sizes: Sizes) -> Result<Section, Problem> {
    let (extent_name, extent) = match bands {
        Bands::Across => ("Width", sizes.w),
        Bands::Down => ("Height", sizes.h),
    };
    let mut section = Section::new("FillGradient", None);
    for (n, stop) in stops.iter().enumerate() {
        let value = Value::from_text(&number_text(stop.share + stop.units * sizes.u / extent));
        let units = number_text(stop.units.abs());
        let position = if number_text(stop.units) == "0" {
            Cell::constant(value)
        } else {
            let sign = if stop.units < 0.0 { "-" } else { "+" };
            let share = if number_text(stop.share) == "0" { String::new() } else { number_text(stop.share) };
            let sign = if share.is_empty() && sign == "+" { "" } else { sign };
            Cell::with_formula(&format!("{share}{sign}User.{UNIT_ROW}*{units}/{extent_name}"), Some(value))
        };
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        section.append_row(row(
            n,
            None,
            vec![("GradientStopColor", ink_cell(stop.ink)), ("GradientStopColorTrans", constant(0.0)), ("GradientStopPosition", position)],
        )?);
    }
    Ok(section)
}

// ------------------------------------------------------------------------------------------------------------------ what a family writes

/// Which part of the family's words block a position's own text takes ((4)): the whole block when it holds both words or none, the lower half when it holds the
/// title and the name is a member's (Belt's), the upper half when it holds the name and the title is a member's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Half {
    Whole,
    Upper,
    Lower,
}

impl Half {
    /// The bottom and the top of the part, in the block from `bottom` to `top`.
    fn of(self, bottom: At, top: At) -> (At, At) {
        match self {
            Half::Whole => (bottom, top),
            Half::Upper => (mix(bottom, top, 0.5), top),
            Half::Lower => (bottom, mix(bottom, top, 0.5)),
        }
    }

    /// The part the position `at`'s own text takes, by its homes.
    fn of_homes(homes: &TextHomes, at: &ShapeRef) -> Half {
        match (homes.name.at == *at, homes.title.at == *at) {
            (true, false) => Half::Upper,
            (false, true) => Half::Lower,
            _ => Half::Whole,
        }
    }
}

/// The cells directly under a position that `family` writes, in [`DIRECT`]'s order.
fn direct_cells(family: &Family, sizes: Sizes, half: Half) -> Vec<(&'static str, Cell)> {
    let banded = matches!(family.fill, CardFill::Banded(..));
    let (first, last) = match family.fill {
        CardFill::Solid(ink) => (ink, Ink::Paper),
        CardFill::Banded(_, stops) => (stops.first().map_or(Ink::Paper, |s| s.ink), stops.last().map_or(Ink::Paper, |s| s.ink)),
    };
    let angle = match family.fill {
        CardFill::Banded(Bands::Across, _) => 0.0,
        _ => FRAC_PI_2,
    };
    let line = family.line.unwrap_or(Line { ink: Ink::Black, units: 0.0 });
    let backing = family.backing.unwrap_or(Backing { ink: Ink::Black, x: 0.0, y: 0.0 });
    let flag = |on: bool| constant(f64::from(u8::from(on)));
    let Words { left, right, bottom, top_inset, .. } = family.words;
    let top = At::units(top_inset);
    let middle = |a: At, b: At| At {
        width: (a.width + b.width) * 0.5,
        height: (a.height + b.height) * 0.5,
        units: (a.units + b.units) * 0.5,
        round: (a.round + b.round) * 0.5,
    };
    // The words block, or the half of it the group's own word takes when the other word is a member's ((4)).
    let (lo, hi) = half.of(bottom, HIGH.minus(top));
    let (wide, high) = (right.minus(left), hi.minus(lo));
    let half =
        |name: &str, extent: f64| Cell::with_formula(&format!("{name}*0.5"), Some(Value::from_text(&number_text(extent * 0.5)))).with_unit("IN");
    vec![
        ("FillPattern", constant(1.0)),
        ("FillForegnd", ink_cell(first)),
        ("FillForegndTrans", constant(0.0)),
        ("FillBkgnd", ink_cell(last)),
        ("FillBkgndTrans", constant(0.0)),
        ("FillGradientEnabled", flag(banded)),
        ("FillGradientDir", constant(0.0)),
        ("FillGradientAngle", constant(angle)),
        ("RotateGradientWithShape", constant(1.0)),
        ("LinePattern", flag(family.line.is_some())),
        ("LineColor", ink_cell(line.ink)),
        ("LineColorTrans", constant(0.0)),
        ("LineWeight", paper(line.units, sizes)),
        ("LineGradientEnabled", constant(0.0)),
        ("Rounding", constant(0.0)),
        ("ShdwPattern", flag(family.backing.is_some())),
        ("ShdwForegnd", ink_cell(backing.ink)),
        ("ShdwForegndTrans", constant(0.0)),
        ("ShapeShdwType", flag(family.backing.is_some())),
        ("ShapeShdwOffsetX", paper(backing.x, sizes)),
        ("ShapeShdwOffsetY", paper(backing.y, sizes)),
        ("ShapeShdwBlur", constant(0.0)),
        ("ShapeShdwScaleFactor", constant(1.0)),
        ("VerticalAlign", constant(1.0)),
        ("LeftMargin", constant(0.0)),
        ("RightMargin", constant(0.0)),
        ("TopMargin", constant(0.0)),
        ("BottomMargin", constant(0.0)),
        ("TxtPinX", length(middle(left, right), sizes)),
        ("TxtPinY", length(middle(lo, hi), sizes)),
        ("TxtWidth", length(wide, sizes)),
        ("TxtHeight", length(high, sizes)),
        ("TxtLocPinX", half("TxtWidth", sizes.at(wide))),
        ("TxtLocPinY", half("TxtHeight", sizes.at(high))),
    ]
}

/// The box of the picture of a position in `family`'s slot, its proportions (`aspect`, width over height) kept: nothing of it shows for a family with no slot.
fn picture_cells(family: &Family, sizes: Sizes, aspect: f64) -> Vec<(&'static str, Cell)> {
    let Some(slot) = family.slot else {
        return PICTURE_CELLS.iter().map(|name| (*name, constant(0.0).with_unit("IN"))).collect();
    };
    let aspect = if aspect.is_finite() { aspect.clamp(1.0e-3, 1.0e3) } else { 1.0 };
    let (fw, fh) = if aspect >= 1.0 { (slot.picture, slot.picture / aspect) } else { (slot.picture * aspect, slot.picture) };
    let hidden = |units: f64| {
        let formula = format!("IF(User.{}=1,0,User.{UNIT_ROW}*{})", org_picture::HIDDEN_ROW, number_text(units));
        Cell::with_formula(&formula, Some(Value::from_text(&number_text(units * sizes.u)))).with_unit("IN")
    };
    vec![
        ("ImgOffsetX", length(slot.x.minus(At::units(fw * 0.5)), sizes)),
        ("ImgOffsetY", length(slot.y.minus(At::units(fh * 0.5)), sizes)),
        ("ImgWidth", hidden(fw)),
        ("ImgHeight", hidden(fh)),
    ]
}

/// The `X` of the left and the right connection points of a card, where the family moves them in from the sides: the middle of a slanted side.
fn side_points(family: &Family) -> Option<(At, At)> {
    match family.silhouette {
        Silhouette::Trapezoid(i) => Some((At::units(i * 0.5), WIDE.minus(At::units(i * 0.5)))),
        _ => None,
    }
}

// ------------------------------------------------------------------------------------------------------------------ reading a shape

/// The text of a user cell of a shape's own.
fn user_text(shape: &Shape, row: &str) -> Option<String> {
    match shape.sheet.lookup(&user_addr(row)) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().chars().take(MAX_STYLE_CHARS).collect()),
        _ => None,
    }
}

/// The family a shape holds, by its id: `None` for a shape with none.
pub fn style_of(doc: &Document, at: &ShapeRef) -> Option<String> {
    doc.shape(at).and_then(|shape| user_text(shape, STYLE_ROW)).filter(|id| !id.is_empty())
}

/// The family the positions of a page wear: [`DEFAULT`] when none holds one, the id when all hold the same, else [`MIXED`].
pub fn page_style(doc: &Document, positions: &[Position]) -> String {
    let mut seen: Option<String> = None;
    for position in positions {
        let id = style_of(doc, &position.at).unwrap_or_else(|| DEFAULT.to_owned());
        match &seen {
            None => seen = Some(id),
            Some(first) if *first == id => {}
            Some(_) => return MIXED.to_owned(),
        }
    }
    seen.unwrap_or_else(|| DEFAULT.to_owned())
}

/// The `Geometry` sections `family` draws for a card, those of the master that it does not draw hidden.
fn family_geometry(family: &Family, master: Option<&Shape>, hidden: Option<bool>, sizes: Sizes) -> Result<Vec<Section>, Problem> {
    let mut geometry = Vec::new();
    for (n, path) in paths(family).iter().enumerate() {
        geometry.push(geometry_section(u32::try_from(n).unwrap_or(u32::MAX), path, sizes, hidden)?);
    }
    if let Some(master) = master {
        hide_inherited(&mut geometry, master);
    }
    Ok(geometry)
}

/// Whether the shape holds a `Geometry` row of its own (and not only cached results of its master's).
fn has_own_outline(shape: &Shape) -> bool {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .any(|s| s.rows.iter().any(|r| r.cells.values().any(|c| !matches!(c.formula, FormulaSlot::Inherit))))
}

/// The name of the user row that keeps the cell at `addr`.
fn kept_name(addr: &CellAddr) -> String {
    let mut name = KEPT_PREFIX.to_owned();
    if let Some(section) = &addr.section {
        name.push_str(section.name.as_str());
        // A `Geometry` section's cell (a member's `NoShow`) is named with the section's `IX`; the rows of the other sections have none.
        if let Some(ix) = section.ix {
            name.push_str(&ix.to_string());
        }
        name.push('_');
    }
    if let Some(RowKey::Ix(ix)) = &addr.row {
        name.push_str(&ix.to_string());
        name.push('_');
    }
    name.push_str(addr.cell.as_str());
    name
}

/// The mark that says a kept gradient row, or the whole section, was deleted: a stop, or a master's gradient, that the shape's own section hid.
const KEPT_DELETED: &str = "Del";

/// The start of the names of the rows that keep the shape's own `FillGradient` section.
fn kept_gradient_prefix() -> String {
    format!("{KEPT_PREFIX}FillGradient_")
}

/// What is read of a shape before it is written: its cells of its own, the cells it keeps from before a family, and whether it wears one.
struct Reading<'a> {
    id: u32,
    /// What a refusal calls the shape: `shape 7`, or `shape 9 (a member of position 7)`.
    name: String,
    shape: &'a Shape,
    sheet: SheetRef,
    styled: bool,
    kept: HashMap<String, Cell>,
}

impl<'a> Reading<'a> {
    fn of(shape: &'a Shape, at: &ShapeRef) -> Reading<'a> {
        let styled = user_text(shape, STYLE_ROW).is_some_and(|id| !id.is_empty());
        let mut kept = HashMap::new();
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
            for row in section.rows.iter().filter(|r| !r.del) {
                let Some(name) = row.name.as_deref().filter(|n| n.starts_with(KEPT_PREFIX)) else { continue };
                if let Some(cell) = row.cells.get("Value") {
                    kept.entry(name.to_owned()).or_insert_with(|| cell.clone());
                }
            }
        }
        Reading { id: shape.id, name: format!("shape {}", shape.id), shape, sheet: SheetRef::Shape(at.clone()), styled, kept }
    }

    /// A member of the position `position`: its refusals name the position ((5)).
    fn of_member(shape: &'a Shape, at: &ShapeRef, position: u32) -> Reading<'a> {
        Reading { name: format!("shape {} (a member of position {position})", shape.id), ..Reading::of(shape, at) }
    }

    /// The number of a user cell of the shape's own.
    fn number(&self, row: &str) -> Option<f64> {
        match self.shape.sheet.lookup(&user_addr(row)) {
            Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
            _ => None,
        }
    }

    /// The width or height a card had before a family gave it another: the kept cell's number, else the master's.
    fn size_before(&self, addr: &CellAddr, master: Option<&Shape>) -> Option<f64> {
        let kept = self.kept.get(&kept_name(addr)).and_then(|c| c.value.as_ref().and_then(Value::number));
        kept.or_else(|| master.and_then(|m| m.sheet.cell(addr.cell.as_str())).and_then(|c| c.value.as_ref().and_then(Value::number)))
    }

    /// The cell of the shape's own at `addr` (not one it inherits).
    fn own(&self, addr: &CellAddr) -> Option<&'a Cell> {
        match self.shape.sheet.lookup(addr) {
            Lookup::Found(cell) if !matches!(cell.formula, FormulaSlot::Inherit) => Some(cell),
            _ => None,
        }
    }
}

fn number(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    res.resolve(sheet, &CellAddr::direct(name)).and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number))
}

fn flag(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    number(res, sheet, name).is_some_and(|v| v != 0.0)
}

fn locked(res: &Resolver<'_>, card: &Reading<'_>, name: &str) -> Result<(), Problem> {
    if flag(res, &card.sheet, name) {
        return Err(Problem::bad(format!("{} has {name} set, so a style cannot change it: nothing was changed", card.name)));
    }
    Ok(())
}

fn guarded(res: &Resolver<'_>, card: &Reading<'_>, addr: &CellAddr) -> Result<(), Problem> {
    if res.resolve(&card.sheet, addr).is_some_and(|r| r.formula.cell.is_some_and(Cell::is_guarded)) {
        let section = addr
            .section
            .as_ref()
            .map_or_else(String::new, |s| format!("{}{}.", s.name.as_str(), s.ix.map_or_else(String::new, |i| (i + 1).to_string())));
        return Err(Problem::bad(format!(
            "{}: `{section}{}` is protected by GUARD, so a style cannot change it: nothing was changed",
            card.name,
            addr.cell.as_str()
        )));
    }
    Ok(())
}

/// The keys of the rows of a section of a shape, its own and inherited, at most [`ROWS_MOST`]; `otherwise` when it has none.
fn rows_of(res: &Resolver<'_>, sheet: &SheetRef, name: &str, otherwise: &[u32]) -> Vec<u32> {
    let key = SectionKey::new(name, None);
    let found: Vec<u32> = res
        .effective_rows(sheet, &key)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| match row.key {
            RowKey::Ix(ix) => Some(ix),
            RowKey::Name(_) => None,
        })
        .take(ROWS_MOST)
        .collect();
    if found.is_empty() { otherwise.to_vec() } else { found }
}

fn in_row(section: &str, ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(ix), cell)
}

/// The cells of rows a family writes on a position: the colour of each `Character` row, the alignment of each `Paragraph` row and the `X` of the left and right connection points.
struct Rows {
    /// The `IX` of each `Character` row.
    runs: Vec<u32>,
    colours: Vec<CellAddr>,
    aligns: Vec<CellAddr>,
    sides: [Option<CellAddr>; 2],
}

/// The rows a family writes on a card `size` big (drawing units). `runs` are the `Character` rows taken when the sheet holds none.
fn row_addresses(res: &Resolver<'_>, sheet: &SheetRef, size: Size, runs: &[u32]) -> Rows {
    let runs = rows_of(res, sheet, "Character", runs);
    let colours = runs.iter().map(|ix| in_row("Character", *ix, "Color")).collect();
    let aligns = rows_of(res, sheet, "Paragraph", &[0]).into_iter().map(|ix| in_row("Paragraph", ix, "HorzAlign")).collect();
    // The left and the right point are found by their place on the box, never by their row's number (the 0.2.5 positions' points are top, left, bottom and right, an org
    // chart family's top, left, right, bottom and float): of the points at half the height, the one furthest left of the middle and the one furthest right of it (where
    // a family moved them in from the sides, as a slanted card does, they are still those). The first point at each place is taken.
    let mut found: [Option<(f64, CellAddr)>; 2] = [None, None];
    let near = |a: f64, b: f64| (a - b).abs() <= size.0.max(size.1) * 1.0e-6;
    for ix in rows_of(res, sheet, "Connection", &[]) {
        let at = |cell: &str| number_at(res, sheet, &in_row("Connection", ix, cell));
        let (Some(x), Some(y)) = (at("X"), at("Y")) else { continue };
        if !near(y, size.1 * 0.5) || near(x, size.0 * 0.5) {
            continue;
        }
        let (slot, further) = if x < size.0 * 0.5 { (0, -x) } else { (1, x) };
        if let Some(side) = found.get_mut(slot)
            && side.as_ref().is_none_or(|(held, _)| further > *held && !near(further, *held))
        {
            *side = Some((further, in_row("Connection", ix, "X")));
        }
    }
    Rows { runs, colours, aligns, sides: found.map(|side| side.map(|(_, addr)| addr)) }
}

/// The number a cell of a sheet holds, its own or inherited.
fn number_at(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    res.resolve(sheet, addr).and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)).filter(|n| n.is_finite())
}

// ------------------------------------------------------------------------------------------------------------------ the size of the words

/// The role of field `ix` of the shape `sheet`: its `Field` row's `Value` formula, its own or inherited.
fn field_role(res: &Resolver<'_>, sheet: &SheetRef, ix: u32) -> Option<Role> {
    org_group::field_role_at(res, sheet, ix)
}

/// The line each `Character` row used by a position's text holds: the name's for the run of the field whose formula is the name's, the title's for the
/// title's (`role` says which a field `IX` is); a run that is no such field by its line, the name's on the text's first line, else the title's. The text is read no further
/// than the characters that are measured.
fn dropped_lines(text: Option<&Text>, role: impl Fn(u32) -> Option<Role>) -> HashMap<u32, Role> {
    let mut out = HashMap::new();
    let mut by_field: HashMap<u32, Role> = HashMap::new();
    let (mut row, mut below, mut read) = (0, false, 0);
    for part in text.into_iter().flat_map(|t| &t.parts).take(MAX_FITTED_PARTS) {
        let words: &str = match part {
            TextPart::Cp(next) => {
                row = *next;
                continue;
            }
            TextPart::Fld { ix, text: words } => {
                if let Some(line) = role(*ix) {
                    by_field.entry(row).or_insert(line);
                }
                words
            }
            TextPart::Chars(words) => words,
            _ => continue,
        };
        if !words.is_empty() {
            out.entry(row).or_insert(if below { Role::Title } else { Role::Name });
            below = below || words.chars().take(MAX_FITTED_CHARS).any(|c| c == '\n');
            read += words.chars().take(MAX_FITTED_CHARS + 1).count();
            if read > MAX_FITTED_CHARS {
                break;
            }
        }
    }
    out.extend(by_field);
    out
}

/// **The sizes a position's runs drop with**: its master's own. A row the master holds drops with that row's `Size`; a row it does not (a run
/// split off after a family) with the size of the master's row for the same line, the name's or the title's (the master's text read as a position's is), else the master's
/// row 0. **A shape with no master `Character` size at all** (a position read from a file that keeps no masters, such as an `.odg`) takes [`DROPPED_SIZE`] for both lines, the
/// size the masters drop them at.
#[derive(Clone, Debug, Default)]
struct Drops {
    rows: HashMap<u32, f64>,
    name: Option<f64>,
    title: Option<f64>,
}

impl Drops {
    /// The sizes the shape at `at` drops with: its master's `Character` rows and lines.
    fn of(res: &Resolver<'_>, doc: &Document, at: &ShapeRef) -> Drops {
        let Some(step) = res.master_step(at).ok().flatten() else { return Drops::default() };
        let Some(master) = doc.shape(&step.shape) else { return Drops::default() };
        let rows: HashMap<u32, f64> = master
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "Character" && !s.del)
            .flat_map(|s| s.rows.iter())
            .take(ROWS_MOST)
            .filter_map(|row| Some((row.ix?, row.cells.get("Size")?.value.as_ref()?.number().filter(|n| n.is_finite() && *n > 0.0)?)))
            .collect();
        let sheet = SheetRef::Shape(step.shape.clone());
        let lines = dropped_lines(master.text.as_deref(), |ix| field_role(res, &sheet, ix));
        let line = |want: Role| lines.iter().filter(|(_, l)| **l == want).map(|(row, _)| *row).min().and_then(|row| rows.get(&row).copied());
        Drops { name: line(Role::Name), title: line(Role::Title), rows }
    }

    /// The size the row `row`, which holds the line `line`, drops with.
    fn size(&self, row: u32, line: Role) -> f64 {
        let of_line = match line {
            Role::Name => self.name,
            Role::Title => self.title,
        };
        self.rows.get(&row).copied().or(of_line).or_else(|| self.rows.get(&0).copied()).unwrap_or(DROPPED_SIZE)
    }
}

/// The size each `Character` row used by a position's text drops with: its line's ([`dropped_lines`]), by the master's sizes ([`Drops`]).
fn dropped_sizes(text: Option<&Text>, role: impl Fn(u32) -> Option<Role>, drops: &Drops) -> HashMap<u32, f64> {
    dropped_lines(text, role).into_iter().map(|(row, line)| (row, drops.size(row, line))).collect()
}

/// The `Character` rows the name's and the title's fields use (by the formulas of their `Field` rows): the rows a position had before any family.
fn field_rows(text: Option<&Text>, role: impl Fn(u32) -> Option<Role>) -> HashSet<u32> {
    let mut out = HashSet::new();
    let mut row = 0;
    for part in text.into_iter().flat_map(|t| &t.parts).take(MAX_FITTED_PARTS) {
        match part {
            TextPart::Cp(next) => row = *next,
            TextPart::Fld { ix, .. } if role(*ix).is_some() => {
                out.insert(row);
            }
            _ => {}
        }
    }
    out
}

/// The characters a text shows, counted to one past the most that are measured, which is also the answer for a text of too many parts.
fn characters(text: &Text) -> usize {
    if text.parts.len() > MAX_FITTED_PARTS {
        return MAX_FITTED_CHARS + 1;
    }
    let shown = text.parts.iter().filter_map(|part| match part {
        TextPart::Chars(words) | TextPart::Fld { text: words, .. } => Some(&**words),
        _ => None,
    });
    shown.fold(0, |n, words| if n > MAX_FITTED_CHARS { n } else { n + words.chars().take(MAX_FITTED_CHARS + 1).count() })
}

/// Whether two sizes of text are the same to what a file keeps of one.
fn same_size(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-4
}

/// A `Character` row whose size a family sets: the cell and the size the row drops with.
type SizedRow = (CellAddr, f64);

/// The rows among `rows` whose size is a family's to set.
fn sized_rows(card: &Reading<'_>, dropped: &HashMap<u32, f64>, drops: &Drops, runs: &[u32]) -> Vec<SizedRow> {
    let written = card.number(TEXT_ROW);
    runs.iter()
        .filter_map(|&ix| {
            let addr = in_row("Character", ix, "Size");
            // A row the text does not use drops with the master's row, or by its place: row 1 is the title's.
            let dropped = dropped.get(&ix).copied().unwrap_or_else(|| drops.size(ix, if ix == 1 { Role::Title } else { Role::Name }));
            let Some(cell) = card.own(&addr) else { return Some((addr, dropped)) };
            let held = cell.value.as_ref().and_then(Value::number);
            held.is_some_and(|v| same_size(v, written.unwrap_or(dropped))).then_some((addr, dropped))
        })
        .collect()
}

/// A card whose words a family fits: the position, the shapes that hold its words and the rows each sets (the position's own text, or Compact's name and title members,
/// measured as one card: (4)), and whether a line of the card keeps a size of a person's own.
struct Fitted {
    id: u32,
    parts: Vec<(ShapeRef, Vec<CellAddr>)>,
    own_sizes: bool,
    chars: usize,
}

/// The faces words are fitted in: those the commits measure text in (the window's, shared with its renderer), else the bundled ones.
fn faces() -> Arc<FontDb> {
    static BUNDLED: OnceLock<Arc<FontDb>> = OnceLock::new();
    crate::measure::measure_fonts().unwrap_or_else(|| Arc::clone(BUNDLED.get_or_init(|| Arc::new(FontDb::bundled()))))
}

/// The size `step` steps below the most.
fn size_at(step: u32) -> f64 {
    TEXT_MOST - (TEXT_MOST - TEXT_LEAST) * f64::from(step.min(TEXT_STEPS)) / f64::from(TEXT_STEPS)
}

/// The largest size at which `fits` answers yes; where none does, the least, or the most for a card with a size of a person's own, whose other words are not made small
/// for it. A smaller size is taken to fit wherever a larger one does, so the answer is found in five layouts at the most.
fn fitting_size(fits: impl Fn(f64) -> bool, own_sizes: bool) -> f64 {
    if fits(TEXT_MOST) {
        return TEXT_MOST;
    }
    if !fits(TEXT_LEAST) {
        return if own_sizes { TEXT_MOST } else { TEXT_LEAST };
    }
    let (mut over, mut within) = (0, TEXT_STEPS);
    while within - over > 1 {
        let middle = u32::midpoint(over, within);
        if fits(size_at(middle)) {
            within = middle;
        } else {
            over = middle;
        }
    }
    size_at(within)
}

/// The size of one card's words, measured with the card's rows at each size tried; `budget` is the characters the change may still lay out.
fn card_size(measurer: &TextMeasurer<'_, '_, '_>, card: &Fitted, scale: f64, budget: &mut usize) -> f64 {
    let measured = card.chars <= MAX_FITTED_CHARS;
    if measured && *budget < card.chars {
        return TEXT_MOST;
    }
    let spent = std::cell::Cell::new(0_usize);
    let fits = |size: f64| {
        if !measured {
            return false;
        }
        spent.set(spent.get().saturating_add(card.chars.max(1)));
        card.parts.iter().all(|(at, rows)| {
            let sizes: Vec<(u32, f64)> = rows.iter().filter_map(|a| if let Some(RowKey::Ix(ix)) = a.row { Some((ix, size)) } else { None }).collect();
            measurer.fit(at, &sizes, scale).is_none_or(|fit| fit.fits())
        })
    };
    let size = fitting_size(fits, card.own_sizes);
    *budget = budget.saturating_sub(spent.get());
    size
}

/// Writes the size of the words of each card, on every row a family sets and in the row that remembers it, as a number: an `.odg` save writes no change of a run's cell that holds a
/// formula. The cards are as the family has left them, which `doc` holds. → the shapes whose cells changed.
fn fit_words(doc: &mut Document, cards: &[Fitted], units_per_paper_inch: f64) -> Result<Vec<u32>, Problem> {
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    let fonts = faces();
    let mut writes = Vec::new();
    let mut changed = Vec::new();
    with_text_measurer(doc, &fonts, |measurer| {
        let mut budget = MAX_MEASURED_CHARS;
        for card in cards {
            let cell = constant(card_size(measurer, card, 1.0 / units_per_paper_inch, &mut budget)).with_unit("PT");
            let before = writes.len();
            for (at, rows) in card.parts.iter().filter(|(_, rows)| !rows.is_empty()) {
                let Some(shape) = doc.shape(at) else { continue };
                for addr in rows.iter().cloned().chain([user_addr(TEXT_ROW)]) {
                    if !matches!(shape.sheet.lookup(&addr), Lookup::Found(held) if same_cell(held, &cell)) {
                        writes.push((SheetRef::Shape(at.clone()), addr, CellEdit::Cell(cell.clone())));
                    }
                }
            }
            if writes.len() > before {
                changed.push(card.id);
            }
        }
    });
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    Ok(changed)
}

/// The sizes given back by the default: what the shape held, else what it inherits, else (a run split off after a family, or a row its master has none of) the master's size
/// for its line. `first` are the rows the name's and the title's fields use, which a position had before any family: on a shape with no master they are given back as they were.
fn restore_words(card: &Reading<'_>, master: Option<&Shape>, sized: &[SizedRow], first: &HashSet<u32>, plan: &mut Plan) {
    for (addr, dropped) in sized {
        let first = matches!(addr.row, Some(RowKey::Ix(ix)) if first.contains(&ix));
        let inherited = master.is_some_and(|m| matches!(m.sheet.lookup(addr), Lookup::Found(_)));
        if (first && master.is_none()) || inherited || card.kept.contains_key(&kept_name(addr)) {
            plan.restore(card, addr.clone());
        } else {
            plan.put(card, addr.clone(), constant(*dropped).with_unit("PT"));
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ planning

/// What one shape's change writes.
#[derive(Default)]
struct Plan {
    puts: Vec<(CellAddr, Cell)>,
    removes: Vec<CellAddr>,
    geometry: Option<Vec<Section>>,
    gradient: Option<Option<Section>>,
    user_removes: HashSet<String>,
    tall: bool,
    picture_not_shown: bool,
    /// The rows whose size is fitted once the card's cells are written; whether a line keeps a person's size; and the characters of the card's text.
    words: Vec<CellAddr>,
    own_sizes: bool,
    chars: usize,
}

impl Plan {
    fn is_empty(&self) -> bool {
        self.puts.is_empty() && self.removes.is_empty() && self.geometry.is_none() && self.gradient.is_none() && self.user_removes.is_empty()
    }

    /// Writes `cell` at `addr` unless the shape holds the very same cell: a change that writes nothing new is no change.
    fn put(&mut self, card: &Reading<'_>, addr: CellAddr, cell: Cell) {
        let same = matches!(card.shape.sheet.lookup(&addr), Lookup::Found(held) if same_cell(held, &cell));
        if !same {
            self.puts.push((addr, cell));
        }
    }

    /// Gives the cell at `addr` back to what it was before the first family: the kept cell, else no cell of the shape's own. Nothing to do for a shape that has just been read as having none.
    fn restore(&mut self, card: &Reading<'_>, addr: CellAddr) {
        if !card.styled {
            return;
        }
        match card.kept.get(&kept_name(&addr)) {
            Some(cell) => self.put(card, addr, cell.clone()),
            None => {
                if card.own(&addr).is_some() {
                    self.removes.push(addr);
                }
            }
        }
    }

    /// Takes out the family's own user rows and the kept cells.
    fn drop_rows(&mut self, card: &Reading<'_>) {
        // Only the rows the shape holds: what is taken off is a cell written, charged to the members' budget.
        let held: HashSet<&str> = card
            .shape
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "User")
            .flat_map(|s| s.rows.iter())
            .filter_map(|r| r.name.as_deref())
            .collect();
        for row in [STYLE_ROW, UNIT_ROW, ROUND_ROW, OUTLINE_ROW, TEXT_ROW].into_iter().filter(|row| held.contains(row)) {
            self.user_removes.insert(row.to_owned());
        }
        self.user_removes.extend(card.kept.keys().cloned());
    }

    /// Keeps the `FillGradient` section of the shape's own, row by row, before the first family replaces it, so that the default gives it back: each cell in a user
    /// row of its own, a deleted row or section as a mark.
    fn keep_gradient(&mut self, card: &Reading<'_>) {
        for section in card.shape.sheet.sections.iter().filter(|s| s.name.as_str() == "FillGradient") {
            if section.del {
                self.puts.push((user_addr(&format!("{}{KEPT_DELETED}", kept_gradient_prefix())), constant(1.0)));
            }
            for row in section.rows.iter().take(ROWS_MOST) {
                let Some(ix) = row.ix else { continue };
                if row.del {
                    self.puts.push((user_addr(&format!("{}{ix}_{KEPT_DELETED}", kept_gradient_prefix())), constant(1.0)));
                    continue;
                }
                for name in row.cells.keys() {
                    self.keep(card, &CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), name.as_str()));
                }
            }
        }
    }

    /// Keeps the cell of the shape's own at `addr`, if it has one, before the first family writes over it.
    fn keep(&mut self, card: &Reading<'_>, addr: &CellAddr) {
        if let Some(cell) = card.own(addr) {
            let name = kept_name(addr);
            if !card.kept.contains_key(&name) {
                self.puts.push((user_addr(&name), cell.clone()));
            }
        }
    }
}

/// Whether the cells say the same: a formula by its text, a constant by its value and unit.
fn same_cell(a: &Cell, b: &Cell) -> bool {
    match (&a.formula, &b.formula) {
        (FormulaSlot::Local(x), FormulaSlot::Local(y)) => x.source == y.source,
        (FormulaSlot::Absent, FormulaSlot::Absent) => a.value == b.value && a.unit == b.unit,
        _ => a == b,
    }
}

fn same_section(a: &Section, b: &Section) -> bool {
    let cells = |x: &Cells, y: &Cells| x.len() == y.len() && x.iter().all(|(n, c)| y.get(n.as_str()).is_some_and(|d| same_cell(c, d)));
    a.name == b.name
        && a.ix == b.ix
        && a.del == b.del
        && cells(&a.cells, &b.cells)
        && a.rows.len() == b.rows.len()
        && a.rows
            .iter()
            .zip(b.rows.iter())
            .all(|(x, y)| x.ix == y.ix && x.name == y.name && x.row_type == y.row_type && x.del == y.del && cells(&x.cells, &y.cells))
}

/// Whether the shape's own sections called `name` are exactly `want` (in any order).
fn holds_sections(shape: &Shape, name: &str, want: &[Section]) -> bool {
    let mut held: Vec<&Section> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == name).map(|s| &**s).collect();
    held.shared_sort_by_key(|s| s.ix);
    held.len() == want.len() && held.iter().zip(want).all(|(a, b)| same_section(a, b))
}

/// The size of a card, in drawing units.
type Size = (f64, f64);

/// Whether the user rows a tall family left say the size given, and the card still has it.
fn unchanged(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0e-9 * a.abs().max(1.0)
}

/// A tall family makes a card tall; a family that is not tall, and the default, give the size back unless the person has changed it. → the size the card has after.
#[allow(clippy::too_many_arguments, reason = "one shape of one change, read by the caller")]
fn plan_size(
    res: &Resolver<'_>,
    card: &Reading<'_>,
    master: Option<&Shape>,
    wants_tall: bool,
    size: Size,
    into_odg: bool,
    plan: &mut Plan,
) -> Result<Size, Problem> {
    let (mut width, mut height) = size;
    let memory = card.number(TALL_WIDTH_ROW).zip(card.number(TALL_HEIGHT_ROW));
    match (wants_tall, memory) {
        (true, None) if width >= height * (1.0 - 1.0e-9) => {
            sizable(res, card)?;
            (width, height) = (height, height * 1.25);
            for (name, row, value) in [("Width", TALL_WIDTH_ROW, width), ("Height", TALL_HEIGHT_ROW, height)] {
                let addr = CellAddr::direct(name);
                guarded(res, card, &addr)?;
                plan.keep(card, &addr);
                plan.put(card, addr, constant(value).with_unit("IN"));
                plan.put(card, user_addr(row), constant(value).with_unit("IN"));
            }
            plan.tall = true;
        }
        (false, Some((given_width, given_height))) => {
            if unchanged(width, given_width) && unchanged(height, given_height) {
                sizable(res, card)?;
                for (name, extent) in [("Width", &mut width), ("Height", &mut height)] {
                    let addr = CellAddr::direct(name);
                    guarded(res, card, &addr)?;
                    let back = card.size_before(&addr, master);
                    if let Some(back) = back {
                        *extent = back;
                    }
                    // An `.odg` saved into itself reads a size taken off a shape as a new frame, so there the size is given back as a value.
                    match back.filter(|_| into_odg) {
                        Some(back) => plan.put(card, addr, constant(back).with_unit("IN")),
                        None => plan.restore(card, addr),
                    }
                }
            }
            for row in [TALL_WIDTH_ROW, TALL_HEIGHT_ROW] {
                plan.user_removes.insert(row.to_owned());
            }
            for name in ["Width", "Height"] {
                plan.user_removes.insert(kept_name(&CellAddr::direct(name)));
            }
        }
        _ => {}
    }
    Ok((width, height))
}

/// The locks that stop a card from being made another size.
fn sizable(res: &Resolver<'_>, card: &Reading<'_>) -> Result<(), Problem> {
    for name in ["LockWidth", "LockHeight", "LockAspect"] {
        locked(res, card, name)?;
    }
    Ok(())
}

/// The cells of a `Geometry` section itself that a style writes when it replaces the section.
const GEOMETRY_CELLS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

/// Whether a change may write the `FillGradient` section: it holds at most [`ROWS_MOST`] rows, own and inherited, which is as far as [`Plan::keep_gradient`] keeps them and a
/// guard is looked for, and no formula of them is guarded. A section past that is refused whole: replacing it would lose the rows past it, or write over a guard there.
fn gradient_writable(res: &Resolver<'_>, card: &Reading<'_>) -> Result<(), Problem> {
    let key = SectionKey::new("FillGradient", None);
    // Own rows are counted by themselves too: those under a section marked deleted are kept for the default all the same, and `rows_held` stops at the mark.
    let own = card.shape.sheet.sections.iter().filter(|s| s.name.as_str() == "FillGradient").fold(0_usize, |n, s| n.saturating_add(s.rows.len()));
    if own.max(res.rows_held(&card.sheet, &key).unwrap_or(0)) > ROWS_MOST {
        return Err(Problem::bad(format!(
            "{}: its `FillGradient` holds more than {ROWS_MOST} rows, its master's counted, the most a style reads: nothing was changed",
            card.name
        )));
    }
    for row in res.effective_rows(&card.sheet, &key).unwrap_or_default() {
        let RowKey::Ix(ix) = row.key else { continue };
        for (name, _) in &row.cells {
            guarded(res, card, &CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), name.as_str()))?;
        }
    }
    Ok(())
}

/// The `Geometry` sections of a card, those past [`MAX_OUTLINE_SECTIONS`] or [`MAX_OUTLINE_ROWS`] refused before any is read: the card's own and what it inherits, and every
/// row of its `master`'s, which [`hide_inherited`] walks.
fn outline_keys(res: &Resolver<'_>, card: &Reading<'_>, master: Option<&Shape>) -> Result<Vec<SectionKey>, Problem> {
    let past = |what: &str, most: usize| {
        Problem::bad(format!(
            "{}: its outline holds more than {most} {what} of `Geometry`, its master's counted, the most a style reads: nothing was changed",
            card.name
        ))
    };
    let keys = match res.effective_sections_within(&card.sheet, "Geometry", MAX_OUTLINE_SECTIONS) {
        None => Vec::new(),
        Some(Err(_)) => return Err(past("sections", MAX_OUTLINE_SECTIONS)),
        Some(Ok(keys)) => keys,
    };
    let theirs = || master.into_iter().flat_map(|m| m.sheet.sections.iter()).filter(|s| s.name.as_str() == "Geometry");
    if theirs().take(MAX_OUTLINE_SECTIONS.saturating_add(1)).count() > MAX_OUTLINE_SECTIONS {
        return Err(past("sections", MAX_OUTLINE_SECTIONS));
    }
    let inherited = theirs().fold(0_usize, |n, s| n.saturating_add(s.rows.len()));
    let held = keys.iter().fold(0_usize, |n, key| n.saturating_add(res.rows_held(&card.sheet, key).unwrap_or(0)));
    if inherited.max(held) > MAX_OUTLINE_ROWS {
        return Err(past("rows", MAX_OUTLINE_ROWS));
    }
    Ok(keys)
}

/// Whether a formula of a cell a style writes is guarded: the cells it writes, the box of a picture and every cell of the geometry it replaces.
fn writable(res: &Resolver<'_>, card: &Reading<'_>, master: Option<&Shape>, owned: &[CellAddr]) -> Result<(), Problem> {
    for addr in owned {
        guarded(res, card, addr)?;
    }
    for name in PICTURE_CELLS {
        guarded(res, card, &CellAddr::direct(name))?;
    }
    for key in outline_keys(res, card, master)? {
        for name in GEOMETRY_CELLS {
            guarded(res, card, &CellAddr::in_section("Geometry", key.ix, name))?;
        }
        for row in res.effective_rows(&card.sheet, &key).unwrap_or_default() {
            if let Some((name, _)) = row.cells.iter().find(|(_, resolved)| resolved.formula.cell.is_some_and(Cell::is_guarded)) {
                return Err(Problem::bad(format!(
                    "{}: `Geometry{}.{}` is protected by GUARD, so a style cannot change it: nothing was changed",
                    card.name,
                    key.ix.unwrap_or(0) + 1,
                    name.as_str()
                )));
            }
        }
    }
    Ok(())
}

/// The picture a position holds, if any: its width over its height, whether it is hidden, and whether its `frame` member holds it (the group form), whose
/// box is the member's own and which writes no text block.
#[derive(Clone, Copy)]
struct Held {
    aspect: f64,
    hidden: bool,
    on_frame: bool,
}

impl Held {
    fn of(doc: &Document, at: &ShapeRef) -> Option<Held> {
        let (holder, on_frame) = match org_picture::holder(doc, at) {
            org_picture::Holder::Own(own) => (own, false),
            org_picture::Holder::Frame { frame, .. } => (frame, true),
            org_picture::Holder::None => return None,
        };
        let foreign = doc.shape(&holder)?.foreign.as_ref().filter(|f| f.picture.is_some())?;
        Some(Held { aspect: org_picture::aspect_of(foreign), hidden: org_picture::state(doc, at).hidden, on_frame })
    }
}

/// Whether the picture's own text block (`org_picture`, the single form) writes the cell, which the default builds again from the picture and does not keep.
fn of_picture(held: Option<Held>, addr: &CellAddr) -> bool {
    held.is_some_and(|h| !h.on_frame) && addr.section.is_none() && matches!(addr.cell.as_str(), "TxtWidth" | "TxtPinX")
}

/// What a family writes on a position: its unit, look, geometry, gradient, text, connection points, picture and name.
#[allow(clippy::too_many_arguments, reason = "the parts of one shape read by the caller")]
fn plan_family(
    card: &Reading<'_>,
    family: &Family,
    master: Option<&Shape>,
    held: Option<Held>,
    (sizes, half): (Sizes, Half),
    rows: Rows,
    plan: &mut Plan,
) -> Result<(), Problem> {
    let nominal = if family.tall { TALL } else { NOMINAL };
    let unit = format!("MIN(Width/{},Height/{})", number_text(nominal.0), number_text(nominal.1));
    let (unit_addr, unit_cell) = user_formula(UNIT_ROW, &unit, sizes.u);
    plan.put(card, unit_addr, unit_cell);
    if family.silhouette == Silhouette::Capsule {
        let (addr, cell) = user_formula(ROUND_ROW, "MIN(Width,Height)*0.5", sizes.r);
        plan.put(card, addr, cell);
    } else if card.number(ROUND_ROW).is_some() {
        plan.user_removes.insert(ROUND_ROW.to_owned());
    }
    for (name, cell) in direct_cells(family, sizes, half) {
        plan.put(card, CellAddr::direct(name), cell);
    }
    let geometry = family_geometry(family, master, held.map(|h| h.hidden), sizes)?;
    if !holds_sections(card.shape, "Geometry", &geometry) {
        plan.geometry = Some(geometry);
    }
    let gradient = match family.fill {
        CardFill::Banded(bands, stops) => Some(gradient_section(bands, stops, sizes)?),
        CardFill::Solid(_) => None,
    };
    let wanted: Vec<Section> = gradient.iter().cloned().collect();
    if !holds_sections(card.shape, "FillGradient", &wanted) {
        plan.gradient = Some(gradient);
    }
    for addr in rows.colours {
        plan.put(card, addr, ink_value(family.words.ink));
    }
    for addr in rows.aligns {
        plan.put(card, addr, constant(f64::from(u8::from(family.words.centred))));
    }
    let moved = side_points(family);
    for (n, addr) in rows.sides.into_iter().enumerate() {
        let Some(addr) = addr else { continue };
        match moved {
            Some((left, right)) => plan.put(card, addr, length(if n == 0 { left } else { right }, sizes)),
            None => plan.restore(card, addr),
        }
    }
    if let Some(held) = held {
        if card.own(&user_addr(org_picture::HIDDEN_ROW)).is_none() {
            plan.put(card, user_addr(org_picture::HIDDEN_ROW), constant(0.0));
        }
        // A group's picture is its frame member's, which the family poses in its slot ([`plan_members`]).
        if !held.on_frame {
            for (name, cell) in picture_cells(family, sizes, held.aspect) {
                plan.put(card, CellAddr::direct(name), cell);
            }
        }
        plan.picture_not_shown = family.slot.is_none();
    }
    plan.put(card, user_addr(STYLE_ROW), Cell::constant(Value::from_text(family.id)).with_unit("STR"));
    Ok(())
}

/// The `FillGradient` section [`Plan::keep_gradient`] kept, or `None` when the shape held none of its own.
fn kept_gradient(card: &Reading<'_>) -> Result<Option<Section>, Problem> {
    let prefix = kept_gradient_prefix();
    let mut section = Section::new("FillGradient", None);
    let mut rows: BTreeMap<u32, Row> = BTreeMap::new();
    let mut any = false;
    for (name, cell) in &card.kept {
        let Some(rest) = name.strip_prefix(&prefix) else { continue };
        if rest == KEPT_DELETED {
            section.del = true;
            any = true;
            continue;
        }
        let Some((ix, cell_name)) = rest.split_once('_') else { continue };
        let Ok(ix) = ix.parse::<u32>() else { continue };
        let row = rows.entry(ix).or_insert_with(|| Row { ix: Some(ix), ..Row::default() });
        if cell_name == KEPT_DELETED {
            row.del = true;
        } else {
            row.put_cell(&CellName::new(cell_name), cell.clone())?;
        }
        any = true;
    }
    for (_, row) in rows {
        section.append_row(Arc::new(row));
    }
    Ok(any.then_some(section))
}

/// What the default writes on a position that wears a family: the kept cells, an inherited geometry and the picture's own box again.
#[allow(clippy::too_many_arguments, reason = "the parts of one shape read by the caller")]
fn plan_default(
    card: &Reading<'_>,
    master: Option<&Shape>,
    held: Option<Held>,
    size: Size,
    owned: Vec<CellAddr>,
    into_odg: bool,
    plan: &mut Plan,
) -> Result<(), Problem> {
    for addr in owned {
        if !of_picture(held, &addr) {
            plan.restore(card, addr);
        }
    }
    if card.shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry") {
        // A position that inherited its master's outline shows it again. One that held an outline of its own, one with no master (a file that keeps none) and one of an `.odg` (a save into
        // that file must hold the outline it has) is made a plain rectangle.
        let own = if master.is_some() && card.number(OUTLINE_ROW).is_none() && !into_odg {
            Vec::new()
        } else {
            let square = Path { segments: outline(Silhouette::Square), filled: true, stroked: true, gives_way: false };
            vec![geometry_section(0, &square, Sizes { w: size.0, h: size.1, u: 0.0, r: 0.0, k: 1.0 }, None)?]
        };
        if !holds_sections(card.shape, "Geometry", &own) {
            plan.geometry = Some(own);
        }
    }
    // The gradient of the shape's own comes back, or goes where it held none.
    let gradient = kept_gradient(card)?;
    let wanted: Vec<Section> = gradient.iter().cloned().collect();
    if !holds_sections(card.shape, "FillGradient", &wanted) {
        plan.gradient = Some(gradient);
    }
    match held {
        Some(held) if !held.on_frame => {
            for (name, cell) in org_picture::cells(size.0, size.1, held.aspect) {
                plan.put(card, CellAddr::direct(name), cell);
            }
        }
        _ => {
            for name in PICTURE_CELLS {
                let addr = CellAddr::direct(name);
                if card.own(&addr).is_some() {
                    plan.removes.push(addr);
                }
            }
        }
    }
    plan.drop_rows(card);
    Ok(())
}

/// The change of one position's own sheet: nothing for one that wears no family and is to wear none. `change` is off when the position's family is only drawn again, for a picture
/// put in or taken out: then no lock is asked of the shape and its size stays. `held` is its picture; `words` says whether its own text holds a word (Compact's group holds
/// them on its members) and `half` which part of the words block it takes. → the plan, and the sizes the family draws the card at.
#[allow(clippy::too_many_arguments, reason = "one shape of one change, read by the caller")]
fn plan_card(
    doc: &Document,
    res: &Resolver<'_>,
    at: &ShapeRef,
    shape: &Shape,
    family: Option<&Family>,
    k: f64,
    (change, into_odg): (bool, bool),
    (held, half, words): (Option<Held>, Half, bool),
) -> Result<(Plan, Option<Sizes>), Problem> {
    let card = Reading::of(shape, at);
    let mut plan = Plan::default();
    if !card.styled && family.is_none() {
        return Ok((plan, None));
    }
    if change {
        locked(res, &card, "LockFormat")?;
    }
    let size = match (number(res, &card.sheet, "Width"), number(res, &card.sheet, "Height")) {
        (Some(w), Some(h)) if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 => (w, h),
        _ => return Err(Problem::failed(format!("position {} has no size to draw a card in", card.id))),
    };
    // The master of the shape, whose rows a family hides and whose size a restore goes back to.
    let master: Option<&Shape> = res.master_step(at).ok().flatten().and_then(|step| doc.shape(&step.shape)).map(|shape| &**shape);
    let (width, height) = if change { plan_size(res, &card, master, family.is_some_and(|f| f.tall), size, into_odg, &mut plan)? } else { size };
    let rows = row_addresses(res, &card.sheet, size, &[0, 1]);
    let owned: Vec<CellAddr> = DIRECT
        .iter()
        .map(|n| CellAddr::direct(n))
        .chain(rows.colours.iter().cloned())
        .chain(rows.aligns.iter().cloned())
        .chain(rows.sides.iter().flatten().cloned())
        .collect();
    writable(res, &card, master, &owned)?;
    // A picture drawn again leaves the words as they are; so does a family on a card whose words are its members'.
    let text = shape.text.as_deref().or_else(|| master.and_then(|m| m.text.as_deref()));
    let role = |ix: u32| field_role(res, &card.sheet, ix);
    let drops = Drops::of(res, doc, at);
    let dropped = if change && words { dropped_sizes(text, role, &drops) } else { HashMap::new() };
    let sized = if change && words { sized_rows(&card, &dropped, &drops, &rows.runs) } else { Vec::new() };
    for (addr, _) in &sized {
        guarded(res, &card, addr)?;
    }
    match family {
        Some(family) => {
            // The cells of the shape's own that are written over, the first time a family is put on it.
            if !card.styled {
                if has_own_outline(shape) {
                    plan.put(&card, user_addr(OUTLINE_ROW), constant(1.0));
                }
                owned.iter().filter(|addr| !of_picture(held, addr)).chain(sized.iter().map(|s| &s.0)).for_each(|addr| plan.keep(&card, addr));
                plan.keep_gradient(&card);
            }
            let sizes = Sizes::of(family, width, height, k);
            plan_family(&card, family, master, held, (sizes, half), rows, &mut plan)?;
            if plan.gradient.is_some() {
                gradient_writable(res, &card)?;
            }
            if change {
                plan.own_sizes = dropped.keys().any(|row| !sized.iter().any(|(a, _)| a.row == Some(RowKey::Ix(*row))));
                plan.chars = if words { text.map_or(0, characters) } else { 0 };
                plan.words = sized.iter().map(|s| s.0.clone()).collect();
                if plan.words.is_empty() {
                    plan.user_removes.insert(TEXT_ROW.to_owned());
                }
            }
            Ok((plan, Some(sizes)))
        }
        None => {
            // The rows the name's and the title's fields use (by their formulas); a text with neither field keeps the first two rows' rule.
            let mut first = field_rows(text, role);
            if first.is_empty() {
                first.extend([0, 1]);
            }
            restore_words(&card, master, &sized, &first, &mut plan);
            plan_default(&card, master, held, (width, height), owned, into_odg, &mut plan)?;
            if plan.gradient.is_some() {
                gradient_writable(res, &card)?;
            }
            Ok((plan, None))
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ the members of a group

/// The formula of a distance along the card of the group `group`, for one of its members: the group's `Width`, `Height` and unit, named by its `ID`.
fn group_formula_of(at: At, group: u32) -> Option<String> {
    let (width, height) = (format!("Sheet.{group}!Width"), format!("Sheet.{group}!Height"));
    let (unit, round) = (format!("Sheet.{group}!User.{UNIT_ROW}"), format!("Sheet.{group}!User.{ROUND_ROW}"));
    sum(&[(at.width, &width), (at.height, &height), (at.units, &unit), (at.round, &round)])
}

/// A length of the group's card for a member's cell: the formula and the value it gives for the card.
fn group_length(at: At, sizes: Sizes, group: u32) -> Cell {
    let value = Value::from_text(&number_text(sizes.at(at)));
    group_formula_of(at, group).map_or_else(|| Cell::constant(value.clone()), |f| Cell::with_formula(&f, Some(value.clone()))).with_unit("IN")
}

/// `a` and `b` mixed: `a` for `t` 0, `b` for 1.
fn mix(a: At, b: At, t: f64) -> At {
    At {
        width: a.width + (b.width - a.width) * t,
        height: a.height + (b.height - a.height) * t,
        units: a.units + (b.units - a.units) * t,
        round: a.round + (b.round - a.round) * t,
    }
}

/// `a` times `t`.
fn scaled(a: At, t: f64) -> At {
    At { width: a.width * t, height: a.height * t, units: a.units * t, round: a.round * t }
}

/// A half of a member's own cell `name` (`Width`, `TxtWidth`), whose value is `extent`.
fn half_of(name: &str, extent: f64) -> Cell {
    Cell::with_formula(&format!("{name}*0.5"), Some(Value::from_text(&number_text(extent * 0.5)))).with_unit("IN")
}

/// A member's pose in its group ((3) and (4)): its middle at (`x`, `y`) of the group's card and `w` by `h`, each a length of the card; its local pin its middle.
fn pose(x: At, y: At, w: At, h: At, sizes: Sizes, group: u32) -> Vec<(CellAddr, Cell)> {
    vec![
        (CellAddr::direct("PinX"), group_length(x, sizes, group)),
        (CellAddr::direct("PinY"), group_length(y, sizes, group)),
        (CellAddr::direct("Width"), group_length(w, sizes, group)),
        (CellAddr::direct("Height"), group_length(h, sizes, group)),
        (CellAddr::direct("LocPinX"), half_of("Width", sizes.at(w))),
        (CellAddr::direct("LocPinY"), half_of("Height", sizes.at(h))),
    ]
}

/// The shapes between a group and a member nested in it ((4)): each ancestor's `ID`, and the sum of their places in the group (each `PinX-LocPinX` and
/// `PinY-LocPinY`), which the member's pose subtracts so that it stands where the group's card says.
#[derive(Clone, Debug, Default)]
struct Chain {
    ids: Vec<u32>,
    dx: f64,
    dy: f64,
}

impl Chain {
    /// What the pose subtracts on an axis: `-(Sheet.<a>!PinX-Sheet.<a>!LocPinX)` for each ancestor.
    fn formula(&self, pin: &str, loc: &str) -> String {
        self.ids.iter().map(|a| format!("-(Sheet.{a}!{pin}-Sheet.{a}!{loc})")).collect()
    }
}

/// [`pose`] for a member nested in `chain`'s shapes: its pin, in its parent's frame, is the place on the group's card less the ancestors' places.
fn pose_in(x: At, y: At, w: At, h: At, sizes: Sizes, group: u32, chain: &Chain) -> Vec<(CellAddr, Cell)> {
    let mut out = pose(x, y, w, h, sizes, group);
    if chain.ids.is_empty() {
        return out;
    }
    for (name, at, less, pin, loc) in [("PinX", x, chain.dx, "PinX", "LocPinX"), ("PinY", y, chain.dy, "PinY", "LocPinY")] {
        let formula = format!("{}{}", group_formula_of(at, group).unwrap_or_else(|| "0".to_owned()), chain.formula(pin, loc));
        let cell = Cell::with_formula(&formula, Some(Value::from_text(&number_text(sizes.at(at) - less)))).with_unit("IN");
        if let Some(slot) = out.iter_mut().find(|(addr, _)| addr.cell.as_str() == name) {
            slot.1 = cell;
        }
    }
    out
}

/// The chain of shapes between the position `position` (at `group_at`) and its member at `at` ((4)). A turned or flipped shape in it refuses the change in
/// words: a pose through it would not stand where the card says.
fn chain_of(res: &Resolver<'_>, doc: &Document, group_at: &ShapeRef, at: &ShapeRef, position: u32) -> Result<Chain, Problem> {
    let mut chain = Chain::default();
    let first = group_at.path.len().saturating_add(1);
    for len in first..at.path.len() {
        let Some(path) = at.path.get(..len) else { break };
        let ancestor = ShapeRef { owner: at.owner, path: path.to_vec() };
        let Some(shape) = doc.shape(&ancestor) else { continue };
        let sheet = SheetRef::Shape(ancestor);
        let cell = |name: &str| number(res, &sheet, name).unwrap_or(0.0);
        if cell("Angle").abs() > 1.0e-9 || cell("FlipX") != 0.0 || cell("FlipY") != 0.0 {
            return Err(Problem::bad(format!(
                "shape {} of position {position} is turned or flipped, so a style cannot pose the words inside it: nothing was changed",
                shape.id
            )));
        }
        chain.dx += cell("PinX") - cell("LocPinX");
        chain.dy += cell("PinY") - cell("LocPinY");
        chain.ids.push(shape.id);
    }
    Ok(chain)
}

/// The cells of a member's pose.
const POSE: [&str; 6] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"];

/// The cells of the text block and the margins of Compact's `name` and `title` members.
const MEMBER_TEXT: [&str; 11] = [
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
];

/// The words a style change refuses a position whose tree is past what its parts are read to ((7)).
fn capped_words(position: u32, parts: &Parts) -> String {
    if parts.count > org_group::MAX_MEMBERS {
        format!(
            "position {position} is a group of {} members, more than the {} a style changes: nothing was changed",
            parts.count,
            org_group::MAX_MEMBERS
        )
    } else {
        format!(
            "position {position} holds more than {} shapes, or shapes more than {} levels deep, more than a style changes: nothing was changed",
            org_group::MAX_PART_SHAPES,
            org_group::MAX_PART_DEPTH
        )
    }
}

/// The words the style change refuses a position past [`MAX_POSITION_CELLS`] cells of members.
fn too_many_member_cells(position: u32) -> Problem {
    Problem::bad(format!(
        "the style would write more than the {MAX_POSITION_CELLS} cells a style writes on the members of one position ({MAX_PART_CELLS} for each of the {} shapes of its tree), on the members of position {position}: nothing was changed",
        org_group::MAX_PART_SHAPES
    ))
}

/// 7: whether a change may write `position_cells` cells on the members of `position` and `total` on the members of all the positions planned so far
/// (this one's included): at most [`MAX_POSITION_CELLS`] on one position and [`MAX_MEMBER_CELLS`] in all, else refused in words.
fn member_budget(position: u32, position_cells: usize, total: usize) -> Result<(), Problem> {
    if position_cells > MAX_POSITION_CELLS {
        return Err(too_many_member_cells(position));
    }
    if total > MAX_MEMBER_CELLS {
        return Err(Problem::bad(format!(
            "the style would write more than the {MAX_MEMBER_CELLS} cells of members one change writes ({MAX_PART_CELLS} for each of the {MAX_STYLED} positions a style takes), reached at position {position}: nothing was changed"
        )));
    }
    Ok(())
}

/// The `NoShow` of each `Geometry` section a member draws, its own or its master member's, past [`MAX_POSITION_CELLS`] refused.
fn outline_addrs(res: &Resolver<'_>, sheet: &SheetRef, position: u32) -> Result<Vec<CellAddr>, Problem> {
    match res.effective_sections_within(sheet, "Geometry", MAX_POSITION_CELLS) {
        None => Ok(Vec::new()),
        Some(Err(_)) => Err(too_many_member_cells(position)),
        Some(Ok(keys)) => Ok(keys.into_iter().map(|key| CellAddr::in_section("Geometry", key.ix, "NoShow")).collect()),
    }
}

/// What a family writes on a member of its part, with the values for the group's `sizes`: a `look` hidden (each outline's `NoShow` 1, `HideText` 1, `ShdwPattern` 0), the
/// `frame` posed in the family's slot (or given no size) with its own outline hidden, the `name` and `title` members posed in the upper and the lower half of the family's words
/// block through their `chain` of ancestors, with a text block of their own size, the words' ink and alignment.
fn member_puts(
    family: &Family,
    (part, chain): (Part, &Chain),
    group: u32,
    sizes: Sizes,
    outlines: &[CellAddr],
    rows: &Rows,
) -> Vec<(CellAddr, Cell)> {
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    let one = || constant(1.0);
    match part {
        Part::Look => {
            out.extend(outlines.iter().map(|addr| (addr.clone(), one())));
            out.push((CellAddr::direct("HideText"), one()));
            out.push((CellAddr::direct("ShdwPattern"), constant(0.0)));
        }
        Part::Frame => {
            out.extend(outlines.iter().map(|addr| (addr.clone(), one())));
            match family.slot {
                Some(slot) => {
                    let side = At::units(slot.picture);
                    out.extend(pose(slot.x, slot.y, side, side, sizes, group));
                }
                // A family with no slot holds the picture and shows none of it.
                None => out.extend(pose(At::new(0.5, 0.0, 0.0), MIDDLE, ZERO, ZERO, sizes, group)),
            }
        }
        Part::Name | Part::Title => {
            let Words { left, right, bottom, top_inset, centred, ink } = family.words;
            let top = HIGH.minus(At::units(top_inset));
            let (x, w, h) = (mix(left, right, 0.5), right.minus(left), scaled(top.minus(bottom), 0.5));
            let y = mix(bottom, top, if part == Part::Name { 0.75 } else { 0.25 });
            out.extend(pose_in(x, y, w, h, sizes, group, chain));
            let (wv, hv) = (sizes.at(w), sizes.at(h));
            let own = |formula: &str, value: f64| Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN");
            out.extend([
                (CellAddr::direct("TxtPinX"), half_of("Width", wv)),
                (CellAddr::direct("TxtPinY"), half_of("Height", hv)),
                (CellAddr::direct("TxtWidth"), own("Width", wv)),
                (CellAddr::direct("TxtHeight"), own("Height", hv)),
                (CellAddr::direct("TxtLocPinX"), half_of("TxtWidth", wv)),
                (CellAddr::direct("TxtLocPinY"), half_of("TxtHeight", hv)),
            ]);
            for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                out.push((CellAddr::direct(name), constant(0.0)));
            }
            out.push((CellAddr::direct("VerticalAlign"), one()));
            out.extend(rows.colours.iter().map(|addr| (addr.clone(), ink_value(ink))));
            out.extend(rows.aligns.iter().map(|addr| (addr.clone(), constant(f64::from(u8::from(centred))))));
        }
    }
    out
}

/// The cells a family writes on a member of its part (what [`member_puts`] writes), the ones the default gives back.
fn member_owned(part: Part, outlines: &[CellAddr], rows: &Rows) -> Vec<CellAddr> {
    let direct = |names: &[&str]| names.iter().map(|n| CellAddr::direct(n)).collect::<Vec<_>>();
    match part {
        Part::Look => outlines.iter().cloned().chain(direct(&["HideText", "ShdwPattern"])).collect(),
        Part::Frame => outlines.iter().cloned().chain(direct(&POSE)).collect(),
        Part::Name | Part::Title => {
            direct(&POSE).into_iter().chain(direct(&MEMBER_TEXT)).chain(rows.colours.iter().cloned()).chain(rows.aligns.iter().cloned()).collect()
        }
    }
}

/// The members of a group position that a change writes, with the card whose words are fitted when they are Compact's members'.
#[derive(Default)]
struct MemberPlans {
    plans: Vec<(ShapeRef, u32, Plan)>,
    fitted: Option<Fitted>,
}

impl MemberPlans {
    /// The cells of members this change writes on one position, charged to the budgets of (7): those written and taken off, the user rows taken off, and the
    /// sizes written on the members' words once the card is fitted (each run's and the row that remembers it, [`fit_words`]).
    fn cells_written(&self) -> usize {
        let planned = self.plans.iter().fold(0_usize, |n, (_, _, plan)| {
            n.saturating_add(plan.puts.len()).saturating_add(plan.removes.len()).saturating_add(plan.user_removes.len())
        });
        let fitted = self.fitted.iter().flat_map(|card| &card.parts).filter(|(_, rows)| !rows.is_empty());
        fitted.fold(planned, |n, (_, rows)| n.saturating_add(rows.len()).saturating_add(1))
    }
}

/// What a family writes on the members of the group position `position` (`ID` and place), or what the default gives back ((2) to (5)): each `look` shape of
/// the tree hidden, at every depth, the `frame` posed in the family's slot, the `name` and `title` members posed in its words block through their ancestors and fitted as one
/// card with the group's own words; every cell a member held of its own kept in its own `User.DiaCraftOrgKept_*` rows. `family` is the family and the sizes it draws the group's
/// card at, `None` for the default. A member with `LockFormat`, or a `GUARD` in a cell the change writes, refuses it whole, in words that name the position; so does a turned or
/// flipped shape between the group and a word's member.
fn plan_members(
    doc: &Document,
    res: &Resolver<'_>,
    (position, group_at): (u32, &ShapeRef),
    parts: &Parts,
    family: Option<(&Family, Sizes)>,
    change: bool,
) -> Result<MemberPlans, Problem> {
    let mut out = MemberPlans::default();
    let mut words: Vec<(ShapeRef, Vec<CellAddr>)> = Vec::new();
    let (mut own_sizes, mut chars) = (false, 0_usize);
    for Member { id, at, part, .. } in &parts.members {
        let Some(shape) = doc.shape(at) else { continue };
        let card = Reading::of_member(shape, at, position);
        if !card.styled && family.is_none() {
            continue;
        }
        if change {
            locked(res, &card, "LockFormat")?;
        }
        let outlines = if matches!(part, Part::Look | Part::Frame) { outline_addrs(res, &card.sheet, position)? } else { Vec::new() };
        let is_words = matches!(part, Part::Name | Part::Title);
        let rows = if is_words {
            row_addresses(res, &card.sheet, (0.0, 0.0), &[0])
        } else {
            Rows { runs: Vec::new(), colours: Vec::new(), aligns: Vec::new(), sides: [None, None] }
        };
        let chain = if is_words && family.is_some() { chain_of(res, doc, group_at, at, position)? } else { Chain::default() };
        let owned = member_owned(*part, &outlines, &rows);
        if owned.len() > MAX_POSITION_CELLS {
            return Err(too_many_member_cells(position));
        }
        for addr in &owned {
            guarded(res, &card, addr)?;
        }
        // Compact's words: the sizes of the member's runs, which the family fits.
        let master: Option<&Shape> = res.master_step(at).ok().flatten().and_then(|step| doc.shape(&step.shape)).map(|shape| &**shape);
        let text = shape.text.as_deref().or_else(|| master.and_then(|m| m.text.as_deref()));
        let drops = Drops::of(res, doc, at);
        let dropped = if is_words && change { dropped_sizes(text, |_| None, &drops) } else { HashMap::new() };
        let sized = if is_words && change { sized_rows(&card, &dropped, &drops, &rows.runs) } else { Vec::new() };
        for (addr, _) in &sized {
            guarded(res, &card, addr)?;
        }
        let mut plan = Plan::default();
        match family {
            Some((family, sizes)) => {
                if !card.styled {
                    owned.iter().chain(sized.iter().map(|s| &s.0)).for_each(|addr| plan.keep(&card, addr));
                }
                for (addr, cell) in member_puts(family, (*part, &chain), position, sizes, &outlines, &rows) {
                    plan.put(&card, addr, cell);
                }
                plan.put(&card, user_addr(STYLE_ROW), Cell::constant(Value::from_text(family.id)).with_unit("STR"));
                if is_words && change {
                    own_sizes = own_sizes || dropped.keys().any(|row| !sized.iter().any(|(a, _)| a.row == Some(RowKey::Ix(*row))));
                    chars = chars.saturating_add(text.map_or(0, characters));
                    words.push((at.clone(), sized.iter().map(|s| s.0.clone()).collect()));
                }
            }
            None => {
                // A member's sizes go back to what it held, or inherits.
                for addr in owned.into_iter().chain(sized.into_iter().map(|s| s.0)) {
                    plan.restore(&card, addr);
                }
                plan.drop_rows(&card);
            }
        }
        out.plans.push((at.clone(), *id, plan));
    }
    // Every member that holds words is of the card, one whose runs all keep a size of a person's own too: its words are measured with the others'.
    if !words.is_empty() {
        out.fitted = Some(Fitted { id: position, parts: words, own_sizes, chars });
    }
    Ok(out)
}

/// What a connector of the chart is given: the ink bus, or what it had back.
fn plan_connector(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape, family: Option<&Family>) -> Result<Plan, Problem> {
    let card = Reading::of(shape, at);
    let mut plan = Plan::default();
    if !card.styled && family.is_none() {
        return Ok(plan);
    }
    locked(res, &card, "LockFormat")?;
    for name in BUS_CELLS {
        guarded(res, &card, &CellAddr::direct(name))?;
    }
    match family {
        Some(family) => {
            if !card.styled {
                for name in BUS_CELLS {
                    plan.keep(&card, &CellAddr::direct(name));
                }
            }
            // A line's weight is paper units, so the bus is as heavy on a scaled page as on a plain one.
            let weight = constant(BUS_WEIGHT).with_unit("PT");
            let cells = [
                ("LineColor", ink_cell(Ink::Black)),
                ("LineColorTrans", constant(0.0)),
                ("LineWeight", weight),
                ("LinePattern", constant(1.0)),
                ("Rounding", constant(0.0)),
                ("BeginArrow", constant(0.0)),
                ("EndArrow", constant(0.0)),
            ];
            for (name, cell) in cells {
                plan.put(&card, CellAddr::direct(name), cell);
            }
            plan.put(&card, user_addr(STYLE_ROW), Cell::constant(Value::from_text(family.id)).with_unit("STR"));
        }
        None => {
            for name in BUS_CELLS {
                plan.restore(&card, CellAddr::direct(name));
            }
            plan.drop_rows(&card);
        }
    }
    Ok(plan)
}

/// Writes the sections and takes out the cells and rows of one plan. The cells to write are given back, to be written in one batch with the others'.
fn apply_plan(doc: &mut Document, page: u32, at: &ShapeRef, plan: Plan, writes: &mut Vec<(SheetRef, CellAddr, CellEdit)>) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    if !plan.removes.is_empty() || plan.geometry.is_some() || plan.gradient.is_some() || !plan.user_removes.is_empty() {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        if let Some(geometry) = plan.geometry {
            counted.remove_sections(|s| s.name.as_str() == "Geometry");
            for section in geometry {
                counted.push_section(Arc::new(section));
            }
        }
        if let Some(gradient) = plan.gradient {
            counted.remove_sections(|s| s.name.as_str() == "FillGradient");
            if let Some(section) = gradient {
                counted.push_section(Arc::new(section));
            }
        }
        let mut emptied: HashSet<(String, u32)> = HashSet::new();
        // The sections a cell of their own was taken from (a member's `Geometry` `NoShow`): one left with nothing goes, and the member inherits the section again.
        let mut bare: HashSet<(String, Option<u32>)> = HashSet::new();
        for addr in &plan.removes {
            counted.remove_cell(addr);
            match (&addr.section, &addr.row) {
                (Some(section), Some(RowKey::Ix(ix))) => {
                    emptied.insert((section.name.as_str().to_owned(), *ix));
                }
                (Some(section), None) => {
                    bare.insert((section.name.as_str().to_owned(), section.ix));
                }
                _ => {}
            }
        }
        // A row that a family alone made, and a section it alone made, go with their cells.
        for section in counted.sheet.sections.iter_mut() {
            let name = section.name.as_str().to_owned();
            let drops_user = name == "User" && section.rows.iter().any(|r| r.name.as_deref().is_some_and(|n| plan.user_removes.contains(n)));
            let drops_empty = emptied.iter().any(|(s, _)| *s == name);
            if drops_user || drops_empty {
                let section = Arc::make_mut(section);
                section.retain_rows(|row| {
                    let user = row.name.as_deref().is_some_and(|n| name == "User" && plan.user_removes.contains(n));
                    let empty = row.cells.is_empty() && !row.del && row.ix.is_some_and(|ix| emptied.contains(&(name.clone(), ix)));
                    !(user || empty)
                });
            }
        }
        // A section a cell was taken from that is left with no cell of its own (its rows only the results a recalculation keeps of its master's) is no section of the shape's own.
        let inherited_only = |s: &Section| s.rows.iter().all(|r| !r.del && r.cells.values().all(|c| matches!(c.formula, FormulaSlot::Inherit)));
        counted.remove_sections(|s| {
            s.cells.is_empty()
                && !s.del
                && ((s.rows.is_empty() && matches!(s.name.as_str(), "Character" | "Paragraph" | "Connection" | "User"))
                    || (bare.contains(&(s.name.as_str().to_owned(), s.ix)) && inherited_only(s)))
        });
    }
    writes.extend(plan.puts.into_iter().map(|(addr, cell)| (sheet.clone(), addr, CellEdit::Cell(cell))));
    Ok(())
}

/// What a change of style did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// The positions and the connectors of the page's chart.
    pub positions: usize,
    pub connectors: usize,
    /// How many cards were made tall, and how many hold a picture the family does not show.
    pub made_tall: usize,
    pub pictures_not_shown: usize,
    /// Whether the drawing changed at all.
    pub changed: bool,
}

/// Puts `family` on every position of page `page` and on every connector that links two of them, or with none takes the families away. `into_odg` says
/// the drawing's own file is an `.odg`, whose saves must find an outline on a shape that has had one. Refused, with the document as it was, for a page with no position, more than
/// [`MAX_STYLED`] positions, a shape on a locked layer, a lock or a `GUARD`.
pub fn change(doc: &mut Document, page: u32, family: Option<&Family>, into_odg: bool) -> Result<Change, Problem> {
    let positions = org::positions(doc, page)?;
    if positions.is_empty() {
        return Err(Problem::bad("the page has no org chart: drop a position from the Organization Chart Shapes onto it"));
    }
    if positions.len() > MAX_STYLED {
        return Err(Problem::failed(format!(
            "the chart has {} positions, more than the {MAX_STYLED} a style is put on at once: split the drawing over pages",
            positions.len()
        )));
    }
    let chart = org::chart(doc, page)?;
    let on_page = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let places: HashMap<u32, u32> = on_page.shapes.iter().enumerate().map(|(i, s)| (s.id, u32::try_from(i).unwrap_or(u32::MAX))).collect();
    let at_of = |id: u32| places.get(&id).map(|i| ShapeRef { owner: Owner::Page(page), path: vec![*i] });
    let of_position: HashSet<u32> = positions.iter().map(|p| p.id).collect();
    let mut listed = HashSet::new();
    let mut connectors: Vec<u32> = chart.links.iter().map(|l| l.connector).filter(|id| !of_position.contains(id) && listed.insert(*id)).collect();
    if family.is_none() {
        // A connector that was given a family and links nothing now gets its own look back too.
        let marked = on_page.shapes.iter().filter(|s| !of_position.contains(&s.id) && user_text(s, STYLE_ROW).is_some_and(|id| !id.is_empty()));
        connectors.extend(marked.map(|s| s.id).filter(|id| listed.insert(*id)));
    }
    // The members of the group positions: a member on a locked layer refuses the change as its position does.
    let mut groups: Vec<(u32, Parts)> = Vec::new();
    for position in &positions {
        if org_group::form(doc, &position.at) == Form::Group {
            groups.push((position.id, org_group::parts(doc, &position.at)));
        }
    }
    let of_member: HashMap<u32, u32> = groups.iter().flat_map(|(group, parts)| parts.members.iter().map(move |m| (m.id, *group))).collect();
    let named: Vec<u32> = positions.iter().map(|p| p.id).chain(connectors.iter().copied()).chain(of_member.keys().copied()).collect();
    if let Some((id, layer)) = layers::first_locked(doc, page, &named)? {
        let words = layers::locked_words(id, &layer);
        return Err(Problem::bad(match of_member.get(&id) {
            Some(group) => format!("{words} (shape {id} is a member of position {group})"),
            None => words,
        }));
    }
    let before = doc.clone();
    let k = units_per_inch(&before, page);
    let res = Resolver::new(&before);
    let mut out =
        Change { positions: positions.len(), connectors: chart.links.iter().map(|l| l.connector).collect::<HashSet<_>>().len(), ..Change::default() };
    let mut plans: Vec<(ShapeRef, u32, Plan)> = Vec::new();
    let mut cards: Vec<Fitted> = Vec::new();
    let mut member_cells = 0_usize;
    for position in &positions {
        let Some(shape) = before.shape(&position.at) else { continue };
        let parts = groups.iter().find(|(id, _)| *id == position.id).map(|(_, parts)| parts);
        if let Some(parts) = parts.filter(|p| p.is_capped())
            && (family.is_some() || style_of(&before, &position.at).is_some())
        {
            return Err(Problem::bad(capped_words(position.id, parts)));
        }
        let homes = org_group::text_homes(&before, &position.at);
        let (words, half) = (homes.on(&position.at), Half::of_homes(&homes, &position.at));
        let held = Held::of(&before, &position.at);
        let (mut plan, sizes) = plan_card(&before, &res, &position.at, shape, family, k, (true, into_odg), (held, half, words))?;
        out.made_tall += usize::from(plan.tall);
        out.pictures_not_shown += usize::from(plan.picture_not_shown);
        // The position's own words, and its members' (Compact's, Belt's name), are fitted as one card to one size ((4)), each measured whether or not it has a run to size.
        let mut card = (family.is_some() && words).then(|| Fitted {
            id: position.id,
            parts: vec![(position.at.clone(), std::mem::take(&mut plan.words))],
            own_sizes: plan.own_sizes,
            chars: plan.chars,
        });
        plans.push((position.at.clone(), position.id, plan));
        if let Some(parts) = parts {
            let members = plan_members(&before, &res, (position.id, &position.at), parts, family.zip(sizes), true)?;
            let position_cells = members.cells_written();
            member_cells = member_cells.saturating_add(position_cells);
            member_budget(position.id, position_cells, member_cells)?;
            card = match (card, members.fitted) {
                (Some(mut own), Some(theirs)) => {
                    own.parts.extend(theirs.parts);
                    own.own_sizes = own.own_sizes || theirs.own_sizes;
                    own.chars = own.chars.saturating_add(theirs.chars);
                    Some(own)
                }
                (own, theirs) => own.or(theirs),
            };
            plans.extend(members.plans);
        }
        // A card with no run to size is not measured.
        cards.extend(card.filter(|card| card.parts.iter().any(|(_, rows)| !rows.is_empty())));
    }
    for id in connectors {
        let Some(at) = at_of(id) else { continue };
        let Some(shape) = before.shape(&at) else { continue };
        let plan = plan_connector(&res, &at, shape, family)?;
        plans.push((at, id, plan));
    }
    let mut touched = Vec::new();
    let mut writes = Vec::new();
    for (at, id, plan) in plans {
        if plan.is_empty() {
            continue;
        }
        // A member's change is its position's: the connectors glued to the position are the ones that follow it.
        let id = of_member.get(&id).copied().unwrap_or(id);
        if !touched.contains(&id) {
            touched.push(id);
        }
        apply_plan(doc, page, &at, plan, &mut writes)?;
    }
    if !touched.is_empty() {
        write_cells(doc, writes)?;
    }
    // The words are fitted to the cards as the family has left them.
    for id in fit_words(doc, &cards, k)? {
        if !touched.contains(&id) {
            touched.push(id);
        }
    }
    if !touched.is_empty() {
        out.changed = *doc != before;
        if out.changed {
            settle(doc, &before, page, &touched, &[])?;
        }
    }
    Ok(out)
}

/// Draws the family of position `at` again from what the position holds now (a picture put in it, taken out of it, changed). Nothing for a position with no family. The caller settles the page.
pub(super) fn refresh(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let Some(family) = style_of(doc, at).as_deref().and_then(family) else { return Ok(()) };
    let before = doc.clone();
    let k = units_per_inch(&before, page);
    let res = Resolver::new(&before);
    let shape = before.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let homes = org_group::text_homes(&before, at);
    let (words, half) = (homes.on(at), Half::of_homes(&homes, at));
    let (plan, sizes) = plan_card(&before, &res, at, shape, Some(family), k, (false, false), (Held::of(&before, at), half, words))?;
    let mut writes = Vec::new();
    apply_plan(doc, page, at, plan, &mut writes)?;
    // A group's frame keeps its place in the slot: its members are drawn again with it.
    if org_group::form(&before, at) == Form::Group {
        let parts = org_group::parts(&before, at);
        if !parts.is_capped() {
            for (member, _, plan) in plan_members(&before, &res, (shape.id, at), &parts, sizes.map(|s| (family, s)), false)?.plans {
                apply_plan(doc, page, &member, plan, &mut writes)?;
            }
        }
    }
    write_cells(doc, writes)
}

/// The width and the height of the page a gallery's picture is drawn on, in inches: the shape of the tile's picture box.
pub const SAMPLE_WIDTH: f64 = 5.2;
pub const SAMPLE_HEIGHT: f64 = SAMPLE_WIDTH * 56.0 / 92.0;

/// A drawing of three cards, an executive over two managers, wearing the family `id` (or [`DEFAULT`]) by the very change `orgchart.change_style` makes: what the Change Style gallery
/// draws its pictures of. The names and titles are strokes, which show the family's ink and alignment and read as no word.
pub fn sample(id: &str) -> Result<Document, Problem> {
    let worn = match id {
        DEFAULT => None,
        id => Some(family(id).ok_or_else(|| Problem::bad(format!("there is no org chart style family `{id}`")))?),
    };
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    crate::draw::set_size(&mut doc, page, crate::draw::SizeChoice::Custom { width: SAMPLE_WIDTH, height: SAMPLE_HEIGHT })?;
    let mut cards = [0_u32; 3];
    for (card, (master, x, y)) in
        cards.iter_mut().zip([("orgchart.executive", 2.6, 2.45), ("orgchart.manager", 1.35, 0.72), ("orgchart.manager", 3.85, 0.72)])
    {
        let spec = stencil::find_master(master).ok_or_else(|| Problem::failed("a position master went away"))?;
        *card = drop_shape(&mut doc, page, spec, x, y)?.id;
    }
    let before = doc.clone();
    let mut writes = Vec::new();
    for position in org::positions(&doc, page)? {
        for (row, strokes) in [("Name", "\u{2014}\u{2014}\u{2014}\u{2014}"), ("Title", "\u{2014}\u{2014}\u{2014}")] {
            let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
            let cell = Cell::constant(Value::from_text(strokes)).with_unit("STR");
            writes.push((SheetRef::Shape(position.at.clone()), addr, CellEdit::Cell(cell)));
        }
    }
    write_cells(&mut doc, writes)?;
    let [boss, left, right] = cards;
    settle(&mut doc, &before, page, &cards, &[])?;
    // The connectors are made as a drop makes them, and the cards stay where they were put (a link would move a report after its manager's others).
    for report in [left, right] {
        add_connector_above(&mut doc, page, &End::Shape { id: boss, point: None }, &End::Shape { id: report, point: None }, 0)?;
    }
    if worn.is_some() {
        change(&mut doc, page, worn, false)?;
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_a_text_are_read_no_further_than_the_characters_that_are_measured() {
        // A master's text is walked for every position of a page.
        let parts = vec![
            TextPart::Cp(0),
            TextPart::Chars("a".repeat(MAX_FITTED_CHARS + 1).into()),
            TextPart::Chars("\nmore".into()),
            TextPart::Cp(7),
            TextPart::Chars("b".into()),
        ];
        let read = dropped_lines(Some(&Text { parts, ..Text::default() }), |_| None);
        assert_eq!(read.keys().copied().collect::<Vec<_>>(), [0], "{read:?}");
    }

    /// 7: the user rows a change takes off a member, and the sizes written on its words once they are fitted, are cells the change writes.
    #[test]
    fn the_budget_of_a_positions_members_counts_the_rows_removed_and_the_sizes_fitted_later() {
        let at = ShapeRef { owner: Owner::Page(1), path: vec![0, 0] };
        let plan = Plan {
            puts: vec![(user_addr("a"), constant(1.0)), (user_addr("b"), constant(1.0))],
            removes: vec![user_addr("c")],
            user_removes: ["d", "e", "f"].map(str::to_owned).into_iter().collect(),
            ..Plan::default()
        };
        let rows = vec![in_row("Character", 0, "Size"), in_row("Character", 1, "Size")];
        let members = MemberPlans {
            plans: vec![(at.clone(), 2, plan)],
            // Two rows and the row that remembers the size, on the one member whose words are fitted; none on the member with no row to size.
            fitted: Some(Fitted { id: 1, parts: vec![(at.clone(), rows), (at, Vec::new())], own_sizes: true, chars: 0 }),
        };
        assert_eq!(members.cells_written(), 2 + 1 + 3 + 3);
    }

    /// A chart of the most positions a style takes, of the card with the most members (Compact's), can take the style away again: the cells charged for one position's members are no
    /// more than the average the total allows.
    #[test]
    fn a_compact_positions_default_is_within_the_members_budget_of_each_position() {
        let mut s = crate::Session::new();
        s.execute("file.new", &serde_json::json!({})).unwrap();
        let dropped = s.execute("shape.drop", &serde_json::json!({"master": "orgchart-compact.executive", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
        let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
        s.execute("orgchart.change_style", &serde_json::json!({"style": "tide-ledger"})).unwrap();
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let parts = org_group::parts(doc, &at);
        let members = plan_members(doc, &Resolver::new(doc), (id, &at), &parts, None, true).unwrap();
        let cells = members.cells_written();
        assert!(cells <= MAX_MEMBER_CELLS / MAX_STYLED, "{cells} cells for the members of one position");
    }

    #[test]
    fn the_name_and_the_title_are_found_by_the_formulas_of_their_fields_not_by_their_rows() {
        // A family's text with the title first (Tab's), in row 0, and the name below it, in row 1.
        let parts = vec![
            TextPart::Cp(0),
            TextPart::Fld { ix: 4, text: "Title".into() },
            TextPart::Chars("\n".into()),
            TextPart::Cp(1),
            TextPart::Fld { ix: 3, text: "Name".into() },
        ];
        let text = Text { parts, ..Text::default() };
        let role = |ix: u32| match ix {
            3 => Some(Role::Name),
            4 => Some(Role::Title),
            _ => None,
        };
        let read = dropped_lines(Some(&text), role);
        assert_eq!((read.get(&0), read.get(&1)), (Some(&Role::Title), Some(&Role::Name)), "{read:?}");
        assert_eq!(field_rows(Some(&text), role), HashSet::from([0, 1]));
        // With no fields, the lines say it: the first line is the name's.
        let read = dropped_lines(Some(&text), |_| None);
        assert_eq!((read.get(&0), read.get(&1)), (Some(&Role::Name), Some(&Role::Title)), "{read:?}");
        // The sizes are the master's: its row, else its line's row, else its row 0; with no master size at all, the 8 pt both lines of a position drop with.
        let drops = Drops { rows: HashMap::from([(0, 9.0 / 72.0)]), name: None, title: Some(9.0 / 72.0) };
        assert_eq!((drops.size(0, Role::Name), drops.size(3, Role::Title), drops.size(4, Role::Name)), (9.0 / 72.0, 9.0 / 72.0, 9.0 / 72.0));
        assert_eq!((Drops::default().size(0, Role::Name), Drops::default().size(1, Role::Title)), (8.0 / 72.0, 8.0 / 72.0));
    }

    #[test]
    fn the_member_budget_is_one_for_each_position_under_one_for_the_change() {
        assert_eq!((MAX_POSITION_CELLS, MAX_MEMBER_CELLS), (4_096, 320_000));
        assert!(member_budget(7, MAX_POSITION_CELLS, MAX_MEMBER_CELLS).is_ok());
        let one = member_budget(7, MAX_POSITION_CELLS + 1, MAX_POSITION_CELLS + 1).unwrap_err().message;
        assert!(one.contains("4096") && one.contains("position 7"), "{one}");
        let all = member_budget(9, 50, MAX_MEMBER_CELLS + 1).unwrap_err().message;
        assert!(all.contains("320000") && all.contains("position 9"), "{all}");
    }

    #[test]
    fn a_fields_role_is_read_from_its_formula() {
        for (formula, want) in [
            ("Prop.Name", Some(Role::Name)),
            ("=prop.name", Some(Role::Name)),
            (" Prop.Title.Value ", Some(Role::Title)),
            ("Sheet.12!Prop.Name", Some(Role::Name)),
            ("=Sheet.5!prop.title.value", Some(Role::Title)),
            ("Sheet.5!Prop.Department", None),
            ("Prop.Department", None),
            ("Prop.Names", None),
            ("", None),
            ("é.Value", None),
        ] {
            assert_eq!(org_group::field_role(formula), want, "{formula:?}");
        }
    }
}
