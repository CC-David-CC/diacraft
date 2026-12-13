//! The fifteen decorative container designs (`docs/editing-commands.md`, "Containers"): the recipes of
//! the boards `containers-01` and `containers-02` of `docs/design/decorative-sets/0.2.6/` as code. DiaCraft's own artwork, rebuilt as editable shapes; no picture of a board is in the program, and
//! nothing is traced from another product.
//!
//! * A group of members; ours. A shape has one fill and one line, and a design has two or three inks, so a container of a design is a **group**: it holds the role, the
//!   settings, the connection points and the ties, and draws nothing of its own, and each member is one fill and one line (`User.DiaCraftContainerPart` names which part it is). Every member is the
//!   group's box (the title member is the region of the heading), placed by `GUARD`ed formulas of the group, so that a resize of the group draws the design again and nobody drags a part away. The
//!   **title member** is last: it is where typing on the selected container goes (`IsTextEditTarget` 0), and it holds the heading's words, since a drawing saved as `.odg` can hold
//!   text on a member and not on a group.
//! * The nominal container. A recipe is drawn on a container of 240 by 130 units with the heading along the top; **one unit is 1/72 inch on paper** (the boards' pixel), and the
//!   recipe's strokes are widths of paper. A share is a share of the box; a number of units (a radius, a post, a bevel) is that long in a box whose shorter side is 130 units or more and shrinks with a
//!   smaller one (`MIN(n, MIN(Width,Height)*n/130)`).
//! * The heading's side. The whole design turns with the heading: along the heading's side and depth away from it. The three designs whose heading is down the side
//!   (Quarry Lane, Reed Sleeve, Harbor Hinge) start on the left.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Row, Section, Shape, ShapeType, Sheet, Value};

use super::{Side, user_rows_of};
use crate::draw::decor::Ink;
use crate::stencil::{flagged_section, length, length_formula, number_text, plain, put, row};

/// The paper length of one unit of the boards, in inches.
pub(crate) const UNIT_INCHES: f64 = 1.0 / 72.0;
/// The nominal container of the boards, in units.
pub(crate) const NOMINAL: (f64, f64) = (240.0, 130.0);
/// The room kept round the members of a new design container, in units (the recipes' 10 units of content padding).
pub(crate) const PADDING_UNITS: f64 = 10.0;
/// The shorter side of the nominal container, under which a fixed number of units shrinks.
const SHORT_SIDE: f64 = 130.0;
/// The cosine of an eighth of a turn: where the middle of a quarter arc lies from its centre.
const EIGHTH: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The `User` row of a member of a design container: which part of the design it is.
pub(crate) const PART_ROW: &str = "DiaCraftContainerPart";
/// The part that holds the heading's words.
pub(crate) const TITLE_PART: &str = "title";

/// One of the fifteen designs.
#[derive(Debug)]
pub struct Design {
    /// A stable lowercase id programs use (`container.add {style}`).
    pub id: &'static str,
    /// The design's name on its board.
    pub name: &'static str,
    /// The board it is drawn from, its row and its column, counted from 1.
    pub board: &'static str,
    pub row: u8,
    pub column: u8,
    /// The side the heading is on when the design is put on a page.
    pub side: Side,
    /// The heading's band along the heading's side, which the members of a fitted container keep clear of: a share of the box's depth and a number of units.
    pub(crate) band: (f64, f64),
    /// The ink the heading's words are written in.
    pub(crate) ink: Ink,
    /// The heading's `HorzAlign`: 0 left, 1 centre.
    pub(crate) align: u8,
    /// The room beside the words, in units.
    pub(crate) padding: f64,
    draw: fn(&Frame) -> Drawing,
}

/// A design is the design of its id: the table holds each once.
impl PartialEq for Design {
    fn eq(&self, other: &Design) -> bool {
        self.id == other.id
    }
}

const TOP: Side = Side::Top;
const LEFT: Side = Side::Left;

#[allow(clippy::too_many_arguments, reason = "one row of the table of designs")]
const fn design(
    id: &'static str,
    name: &'static str,
    (board, row, column): (&'static str, u8, u8),
    side: Side,
    band: (f64, f64),
    ink: Ink,
    (align, padding): (u8, f64),
    draw: fn(&Frame) -> Drawing,
) -> Design {
    Design { id, name, board, row, column, side, band, ink, align, padding, draw }
}

const ONE: &str = "containers-01";
const TWO: &str = "containers-02";
const LEFT_TEXT: (u8, f64) = (0, PADDING_UNITS);
const CENTRED_TEXT: (u8, f64) = (1, 2.0);

/// The fifteen designs, in board order.
pub const DESIGNS: [Design; 15] = [
    design("marsh-header", "Marsh Header", (ONE, 1, 1), TOP, (0.18, 0.0), Ink::Paper, LEFT_TEXT, marsh_header),
    design("folio-tab", "Folio Tab", (ONE, 1, 2), TOP, (0.2, 0.0), Ink::Paper, LEFT_TEXT, folio_tab),
    design("quarry-lane", "Quarry Lane", (ONE, 1, 3), LEFT, (0.2, 0.0), Ink::Black, CENTRED_TEXT, quarry_lane),
    design("reed-sleeve", "Reed Sleeve", (ONE, 2, 1), LEFT, (0.12, 0.0), Ink::Paper, CENTRED_TEXT, reed_sleeve),
    design("lacuna-rim", "Lacuna Rim", (ONE, 2, 2), TOP, (0.2, 0.0), Ink::Black, CENTRED_TEXT, lacuna_rim),
    design("sail-canopy", "Sail Canopy", (ONE, 2, 3), TOP, (0.2, 0.0), Ink::Paper, CENTRED_TEXT, sail_canopy),
    design("pier-posts", "Pier Posts", (ONE, 3, 1), TOP, (0.2, 0.0), Ink::Black, LEFT_TEXT, pier_posts),
    design("dune-pocket", "Dune Pocket", (ONE, 3, 2), TOP, (0.2, 0.0), Ink::Black, LEFT_TEXT, dune_pocket),
    design("sounding-bay", "Sounding Bay", (TWO, 1, 1), TOP, (0.25, 0.0), Ink::Black, LEFT_TEXT, sounding_bay),
    design("elm-ledger", "Elm Ledger", (TWO, 1, 2), TOP, (0.2, 0.0), Ink::Black, (0, 4.0), elm_ledger),
    design("harbor-hinge", "Harbor Hinge", (TWO, 1, 3), LEFT, (0.12, 0.0), Ink::Paper, CENTRED_TEXT, harbor_hinge),
    design("tern-nest", "Tern Nest", (TWO, 2, 1), TOP, (0.2, 0.0), Ink::Black, LEFT_TEXT, tern_nest),
    design("coil-frame", "Coil Frame", (TWO, 2, 2), TOP, (0.2, 0.0), Ink::Black, LEFT_TEXT, coil_frame),
    design("silt-terrace", "Silt Terrace", (TWO, 2, 3), TOP, (0.2, 0.0), Ink::Paper, CENTRED_TEXT, silt_terrace),
    design("polder-rail", "Polder Rail", (TWO, 3, 1), TOP, (0.2, 9.0), Ink::Black, LEFT_TEXT, polder_rail),
];

/// The design with this id.
pub(crate) fn find(id: &str) -> Option<&'static Design> {
    DESIGNS.iter().find(|d| d.id == id)
}

// ---- lengths as formulas ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// How a length's formula is bracketed when it is a part of another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bracket {
    /// A number, a name or a call: no brackets anywhere.
    Atom,
    /// A product: brackets under a division, none under a sum.
    Product,
    /// A sum: brackets under a product and after a minus.
    Sum,
}

/// A length: the formula that gives it and its value for the box the design is drawn in. A length that is 0 whatever the box is has no formula.
#[derive(Clone, Debug)]
pub(crate) struct E {
    text: String,
    value: f64,
    bracket: Bracket,
    /// The name of a side of the box and the share of it that the length is, when it is nothing else (a 0 names none): an `.odg` writes such a length, or one a function gives, as an outline other
    /// programs read, and a sum of a side's own shares as a rectangle, so a cell holds the one share.
    share: Option<(String, f64)>,
}

impl E {
    fn zero() -> E {
        E { text: "0".to_owned(), value: 0.0, bracket: Bracket::Atom, share: Some((String::new(), 0.0)) }
    }

    fn number(value: f64) -> E {
        E { text: number_text(value), value, bracket: Bracket::Atom, share: None }
    }

    fn name(name: &str, value: f64) -> E {
        E { text: name.to_owned(), value, bracket: Bracket::Atom, share: Some((name.to_owned(), 1.0)) }
    }

    /// The share of one side that `self` and `sign` times `other` come to, when both are shares of the same side (or 0).
    fn shared(&self, other: &E, sign: f64) -> Option<(String, f64)> {
        let ((a, p), (b, q)) = (self.share.as_ref()?, other.share.as_ref()?);
        (a == b || a.is_empty() || b.is_empty()).then(|| (if a.is_empty() { b.clone() } else { a.clone() }, p + sign * q))
    }

    fn is_zero(&self) -> bool {
        self.text == "0"
    }

    /// The formula as a part of a product or after a minus.
    fn bracketed(&self) -> String {
        match self.bracket {
            Bracket::Sum => format!("({})", self.text),
            Bracket::Atom | Bracket::Product => self.text.clone(),
        }
    }

    fn times(&self, k: f64) -> E {
        let by = number_text(k);
        if by == "0" || self.is_zero() {
            E::zero()
        } else if by == "1" {
            self.clone()
        } else {
            let share = self.share.as_ref().map(|(side, share)| (side.clone(), share * k));
            E { text: format!("{}*{by}", self.bracketed()), value: self.value * k, bracket: Bracket::Product, share }
        }
    }

    fn plus(&self, other: &E) -> E {
        if self.is_zero() {
            other.clone()
        } else if other.is_zero() {
            self.clone()
        } else {
            E {
                text: format!("{}+{}", self.text, other.text),
                value: self.value + other.value,
                bracket: Bracket::Sum,
                share: self.shared(other, 1.0),
            }
        }
    }

    fn minus(&self, other: &E) -> E {
        if other.is_zero() {
            self.clone()
        } else {
            E {
                text: format!("{}-{}", self.text, other.bracketed()),
                value: self.value - other.value,
                bracket: Bracket::Sum,
                share: self.shared(other, -1.0),
            }
        }
    }

    fn times_each(&self, other: &E) -> E {
        E { text: format!("{}*{}", self.bracketed(), other.bracketed()), value: self.value * other.value, bracket: Bracket::Product, share: None }
    }

    fn call(name: &str, args: &[&E], value: f64) -> E {
        let list: Vec<&str> = args.iter().map(|a| a.text.as_str()).collect();
        E { text: format!("{name}({})", list.join(",")), value, bracket: Bracket::Atom, share: None }
    }

    fn min(&self, other: &E) -> E {
        E::call("MIN", &[self, other], self.value.min(other.value))
    }

    fn at_least_zero(&self) -> E {
        E::call("MAX", &[&E::zero(), self], self.value.max(0.0))
    }

    fn root(&self) -> E {
        E::call("SQRT", &[self], self.value.max(0.0).sqrt())
    }

    /// The length as a cell: the number 0, a share of one side as `side*k`, or else its formula, with the value.
    fn cell(&self) -> Cell {
        if self.is_zero() {
            return length(0.0);
        }
        let Some((side, share)) = &self.share else { return length_formula(&self.text, self.value) };
        match number_text(*share).as_str() {
            "0" => length(0.0),
            "1" => length_formula(side, self.value),
            by => length_formula(&format!("{side}*{by}"), self.value),
        }
    }

    /// The length as a cell that only the group's own formulas may write.
    fn guarded(&self) -> Cell {
        length_formula(&format!("GUARD({})", self.text), self.value)
    }
}

// ---- the frame a design is drawn in ------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A point of a design: how far along the heading's side, and how far from it.
type P = (E, E);

/// The box a design is drawn in, the side its heading is on and the length of a unit in drawing units.
pub(crate) struct Frame {
    side: Side,
    width: E,
    height: E,
    unit: f64,
}

impl Frame {
    /// The box whose width and height the formulas name `width` and `height`, with the values `size`.
    fn new(side: Side, (width, height): (&str, &str), size: (f64, f64), unit: f64) -> Frame {
        Frame { side, width: E::name(width, size.0), height: E::name(height, size.1), unit }
    }

    /// The length along the heading's side.
    fn along(&self) -> &E {
        if self.side.is_vertical() { &self.height } else { &self.width }
    }

    /// The length from the heading's side to the far one.
    fn depth(&self) -> &E {
        if self.side.is_vertical() { &self.width } else { &self.height }
    }

    /// `n` units, shrinking in a box whose shorter side is under the nominal one.
    fn units(&self, n: f64) -> E {
        let short = self.width.min(&self.height);
        E::number(n * self.unit).min(&short.times(n / SHORT_SIDE))
    }

    /// A share of the length along and a number of units past it (before it, for a number below 0).
    fn a(&self, share: f64, units: f64) -> E {
        self.past(self.along().times(share), units)
    }

    /// A share of the depth and a number of units past it.
    fn d(&self, share: f64, units: f64) -> E {
        self.past(self.depth().times(share), units)
    }

    fn past(&self, base: E, units: f64) -> E {
        if units > 0.0 {
            base.plus(&self.units(units))
        } else if units < 0.0 {
            base.minus(&self.units(-units))
        } else {
            base
        }
    }

    /// The point `(along, depth)` in the box's own axes.
    fn point(&self, (a, d): &P) -> (E, E) {
        match self.side {
            Side::Top => (a.clone(), self.height.minus(d)),
            Side::Right => (self.width.minus(d), self.height.minus(a)),
            Side::Bottom => (self.width.minus(a), d.clone()),
            Side::Left => (d.clone(), a.clone()),
        }
    }

    /// The box `(left, bottom, right, top)` of a region given along and in depth.
    fn region(&self, region: &Region) -> (E, E, E, E) {
        let [a0, a1, d0, d1] = region;
        match self.side {
            Side::Top => (a0.clone(), self.height.minus(d1), a1.clone(), self.height.minus(d0)),
            Side::Right => (self.width.minus(d1), self.height.minus(a1), self.width.minus(d0), self.height.minus(a0)),
            Side::Bottom => (self.width.minus(a1), d0.clone(), self.width.minus(a0), d1.clone()),
            Side::Left => (d0.clone(), a0.clone(), d1.clone(), a1.clone()),
        }
    }
}

// ---- paths -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A step of a path.
pub(crate) enum Step {
    Move(P),
    Line(P),
    /// A circular arc through `via` to `to`.
    Arc {
        via: P,
        to: P,
    },
    Circle {
        centre: P,
        radius: E,
    },
}

/// A region of a design: from along `0` to along `1`, and from depth `2` to depth `3`.
type Region = [E; 4];

/// One part of a design: the fill and the line it wears, and its paths (a `Geometry` section each).
pub(crate) struct Piece {
    part: &'static str,
    fill: Option<Ink>,
    /// The ink of the line and its width in units.
    line: Option<(Ink, f64)>,
    paths: Vec<Vec<Step>>,
}

/// What a recipe draws: its parts from the back, and the heading's region.
pub(crate) struct Drawing {
    pieces: Vec<Piece>,
    title: Region,
}

fn filled(part: &'static str, ink: Ink, paths: Vec<Vec<Step>>) -> Piece {
    Piece { part, fill: Some(ink), line: None, paths }
}

fn lined(part: &'static str, ink: Ink, units: f64, paths: Vec<Vec<Step>>) -> Piece {
    Piece { part, fill: None, line: Some((ink, units)), paths }
}

fn both(part: &'static str, fill: Ink, ink: Ink, units: f64, paths: Vec<Vec<Step>>) -> Piece {
    Piece { part, fill: Some(fill), line: Some((ink, units)), paths }
}

/// A straight line from `from` to `to`.
fn segment(from: P, to: P) -> Vec<Step> {
    vec![Step::Move(from), Step::Line(to)]
}

/// A closed path through `points`.
fn polygon(points: &[P]) -> Vec<Step> {
    let mut steps = Vec::with_capacity(points.len() + 1);
    for (n, p) in points.iter().chain(points.first()).enumerate() {
        steps.push(if n == 0 { Step::Move(p.clone()) } else { Step::Line(p.clone()) });
    }
    steps
}

/// A rectangle of a region.
fn rect(a0: &E, a1: &E, d0: &E, d1: &E) -> Vec<Step> {
    polygon(&[(a0.clone(), d0.clone()), (a1.clone(), d0.clone()), (a1.clone(), d1.clone()), (a0.clone(), d1.clone())])
}

/// A rectangle with the corners at (`a0`, `d0`), (`a1`, `d0`), (`a1`, `d1`) and (`a0`, `d1`) rounded by `radii` (a quarter circle each; a corner with none is square).
fn rounded(a0: &E, a1: &E, d0: &E, d1: &E, radii: [Option<&E>; 4]) -> Vec<Step> {
    let none = E::zero();
    let [r0, r1, r2, r3] = radii.map(|r| r.cloned().unwrap_or_else(|| none.clone()));
    // The middle of a quarter arc whose centre is (`a`, `d`), towards (`sa`, `sd`).
    let via = |a: E, d: E, r: &E, sa: f64, sd: f64| (a.plus(&r.times(sa * EIGHTH)), d.plus(&r.times(sd * EIGHTH)));
    let mut steps = vec![Step::Move((a0.plus(&r0), d0.clone()))];
    steps.push(Step::Line((a1.minus(&r1), d0.clone())));
    if radii[1].is_some() {
        let (ca, cd) = (a1.minus(&r1), d0.plus(&r1));
        steps.push(Step::Arc { via: via(ca, cd, &r1, 1.0, -1.0), to: (a1.clone(), d0.plus(&r1)) });
    }
    steps.push(Step::Line((a1.clone(), d1.minus(&r2))));
    if radii[2].is_some() {
        let (ca, cd) = (a1.minus(&r2), d1.minus(&r2));
        steps.push(Step::Arc { via: via(ca, cd, &r2, 1.0, 1.0), to: (a1.minus(&r2), d1.clone()) });
    }
    steps.push(Step::Line((a0.plus(&r3), d1.clone())));
    if radii[3].is_some() {
        let (ca, cd) = (a0.plus(&r3), d1.minus(&r3));
        steps.push(Step::Arc { via: via(ca, cd, &r3, -1.0, 1.0), to: (a0.clone(), d1.minus(&r3)) });
    }
    steps.push(Step::Line((a0.clone(), d0.plus(&r0))));
    if radii[0].is_some() {
        let (ca, cd) = (a0.plus(&r0), d0.plus(&r0));
        steps.push(Step::Arc { via: via(ca, cd, &r0, -1.0, -1.0), to: (a0.plus(&r0), d0.clone()) });
    }
    steps
}

/// How far in from the side of a box a line at depth `d` ends where the corner of radius `r` curves above it: 0 once the line is below the curve.
fn inset(r: &E, d: &E) -> E {
    let up = r.minus(&r.min(d));
    r.minus(&r.times_each(r).minus(&up.times_each(&up)).at_least_zero().root())
}

// ---- the recipes -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

fn marsh_header(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.18, 0.0);
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            filled("header", Ink::Teal, vec![rect(&z, &a, &z, &h)]),
            lined("divider", Ink::Black, 2.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            lined("outline", Ink::Black, 2.0, vec![rect(&z, &a, &z, &d)]),
        ],
        title: [z.clone(), a, z, h],
    }
}

fn folio_tab(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, t) = (f.d(0.2, 0.0), f.a(0.32, 0.0));
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &h, &d)]),
            lined("outline", Ink::Teal, 2.0, vec![rect(&z, &a, &h, &d)]),
            both("tab", Ink::Teal, Ink::Black, 1.0, vec![rect(&z, &t, &z, &h)]),
        ],
        title: [z.clone(), t, z, h],
    }
}

fn quarry_lane(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.2, 0.0);
    let rules = [1.0 / 3.0, 2.0 / 3.0].map(|k| segment((f.a(k, 0.0), z.clone()), (f.a(k, 0.0), d.clone())));
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            filled("column", Ink::Mist, vec![rect(&z, &a, &z, &h)]),
            lined("divider", Ink::Black, 1.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            lined("rules", Ink::Black, 1.0, rules.into()),
            lined("outline", Ink::Black, 2.0, vec![rect(&z, &a, &z, &d)]),
        ],
        title: [z.clone(), a, z, h],
    }
}

fn reed_sleeve(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, r) = (f.d(0.12, 0.0), f.units(14.0));
    // The corners on the far side from the strip are rounded.
    let frame = || rounded(&z, &a, &z, &d, [None, None, Some(&r), Some(&r)]);
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![frame()]),
            filled("strip", Ink::Teal, vec![rect(&z, &a, &z, &h)]),
            lined("divider", Ink::Black, 1.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            lined("outline", Ink::Black, 2.0, vec![frame()]),
        ],
        title: [z.clone(), a.clone(), z.clone(), h],
    }
}

fn lacuna_rim(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, r) = (f.d(0.2, 0.0), f.units(30.0));
    let pill = || rounded(&z, &a, &z, &d, [Some(&r), Some(&r), Some(&r), Some(&r)]);
    let end = inset(&r, &h);
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![pill()]),
            lined("divider", Ink::Black, 1.0, vec![segment((end.clone(), h.clone()), (a.minus(&end), h.clone()))]),
            lined("outline", Ink::Teal, 2.0, vec![pill()]),
        ],
        title: [f.a(0.0, 18.0), f.a(1.0, -18.0), z.clone(), h],
    }
}

fn sail_canopy(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.2, 0.0);
    let (near, far) = (f.a(0.0, 16.0), f.a(1.0, -16.0));
    Drawing {
        pieces: vec![
            both("body", Ink::Paper, Ink::Black, 2.0, vec![rect(&z, &a, &h, &d)]),
            both(
                "band",
                Ink::Rust,
                Ink::Black,
                2.0,
                vec![polygon(&[(near.clone(), z.clone()), (far.clone(), z.clone()), (a.clone(), h.clone()), (z.clone(), h.clone())])],
            ),
        ],
        title: [near, far, z, h],
    }
}

fn pier_posts(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.2, 0.0);
    let (near, far) = (f.a(0.0, 5.0), f.a(1.0, -5.0));
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            filled("header", Ink::Mist, vec![rect(&near, &far, &z, &h)]),
            lined("divider", Ink::Black, 1.0, vec![segment((near.clone(), h.clone()), (far.clone(), h.clone()))]),
            lined(
                "rails",
                Ink::Black,
                1.0,
                vec![segment((near.clone(), z.clone()), (far.clone(), z.clone())), segment((near.clone(), d.clone()), (far.clone(), d.clone()))],
            ),
            filled("posts", Ink::Teal, vec![rect(&z, &near, &z, &d), rect(&far, &a, &z, &d)]),
        ],
        title: [near, far, z, h],
    }
}

fn dune_pocket(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, tab) = (f.d(0.2, 0.0), f.a(0.42, 0.0));
    let clip = f.units(24.0);
    let body = || {
        polygon(&[(z.clone(), h.clone()), (a.clone(), h.clone()), (a.clone(), d.minus(&clip)), (a.minus(&clip), d.clone()), (z.clone(), d.clone())])
    };
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![body()]),
            lined("outline", Ink::Black, 2.0, vec![body()]),
            both("tab", Ink::Mist, Ink::Black, 1.0, vec![rect(&z, &tab, &z, &h)]),
        ],
        title: [z.clone(), tab, z.clone(), h.clone()],
    }
}

fn sounding_bay(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.25, 0.0);
    let partitions = [1.0 / 3.0, 2.0 / 3.0].map(|k| segment((f.a(k, 0.0), h.clone()), (f.a(k, 0.0), d.clone())));
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            filled("header", Ink::Mist, vec![rect(&z, &a, &z, &h)]),
            lined("divider", Ink::Black, 1.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            lined("partitions", Ink::Teal, 1.0, partitions.into()),
            lined("outline", Ink::Black, 2.0, vec![rect(&z, &a, &z, &d)]),
        ],
        title: [z.clone(), a, z, h],
    }
}

fn elm_ledger(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.2, 0.0);
    // Three ticks 5 units wide, 13 apart, from a fifth to four fifths of the way down the heading.
    let ticks = [8.0, 21.0, 34.0].map(|x| rect(&f.units(x), &f.units(x + 5.0), &f.d(0.04, 0.0), &f.d(0.16, 0.0)));
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            lined("divider", Ink::Teal, 1.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            filled("ticks", Ink::Rust, ticks.into()),
            lined("outline", Ink::Black, 2.0, vec![rect(&z, &a, &z, &d)]),
        ],
        title: [f.units(44.0), a, z, h],
    }
}

fn harbor_hinge(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let h = f.d(0.12, 0.0);
    let radius = f.units(6.0).min(&h.times(0.3));
    // The rivets stand near the ends of the stripe, so that a title has the stripe between them.
    let rivets = [0.88, 0.12].map(|k| vec![Step::Circle { centre: (f.a(k, 0.0), h.times(0.5)), radius: radius.clone() }]);
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![rect(&z, &a, &z, &d)]),
            filled("stripe", Ink::Teal, vec![rect(&z, &a, &z, &h)]),
            lined("divider", Ink::Black, 1.0, vec![segment((z.clone(), h.clone()), (a.clone(), h.clone()))]),
            lined("outline", Ink::Black, 2.0, vec![rect(&z, &a, &z, &d)]),
            both("rivets", Ink::Paper, Ink::Black, 2.0, rivets.into()),
        ],
        title: [f.a(0.2, 0.0), f.a(0.8, 0.0), z, h],
    }
}

fn tern_nest(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, step, r) = (f.d(0.2, 0.0), f.units(5.0), f.units(10.0));
    let (near, far, top, bottom) = (step.clone(), a.minus(&step), step.clone(), d.minus(&step));
    let all = [Some(&r), Some(&r), Some(&r), Some(&r)];
    Drawing {
        pieces: vec![
            both("outer", Ink::Paper, Ink::Mist, 3.0, vec![rounded(&z, &a, &z, &d, all)]),
            lined("inner", Ink::Teal, 1.5, vec![rounded(&near, &far, &top, &bottom, all)]),
            lined("divider", Ink::Teal, 1.0, vec![segment((near.clone(), h.clone()), (far.clone(), h.clone()))]),
        ],
        title: [near, far, top, h],
    }
}

fn coil_frame(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, small, large, inner) = (f.d(0.2, 0.0), f.units(17.0), f.units(36.0), f.units(30.0));
    // The corner at the end of the heading is the large one.
    let frame = || rounded(&z, &a, &z, &d, [Some(&small), Some(&large), Some(&small), Some(&small)]);
    let (near, far) = (inset(&small, &h), inset(&large, &h));
    // The inner arc is concentric with the large corner: the same centre, a smaller radius.
    let (ca, cd) = (a.minus(&large), large.clone());
    let arc = vec![
        Step::Move((ca.clone(), cd.minus(&inner))),
        Step::Arc { via: (ca.plus(&inner.times(EIGHTH)), cd.minus(&inner.times(EIGHTH))), to: (ca.plus(&inner), cd.clone()) },
    ];
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![frame()]),
            lined("divider", Ink::Teal, 1.0, vec![segment((near, h.clone()), (a.minus(&far), h.clone()))]),
            lined("arc", Ink::Teal, 2.0, vec![arc]),
            lined("outline", Ink::Black, 2.0, vec![frame()]),
        ],
        title: [z.clone(), a.minus(&large), z, h],
    }
}

fn silt_terrace(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let (h, middle) = (f.d(0.2, 0.0), f.a(0.5, 0.0));
    let stepped = || {
        polygon(&[
            (z.clone(), h.clone()),
            (middle.clone(), h.clone()),
            (middle.clone(), z.clone()),
            (a.clone(), z.clone()),
            (a.clone(), d.clone()),
            (z.clone(), d.clone()),
        ])
    };
    Drawing {
        pieces: vec![
            filled("body", Ink::Paper, vec![stepped()]),
            filled("bay", Ink::Teal, vec![rect(&middle, &a, &z, &h)]),
            lined("outline", Ink::Black, 2.0, vec![stepped()]),
        ],
        title: [middle.clone(), a.clone(), z.clone(), h.clone()],
    }
}

fn polder_rail(f: &Frame) -> Drawing {
    let (z, a, d) = (E::zero(), f.along().clone(), f.depth().clone());
    let cap = f.units(9.0);
    let (first, last) = (cap.clone(), d.minus(&cap));
    let h = cap.plus(&f.d(0.2, 0.0));
    let rails = [first.clone(), last.clone()].map(|at| segment((z.clone(), at.clone()), (a.clone(), at)));
    let long = cap.times(2.0);
    let caps = vec![
        segment((z.clone(), z.clone()), (z.clone(), long.clone())),
        segment((a.clone(), z.clone()), (a.clone(), long.clone())),
        segment((z.clone(), d.minus(&long)), (z.clone(), d.clone())),
        segment((a.clone(), d.minus(&long)), (a.clone(), d.clone())),
    ];
    Drawing {
        pieces: vec![
            filled("mist", Ink::Mist, vec![rect(&z, &a, &first, &last)]),
            lined("rails", Ink::Teal, 2.0, rails.into()),
            lined("endcaps", Ink::Teal, 2.0, caps),
        ],
        title: [z.clone(), a, first, h],
    }
}

// ---- the shapes ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// What the members of a design container are made from.
#[derive(Clone, Copy)]
pub(crate) struct Parts<'a> {
    pub design: &'static Design,
    /// The container's `ID`.
    pub group: u32,
    /// The side the heading is on.
    pub side: Side,
    /// The container's width and height, in drawing units.
    pub size: (f64, f64),
    /// Drawing units to a paper inch.
    pub scale: f64,
    /// The `ID` of each member, in the order [`part_names`] lists them.
    pub ids: &'a [u32],
}

/// The parts of a design from the back, the title last: the order its members are in the group. (The parts are the same for every side and size.)
pub(crate) fn part_names(design: &Design) -> Vec<&'static str> {
    let frame = Frame::new(design.side, ("Width", "Height"), (NOMINAL.0 * UNIT_INCHES, NOMINAL.1 * UNIT_INCHES), UNIT_INCHES);
    let mut names: Vec<&'static str> = (design.draw)(&frame).pieces.iter().map(|p| p.part).collect();
    names.push(TITLE_PART);
    names
}

/// A cell that holds an ink: the colour itself and no formula, since a saved `.odg` opened again can write a change of a text whose cells hold no formula, and keeps no formula of a style.
pub(crate) fn ink_cell(ink: Ink) -> Cell {
    Cell::constant(Value::from_text(&ink_hex(ink)))
}

/// An ink as `#rrggbb`.
pub(crate) fn ink_hex(ink: Ink) -> String {
    let (r, g, b) = ink.rgb();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The `Geometry` section of one path in the frame `f`.
fn section(ix: u32, f: &Frame, steps: &[Step]) -> Section {
    let mut section = flagged_section(ix, true);
    for (n, step) in steps.iter().enumerate() {
        let ix = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let made = match step {
            Step::Move(p) | Step::Line(p) => {
                let kind = if matches!(step, Step::Move(_)) { "MoveTo" } else { "LineTo" };
                let (x, y) = f.point(p);
                row(ix, Some(kind), vec![("X", x.cell()), ("Y", y.cell())])
            }
            Step::Arc { via, to } => {
                let ((x, y), (a, b)) = (f.point(to), f.point(via));
                row(
                    ix,
                    Some("EllipticalArcTo"),
                    vec![("X", x.cell()), ("Y", y.cell()), ("A", a.cell()), ("B", b.cell()), ("C", plain(0.0)), ("D", plain(1.0))],
                )
            }
            Step::Circle { centre, radius } => {
                let (x, y) = f.point(centre);
                let cells = vec![
                    ("X", x.cell()),
                    ("Y", y.cell()),
                    ("A", x.plus(radius).cell()),
                    ("B", y.cell()),
                    ("C", x.cell()),
                    ("D", y.plus(radius).cell()),
                ];
                row(ix, Some("Ellipse"), cells)
            }
        };
        section.append_row(made);
    }
    section
}

/// A `User` section with one row, the part a member is.
fn part_section(part: &str) -> Section {
    let mut user = Section::new("User", None);
    let value = Cell::with_formula(&format!("\"{part}\""), Some(Value::from_text(part))).with_unit("STR");
    let cells = std::iter::once((CellName::new("Value"), value)).collect();
    user.append_row(Arc::new(Row { name: Some(Arc::from(PART_ROW)), cells, ..Row::default() }));
    user
}

/// The cells every member has, with the box `(left, bottom, right, top)` of it in the group's own frame, written as formulas of the group.
fn posed(id: u32, (left, bottom, right, top): (E, E, E, E)) -> Shape {
    let (width, height) = (right.minus(&left), top.minus(&bottom));
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", left.plus(&width.times(0.5)).guarded());
    put(cells, "PinY", bottom.plus(&height.times(0.5)).guarded());
    put(cells, "Width", width.guarded());
    put(cells, "Height", height.guarded());
    put(cells, "LocPinX", length_formula("GUARD(Width*0.5)", width.value * 0.5));
    put(cells, "LocPinY", length_formula("GUARD(Height*0.5)", height.value * 0.5));
    // What a theme would answer and would show: no rounding, shadow, gradient, line cap, arrowhead or see-through of a theme's; the design says what each corner and line end is.
    for flat in [
        "Angle",
        "FlipX",
        "FlipY",
        "ResizeMode",
        "Rounding",
        "ShdwPattern",
        "FillGradientEnabled",
        "LineCap",
        "BeginArrow",
        "EndArrow",
        "LineColorTrans",
        "FillForegndTrans",
    ] {
        put(cells, flat, plain(0.0));
    }
    for none in ["FillPattern", "LinePattern"] {
        put(cells, none, plain(0.0));
    }
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// A size as the cells hold it ([`number_text`]), so that the values a design draws from a size are those it draws from the size its container stores.
fn stored(n: f64) -> f64 {
    number_text(n).parse().unwrap_or(n)
}

/// The members of a design container, the title last, with no words (`draw::container` gives the title member the container's). An id the list lacks is 0, which a caller never gives.
pub(crate) fn members(parts: &Parts<'_>) -> Vec<Shape> {
    let design = parts.design;
    let g = parts.group;
    let unit = parts.scale * UNIT_INCHES;
    let (group_w, group_h) = (format!("Sheet.{g}!Width"), format!("Sheet.{g}!Height"));
    let size = (stored(parts.size.0), stored(parts.size.1));
    // The paths are written in each member's own box, which is the group's; the title's region is written in the group's names.
    let own = Frame::new(parts.side, ("Width", "Height"), size, unit);
    let grouped = Frame::new(parts.side, (&group_w, &group_h), size, unit);
    let drawing = (design.draw)(&own);
    let id = |n: usize| parts.ids.get(n).copied().unwrap_or(0);
    let whole = || (E::zero(), E::zero(), grouped.width.clone(), grouped.height.clone());
    let mut out: Vec<Shape> = Vec::with_capacity(drawing.pieces.len() + 1);
    for (n, piece) in drawing.pieces.iter().enumerate() {
        let mut shape = posed(id(n), whole());
        let sheet = Arc::make_mut(&mut shape.sheet);
        if let Some(ink) = piece.fill {
            put(&mut sheet.cells, "FillPattern", plain(1.0));
            put(&mut sheet.cells, "FillForegnd", ink_cell(ink));
        }
        if let Some((ink, units)) = piece.line {
            put(&mut sheet.cells, "LinePattern", plain(1.0));
            put(&mut sheet.cells, "LineColor", ink_cell(ink));
            put(&mut sheet.cells, "LineWeight", length(units * UNIT_INCHES).with_unit("PT"));
        }
        for (ix, path) in piece.paths.iter().enumerate() {
            sheet.push_section(Arc::new(section(u32::try_from(ix).unwrap_or(u32::MAX), &own, path)));
        }
        sheet.push_section(Arc::new(part_section(piece.part)));
        out.push(shape);
    }
    // The title: the heading's region as a member of its own, with no fill and no line.
    let region = (design.draw)(&grouped).title;
    let mut title = posed(id(drawing.pieces.len()), grouped.region(&region));
    let sheet = Arc::make_mut(&mut title.sheet);
    let size = {
        let (left, bottom, right, top) = own.region(&drawing.title);
        (right.value - left.value, top.value - bottom.value)
    };
    title_cells(sheet, design, parts.side, size);
    let member = Frame::new(Side::Top, ("Width", "Height"), size, unit);
    let (z, w, h) = (E::zero(), member.width.clone(), member.height.clone());
    sheet.push_section(Arc::new(section(0, &member, &rect(&z, &w, &z, &h))));
    sheet.push_section(Arc::new(part_section(TITLE_PART)));
    out.push(title);
    out
}

/// The text cells of the title member: bold words in the design's ink, its alignment and margins, and for a heading down a side a text block turned a quarter in the member's box.
fn title_cells(sheet: &mut Sheet, design: &Design, side: Side, (width, height): (f64, f64)) {
    let cells = &mut sheet.cells;
    put(cells, "VerticalAlign", plain(1.0));
    for edge in ["LeftMargin", "RightMargin"] {
        put(cells, edge, length(design.padding * UNIT_INCHES).with_unit("PT"));
    }
    for edge in ["TopMargin", "BottomMargin"] {
        put(cells, edge, length(0.0).with_unit("PT"));
    }
    if side.is_vertical() {
        let turn = if side == Side::Left { 90.0 } else { -90.0 };
        put(cells, "TxtPinX", length_formula("Width*0.5", width * 0.5));
        put(cells, "TxtPinY", length_formula("Height*0.5", height * 0.5));
        put(cells, "TxtWidth", length_formula("Height*1", height));
        put(cells, "TxtHeight", length_formula("Width*1", width));
        put(cells, "TxtLocPinX", length_formula("TxtWidth*0.5", height * 0.5));
        put(cells, "TxtLocPinY", length_formula("TxtHeight*0.5", width * 0.5));
        put(cells, "TxtAngle", plain(f64::to_radians(turn)));
    }
    let mut character = Section::new("Character", None);
    // Bold: bit 1 of `Style`.
    character.append_row(row(0, None, vec![("Style", plain(1.0)), ("Color", ink_cell(design.ink))]));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(design.align)))]));
    sheet.push_section(Arc::new(character));
    sheet.push_section(Arc::new(paragraph));
}

/// The container shape of a design: the group with its role, settings, ties-free sheet and the four connection points; its members are [`members`].
pub(crate) fn group_sheet(design: &Design, side: Side, (width, height): (f64, f64), centre: (f64, f64), margin: f64, resize: u8) -> Sheet {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(centre.0));
    put(cells, "PinY", length(centre.1));
    put(cells, "Width", length(width));
    put(cells, "Height", length(height));
    put(cells, "LocPinX", length_formula("Width*0.5", width * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", height * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    group_cells(cells);
    sheet.push_section(Arc::new(user_rows_of(design.id, side, margin, resize, false)));
    sheet.push_section(Arc::new(super::sides(width, height)));
    sheet
}

/// What makes the group's own behaviour: a click picks it before its members, and typing goes to its title member.
pub(crate) fn group_cells(cells: &mut std::collections::BTreeMap<CellName, Cell>) {
    put(cells, "SelectMode", plain(1.0));
    put(cells, "IsTextEditTarget", plain(0.0));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_table_holds_fifteen_designs_with_distinct_ids_and_names_in_board_order() {
        let mut ids: Vec<&str> = DESIGNS.iter().map(|d| d.id).collect();
        let mut names: Vec<&str> = DESIGNS.iter().map(|d| d.name).collect();
        ids.sort_unstable();
        ids.dedup();
        names.sort_unstable();
        names.dedup();
        assert_eq!((ids.len(), names.len()), (15, 15));
        let places: Vec<(&str, u8, u8)> = DESIGNS.iter().map(|d| (d.board, d.row, d.column)).collect();
        let mut sorted = places.clone();
        sorted.sort_unstable();
        assert_eq!(places, sorted, "board order");
        for d in &DESIGNS {
            assert!(find(d.id).is_some_and(|f| f.name == d.name));
            assert!(d.band.0 > 0.0 && d.band.0 < 0.5, "{}", d.id);
        }
    }

    #[test]
    fn every_design_has_the_same_parts_for_every_side_and_size_and_the_title_last() {
        for d in &DESIGNS {
            let names = part_names(d);
            assert_eq!(names.last(), Some(&TITLE_PART), "{}", d.id);
            assert!(names.len() <= crate::draw::container::MAX_DESIGN_MEMBERS, "{}", d.id);
            let mut unique = names.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), names.len(), "{}: each part once", d.id);
            for side in Side::AROUND {
                for size in [(0.2, 0.1), (3.0, 2.0), (30.0, 1.0)] {
                    let ids: Vec<u32> = (2..2 + names.len() as u32).collect();
                    let made = members(&Parts { design: d, group: 1, side, size, scale: 1.0, ids: &ids });
                    assert_eq!(made.len(), names.len(), "{}", d.id);
                    for shape in &made {
                        for s in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
                            for r in &s.rows {
                                for (name, cell) in r.cells.iter() {
                                    let value = cell.value.as_ref().and_then(Value::number);
                                    assert!(value.is_some_and(f64::is_finite), "{} {side:?} {size:?} {name}: {:?}", d.id, cell.formula.text());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_formulas_of_every_design_parse() {
        for d in &DESIGNS {
            for side in Side::AROUND {
                let ids: Vec<u32> = (2..12).collect();
                for shape in members(&Parts { design: d, group: 1, side, size: (3.0, 2.0), scale: 1.0, ids: &ids }) {
                    let cells = shape.sheet.cells.values();
                    let rows = shape.sheet.sections.iter().flat_map(|s| s.rows.iter()).flat_map(|r| r.cells.values());
                    for cell in cells.chain(rows) {
                        let Some(text) = cell.formula.text() else { continue };
                        if let Err(e) = diacraft_formula::parse(text).ast {
                            panic!("{} {side:?}: `{text}`: {e:?}", d.id);
                        }
                    }
                }
            }
        }
    }
}
