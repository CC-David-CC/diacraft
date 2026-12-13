//! **The drawing words of the wireframe family**: DiaCraft's own neutral wireframe style (greys, one line weight), parts of a group placed by shares of the group's box or by
//! fixed lengths from its edges, labels, and small glyphs drawn in code. Nothing here is a picture of another program's controls or icons.
//!
//! * Our rule, each spec's M9: a part that stretches with the control (a field, a track, a bar) is placed by shares of the group's box; a part of a fixed size (an icon, a knob, an
//!   arrow button) keeps its size in millimetres and its distance from the nearer edge, so a resize stretches the field and leaves the icons as they are. Every fixed length follows the
//!   page's drop scale.
//! * Our rule, of the docs: the toolbar icons and the glyphs inside controls (a close cross, a magnifier, a calendar, a clock, a play mark, a star, a person) are
//!   simple figures of lines, rectangles and circles drawn in code; the adopted icon set's files are not used here.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use diacraft_doc::{Cell, CellAddr, RowKey, Sheet};

use super::look::{FieldPart, Wf, plain, put, text};
use crate::stencil::MASTER_SHAPE_ID;
pub(in crate::stencil) use crate::stencil::family_general::figure::Member;
use crate::stencil::family_general::figure::{E, Path, Pen, Seg, f, h, mm, mm_member, w};
use crate::stencil::maths::SameMaths;
use crate::stencil::number_text;

/// The line of the wireframe style: a mid grey.
pub(in crate::stencil) const LINE: &str = "RGB(128,132,142)";
/// The paper of a control: white.
pub(in crate::stencil) const PAPER: &str = "RGB(255,255,255)";
/// A light tint for bars, tracks and headers.
pub(in crate::stencil) const SHADE: &str = "RGB(232,234,238)";
/// A darker tint for a selected part, a thumb or a knob.
pub(in crate::stencil) const DARK: &str = "RGB(112,118,132)";
/// The text of the wireframe style: a dark grey.
pub(in crate::stencil) const INK: &str = "RGB(64,68,78)";
/// A muted text: a placeholder, a hint.
pub(in crate::stencil) const MUTED: &str = "RGB(150,154,164)";
/// DiaCraft's link colour.
pub(in crate::stencil) const LINK: &str = "RGB(0,102,204)";
/// The tint of a note.
pub(in crate::stencil) const NOTE: &str = "RGB(255,244,186)";

/// The group's own cell `name`, as a member's formula reads it.
pub(in crate::stencil) fn g(name: &str) -> String {
    format!("Sheet.{MASTER_SHAPE_ID}!{name}")
}

/// A fixed length of `mm` millimetres inside a member, which follows the group's drop scale.
fn mmg(mm: f64) -> String {
    if mm == 0.0 { "0".to_owned() } else { mm_member(mm) }
}

/// Where a part lies along one side of the group's box.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum Span {
    /// From share `a` to share `b` of the side.
    S(f64, f64),
    /// A fixed length `l` (mm) whose near edge stands `o` (mm) from the start of the side.
    Start(f64, f64),
    /// A fixed length `l` (mm) whose far edge stands `o` (mm) from the end of the side.
    End(f64, f64),
    /// From `a` (mm) after the start to `b` (mm) before the end.
    In(f64, f64),
    /// A fixed length `l` (mm) about share `c` of the side.
    At(f64, f64),
}

/// The pin and the length of a span along the group's side `side` (`Width` or `Height`), as formulas.
fn span(s: Span, side: &str) -> (String, String) {
    let n = number_text;
    let g = g(side);
    match s {
        Span::S(a, b) => (format!("{g}*{}", n((a + b) / 2.0)), format!("{g}*{}", n(b - a))),
        Span::Start(o, l) => (mmg(o + l / 2.0), mmg(l)),
        Span::End(o, l) => (format!("{g}-{}", mmg(o + l / 2.0)), mmg(l)),
        Span::In(a, b) => {
            let shift = (a - b) / 2.0;
            let pin = if shift == 0.0 {
                format!("{g}*0.5")
            } else if shift > 0.0 {
                format!("{g}*0.5+{}", mmg(shift))
            } else {
                format!("{g}*0.5-{}", mmg(-shift))
            };
            (pin, format!("MAX({g}-{},0)", mmg(a + b)))
        }
        Span::At(c, l) => (format!("{g}*{}", n(c)), mmg(l)),
    }
}

/// The frame of a part: its pin and its size, as formulas of the group.
pub(in crate::stencil) fn frame(x: Span, y: Span) -> [String; 4] {
    let (px, wx) = span(x, "Width");
    let (py, hy) = span(y, "Height");
    [px, py, wx, hy]
}

/// The group's whole box.
pub(in crate::stencil) const WHOLE: (Span, Span) = (Span::S(0.0, 1.0), Span::S(0.0, 1.0));

/// A part of the group in the box `at` that draws `paths` in shares of its own box, in the wireframe's line and paper.
pub(in crate::stencil) fn part(name: &'static str, at: (Span, Span), paths: Vec<Path>) -> Member {
    let member = Member { frame: Some(frame(at.0, at.1)), ..Member::new(name, paths) };
    member
        .cell("LineColor", Cell::with_formula(LINE, None))
        .cell("FillForegnd", Cell::with_formula(PAPER, None))
        .cell("LineWeight", points_cell(0.75))
}

/// A part of the group that holds `words` in `points`, with no line and no fill (an unpainted box, which the `.odg` writer writes as no rectangle).
pub(in crate::stencil) fn label(name: &'static str, at: (Span, Span), words: &'static str, points: f64) -> Member {
    let mut member = part(name, at, vec![rect(0.0, 0.0, 1.0, 1.0).open().unlined()]);
    member.text = Some(words);
    member.text_height = Some(points / 72.0);
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        member = member.cell(margin, points_cell(1.5));
    }
    member
}

/// A part's fill of a colour of its own.
pub(in crate::stencil) fn fill(member: Member, colour: &str) -> Member {
    member.cell("FillForegnd", Cell::with_formula(colour, None)).cell("FillPattern", plain(1.0))
}

/// A part's fill that follows a formula (a selected part darker).
pub(in crate::stencil) fn fill_when(member: Member, formula: &str) -> Member {
    member.cell("FillForegnd", Cell::with_formula(formula, None)).cell("FillPattern", plain(1.0))
}

/// A part with no line.
pub(in crate::stencil) fn noline(member: Member) -> Member {
    member.cell("LinePattern", plain(0.0))
}

/// A part drawn in a light line, a place to fill (an icon's place): a solid line of the muted colour, whose dashes would crowd a small part at a large drawing scale.
pub(in crate::stencil) fn dashed(member: Member) -> Member {
    member.cell("LineColor", Cell::with_formula(MUTED, None))
}

/// A part hidden, drawing and words, while `formula` (of the group) is true.
pub(in crate::stencil) fn hide(mut member: Member, formula: &str) -> Member {
    for path in &mut member.paths {
        path.hidden = Some(match &path.hidden {
            Some(own) => format!("OR({own},{formula})"),
            None => formula.to_owned(),
        });
    }
    member.cell("HideText", Cell::with_formula(formula, None).with_unit("BOOL"))
}

/// How a part's words stand and look.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Style {
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub align: u8,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    /// The colour of the words, a formula.
    pub colour: &'static str,
    pub bold: bool,
    pub underline: bool,
}

impl Style {
    pub(in crate::stencil) const TEXT: Style = Style { align: 1, valign: 1, colour: INK, bold: false, underline: false };
    pub(in crate::stencil) const LEFT: Style = Style { align: 0, ..Style::TEXT };
    pub(in crate::stencil) const RIGHT: Style = Style { align: 2, ..Style::TEXT };
    pub(in crate::stencil) const HINT: Style = Style { align: 0, colour: MUTED, ..Style::TEXT };
    pub(in crate::stencil) const BOLD: Style = Style { bold: true, ..Style::TEXT };
    pub(in crate::stencil) const BOLD_LEFT: Style = Style { bold: true, align: 0, ..Style::TEXT };
    pub(in crate::stencil) const LINK: Style = Style { colour: LINK, underline: true, ..Style::TEXT };
    pub(in crate::stencil) const WHITE: Style = Style { colour: PAPER, ..Style::TEXT };
}

/// Writes a style's paragraph and character cells on a sheet.
pub(in crate::stencil) fn style_text(sheet: &mut Sheet, style: Style) {
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(f64::from(style.align)));
    put(sheet, &CellAddr::direct("VerticalAlign"), plain(f64::from(style.valign)));
    put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), Cell::with_formula(style.colour, None));
    let bits = u8::from(style.bold) | (u8::from(style.underline) << 2);
    if bits != 0 {
        put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), plain(f64::from(bits)));
    }
    let _ = text;
}

/// What a drawing function writes: the pen, and the words' styles and fields of the parts it adds.
pub(in crate::stencil) struct Kit {
    pub pen: Pen,
    pub wf: &'static Wf,
    pub styles: Vec<(usize, Style)>,
    pub fields: Vec<(usize, Vec<FieldPart>)>,
    /// The parts whose lines are as far apart as a formula of their own says (`SpLine`).
    pub spacing: Vec<(usize, &'static str)>,
    /// Whether the shape's paragraphs are bulleted.
    pub bullet: bool,
}

impl Kit {
    pub(in crate::stencil) fn new(pen: Pen, wf: &'static Wf) -> Kit {
        Kit { pen, wf, styles: Vec::new(), fields: Vec::new(), spacing: Vec::new(), bullet: false }
    }

    /// A path of the shape's own geometry.
    pub(in crate::stencil) fn path(&mut self, path: Path) {
        self.pen.path(path);
    }

    /// Paths of the shape's own geometry.
    pub(in crate::stencil) fn paths(&mut self, paths: Vec<Path>) {
        for path in paths {
            self.pen.path(path);
        }
    }

    /// Adds a part; its place among the members.
    pub(in crate::stencil) fn add(&mut self, member: Member) -> usize {
        self.pen.member(member);
        self.pen.members.len() - 1
    }

    /// Adds a part that holds words, in `style`.
    pub(in crate::stencil) fn text(&mut self, name: &'static str, at: (Span, Span), words: &'static str, points: f64, style: Style) -> usize {
        let at = self.add(label(name, at, words, points));
        self.styles.push((at, style));
        at
    }

    /// Adds a part that holds words and hides with `hidden` (of the group).
    pub(in crate::stencil) fn text_when(
        &mut self,
        name: &'static str,
        at: (Span, Span),
        words: &'static str,
        points: f64,
        style: Style,
        hidden: &str,
    ) -> usize {
        let at_ix = self.add(hide(label(name, at, words, points), hidden));
        self.styles.push((at_ix, style));
        at_ix
    }

    /// Adds a part whose words are fields: each its formula and what it shows on drop.
    pub(in crate::stencil) fn fields(&mut self, member: Member, parts: Vec<FieldPart>, style: Style) -> usize {
        let at = self.add(member);
        self.styles.push((at, style));
        self.fields.push((at, parts));
        at
    }

    /// A `User` row of the group that holds a formula the parts read.
    pub(in crate::stencil) fn user(&mut self, name: &'static str, formula: impl Into<String>) {
        super::look::user_formula(&mut self.pen, name, formula);
    }

    /// Whether the master holds the `User` row `name` of ours (the menu writes it).
    pub(in crate::stencil) fn has_user(&self, name: &str) -> bool {
        self.wf.look.users.iter().any(|(own, _)| *own == name)
    }

    /// A cell of the group's own.
    pub(in crate::stencil) fn set(&mut self, name: &'static str, formula: &str) {
        self.pen.set(name, Cell::with_formula(formula, None));
    }

    /// The group's fill.
    pub(in crate::stencil) fn fill(&mut self, colour: &str) {
        self.set("FillForegnd", colour);
    }
}

/// A cell of a formula with no value yet (the build works it out).
pub(in crate::stencil) fn cell_formula(formula: &str) -> Cell {
    Cell::with_formula(formula, None)
}

/// Ticks across a line: `count` (a formula) of them spread from `x0` to `x1` (shares), each from `y0` to `y1`, in one open path of up to `most` pieces, those past the count drawn as
/// nothing (a tile reads few `Geometry` sections, so the ticks are one), and all of it hidden while `hidden` is true.
pub(in crate::stencil) fn ticks(count: &str, most: u8, (x0, x1): (f64, f64), (y0, y1): (f64, f64), hidden: &str) -> Path {
    let mut segs = Vec::with_capacity(usize::from(most) * 2);
    for n in 0..most {
        let x = f(format!("Width*({}+{}*{n}/MAX({count}-1,1))", number_text(x0), number_text(x1 - x0)));
        segs.push(Seg::Move(x.clone(), h(y0)));
        segs.push(Seg::Line(x, f(format!("IF({n}<{count},Height*{},Height*{})", number_text(y1), number_text(y0)))));
    }
    Path { segs, fill: false, stroke: true, hidden: Some(hidden.to_owned()) }
}

/// A field of a part's words.
pub(in crate::stencil) fn field(formula: impl Into<String>, shown: impl Into<String>) -> FieldPart {
    FieldPart { formula: formula.into(), shown: shown.into(), line_after: false, format: "@", after: "" }
}

// ---- paths, in shares of the box of the sheet that draws them -------------------------------------------------------------------------------

/// A closed rectangle from `(x0, y0)` to `(x1, y1)`.
pub(in crate::stencil) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    Path::shares(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// A closed polygon.
pub(in crate::stencil) fn poly(points: &[(f64, f64)]) -> Path {
    Path::shares(points)
}

/// An open line.
pub(in crate::stencil) fn line(points: &[(f64, f64)]) -> Path {
    let mut rest = points.iter();
    let Some((x, y)) = rest.next() else { return Path::from(E::N(0.0), E::N(0.0)).open() };
    let mut path = Path::from(w(*x), h(*y));
    for (px, py) in rest {
        path = path.line(w(*px), h(*py));
    }
    path.open()
}

/// The ellipse about `(cx, cy)` with the half axes `rx` and `ry`.
pub(in crate::stencil) fn oval(cx: f64, cy: f64, rx: f64, ry: f64) -> Path {
    Path::ellipse((w(cx), h(cy)), w(rx), h(ry))
}

/// The ellipse that fills the box.
pub(in crate::stencil) fn disc() -> Path {
    Path::full_ellipse()
}

/// A rectangle whose corners are rounded by `r_mm` millimetres (held to half the shorter side), drawn in geometry so that a tile draws it as the page does; `member` says whether the sheet
/// is a part of a group, whose fixed lengths follow the group's drop scale.
pub(in crate::stencil) fn rounded(r_mm: f64, member: bool) -> Path {
    let len = if member { mm_member(r_mm) } else { mm(r_mm) };
    let r = format!("MIN({len},Width*0.5,Height*0.5)");
    let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    let rk = format!("({r})*{}", number_text(k));
    let one = E::N(1.0);
    Path::from(f(r.clone()), E::N(0.0))
        .line(f(format!("Width-{r}")), E::N(0.0))
        .arc((w(1.0), f(r.clone())), (f(format!("Width-{rk}")), f(rk.clone())), one.clone())
        .line(w(1.0), f(format!("Height-{r}")))
        .arc((f(format!("Width-{r}")), h(1.0)), (f(format!("Width-{rk}")), f(format!("Height-{rk}"))), one.clone())
        .line(f(r.clone()), h(1.0))
        .arc((E::N(0.0), f(format!("Height-{r}"))), (f(rk.clone()), f(format!("Height-{rk}"))), one.clone())
        .line(E::N(0.0), f(r.clone()))
        .arc((f(r.clone()), E::N(0.0)), (f(rk.clone()), f(rk)), one)
        .line(f(r), E::N(0.0))
}

/// A pill: a rectangle whose ends are half circles.
pub(in crate::stencil) fn pill() -> Path {
    let r = "MIN(Width,Height)*0.5";
    let one = E::N(1.0);
    Path::from(f(r), E::N(0.0))
        .line(f(format!("Width-{r}")), E::N(0.0))
        .arc((f(format!("Width-{r}")), h(1.0)), (w(1.0), h(0.5)), one.clone())
        .line(f(r), h(1.0))
        .arc((f(r), E::N(0.0)), (E::N(0.0), h(0.5)), one)
        .line(f(r), E::N(0.0))
}

/// A box `(x0, y0)` to `(x1, y1)` in shares, in which a glyph is drawn in its own unit square.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Bx(pub f64, pub f64, pub f64, pub f64);

impl Bx {
    pub(in crate::stencil) const ALL: Bx = Bx(0.0, 0.0, 1.0, 1.0);

    fn p(self, u: f64, v: f64) -> (f64, f64) {
        (self.0 + (self.2 - self.0) * u, self.1 + (self.3 - self.1) * v)
    }

    /// A closed polygon through unit places of the box.
    pub(in crate::stencil) fn poly(self, points: &[(f64, f64)]) -> Path {
        Path::shares(&points.iter().map(|(u, v)| self.p(*u, *v)).collect::<Vec<_>>())
    }

    /// An open line through unit places of the box.
    pub(in crate::stencil) fn line(self, points: &[(f64, f64)]) -> Path {
        line(&points.iter().map(|(u, v)| self.p(*u, *v)).collect::<Vec<_>>())
    }

    /// A rectangle of unit places of the box.
    pub(in crate::stencil) fn rect(self, u0: f64, v0: f64, u1: f64, v1: f64) -> Path {
        self.poly(&[(u0, v0), (u1, v0), (u1, v1), (u0, v1)])
    }

    /// An ellipse about a unit place with unit half axes.
    pub(in crate::stencil) fn oval(self, u: f64, v: f64, ru: f64, rv: f64) -> Path {
        let (x, y) = self.p(u, v);
        oval(x, y, ru * (self.2 - self.0), rv * (self.3 - self.1))
    }

    /// An open arc of the ellipse about `(u, v)` with half axes `(ru, rv)` from the angle `a0` to `a1` (radians), as a line of short pieces.
    pub(in crate::stencil) fn arc(self, (u, v): (f64, f64), (ru, rv): (f64, f64), a0: f64, a1: f64) -> Path {
        let n = 12;
        let points: Vec<(f64, f64)> = (0..=n)
            .map(|k| {
                let a = a0 + (a1 - a0) * f64::from(k) / f64::from(n);
                (u + ru * a.same_cos(), v + rv * a.same_sin())
            })
            .collect();
        self.line(&points)
    }
}

// ---- glyphs, each in the unit square of a box -----------------------------------------------------------------------------------

/// A cross (a close mark).
pub(in crate::stencil) fn cross(b: Bx) -> Vec<Path> {
    vec![b.line(&[(0.2, 0.2), (0.8, 0.8)]), b.line(&[(0.2, 0.8), (0.8, 0.2)])]
}

/// A tick (a check mark).
pub(in crate::stencil) fn tick(b: Bx) -> Path {
    b.line(&[(0.18, 0.5), (0.42, 0.25), (0.82, 0.78)])
}

/// A plus.
pub(in crate::stencil) fn plus(b: Bx) -> Vec<Path> {
    vec![b.line(&[(0.2, 0.5), (0.8, 0.5)]), b.line(&[(0.5, 0.2), (0.5, 0.8)])]
}

/// A minus.
pub(in crate::stencil) fn minus(b: Bx) -> Path {
    b.line(&[(0.2, 0.5), (0.8, 0.5)])
}

/// A filled triangle pointing down (a drop arrow).
pub(in crate::stencil) fn down(b: Bx) -> Path {
    b.poly(&[(0.25, 0.65), (0.75, 0.65), (0.5, 0.35)])
}

/// A filled triangle pointing up.
pub(in crate::stencil) fn up(b: Bx) -> Path {
    b.poly(&[(0.25, 0.35), (0.75, 0.35), (0.5, 0.65)])
}

/// A filled triangle pointing right (a play mark).
pub(in crate::stencil) fn play(b: Bx) -> Path {
    b.poly(&[(0.35, 0.25), (0.35, 0.75), (0.75, 0.5)])
}

/// A filled triangle pointing left.
pub(in crate::stencil) fn left(b: Bx) -> Path {
    b.poly(&[(0.65, 0.25), (0.65, 0.75), (0.25, 0.5)])
}

/// An open chevron pointing right (>).
pub(in crate::stencil) fn chevron(b: Bx) -> Path {
    b.line(&[(0.35, 0.2), (0.65, 0.5), (0.35, 0.8)])
}

/// An open chevron pointing left (<).
pub(in crate::stencil) fn chevron_left(b: Bx) -> Path {
    b.line(&[(0.65, 0.2), (0.35, 0.5), (0.65, 0.8)])
}

/// An open chevron pointing down.
pub(in crate::stencil) fn chevron_down(b: Bx) -> Path {
    b.line(&[(0.2, 0.65), (0.5, 0.35), (0.8, 0.65)])
}

/// Three short bars (a menu mark).
pub(in crate::stencil) fn bars(b: Bx) -> Vec<Path> {
    [0.25, 0.5, 0.75].iter().map(|v| b.line(&[(0.15, *v), (0.85, *v)])).collect()
}

/// A magnifier: a ring and a handle.
pub(in crate::stencil) fn magnifier(b: Bx) -> Vec<Path> {
    vec![b.oval(0.42, 0.58, 0.26, 0.26).open(), b.line(&[(0.61, 0.39), (0.85, 0.15)])]
}

/// A calendar: a page with a header and a grid of dots.
pub(in crate::stencil) fn calendar(b: Bx) -> Vec<Path> {
    vec![
        b.rect(0.15, 0.15, 0.85, 0.8).open(),
        b.line(&[(0.15, 0.62), (0.85, 0.62)]),
        b.line(&[(0.35, 0.72), (0.35, 0.88)]),
        b.line(&[(0.65, 0.72), (0.65, 0.88)]),
    ]
}

/// A clock: a ring and two hands.
pub(in crate::stencil) fn clock(b: Bx) -> Vec<Path> {
    vec![b.oval(0.5, 0.5, 0.36, 0.36).open(), b.line(&[(0.5, 0.75), (0.5, 0.5), (0.68, 0.42)])]
}

/// A five-pointed star.
pub(in crate::stencil) fn star(b: Bx) -> Path {
    let points: Vec<(f64, f64)> = (0..10)
        .map(|k| {
            let a = FRAC_PI_2 + PI * f64::from(k) / 5.0;
            let r = if k % 2 == 0 { 0.45 } else { 0.18 };
            (0.5 + r * a.same_cos(), 0.5 + r * a.same_sin())
        })
        .collect();
    b.poly(&points)
}

/// A person: a head and shoulders.
pub(in crate::stencil) fn person(b: Bx) -> Vec<Path> {
    vec![b.oval(0.5, 0.66, 0.17, 0.17), b.poly(&[(0.18, 0.12), (0.82, 0.12), (0.76, 0.36), (0.6, 0.46), (0.4, 0.46), (0.24, 0.36)])]
}

/// The mark of a picture: a frame crossed by its diagonals, with a hill and a sun.
pub(in crate::stencil) fn picture(b: Bx) -> Vec<Path> {
    vec![
        b.line(&[(0.0, 0.0), (1.0, 1.0)]),
        b.line(&[(0.0, 1.0), (1.0, 0.0)]),
        b.poly(&[(0.12, 0.12), (0.4, 0.42), (0.55, 0.3), (0.88, 0.12)]).open(),
        b.oval(0.75, 0.75, 0.06, 0.06).open(),
    ]
}

/// A page with its top right corner folded.
pub(in crate::stencil) fn page(b: Bx) -> Vec<Path> {
    vec![b.poly(&[(0.2, 0.05), (0.8, 0.05), (0.8, 0.72), (0.58, 0.95), (0.2, 0.95)]), b.line(&[(0.58, 0.95), (0.58, 0.72), (0.8, 0.72)])]
}

/// An open folder.
pub(in crate::stencil) fn folder(b: Bx) -> Vec<Path> {
    vec![
        b.poly(&[(0.05, 0.1), (0.05, 0.9), (0.38, 0.9), (0.45, 0.78), (0.85, 0.78), (0.85, 0.1)]),
        b.poly(&[(0.05, 0.1), (0.85, 0.1), (0.98, 0.6), (0.2, 0.6)]),
    ]
}

/// A pencil, slanted.
pub(in crate::stencil) fn pencil(b: Bx) -> Vec<Path> {
    vec![b.poly(&[(0.15, 0.1), (0.3, 0.12), (0.92, 0.74), (0.76, 0.9), (0.14, 0.28)]), b.line(&[(0.14, 0.28), (0.3, 0.12)])]
}

/// A storage disk: a square with a cut corner, a label and a shutter.
pub(in crate::stencil) fn disk(b: Bx) -> Vec<Path> {
    vec![
        b.poly(&[(0.05, 0.05), (0.95, 0.05), (0.95, 0.82), (0.82, 0.95), (0.05, 0.95)]),
        b.rect(0.22, 0.05, 0.78, 0.42).open(),
        b.rect(0.28, 0.66, 0.66, 0.95).open(),
    ]
}

/// A printer with a sheet.
pub(in crate::stencil) fn printer(b: Bx) -> Vec<Path> {
    vec![b.rect(0.25, 0.6, 0.75, 0.95).open(), b.rect(0.05, 0.25, 0.95, 0.6), b.rect(0.25, 0.05, 0.75, 0.35)]
}

/// A curved arrow: back to the left (`back`), or on to the right.
pub(in crate::stencil) fn turn(b: Bx, back: bool) -> Vec<Path> {
    let mirror = |(u, v): (f64, f64)| if back { (u, v) } else { (1.0 - u, v) };
    let arc: Vec<(f64, f64)> = (0..=10)
        .map(|k| {
            let a = PI * f64::from(k) / 10.0;
            mirror((0.55 + 0.32 * a.same_cos(), 0.25 + 0.4 * a.same_sin()))
        })
        .collect();
    let head: Vec<(f64, f64)> = [(0.1, 0.42), (0.23, 0.12), (0.36, 0.42)].into_iter().map(mirror).collect();
    vec![b.line(&arc), b.poly(&head)]
}

/// Four arrows out from a centre.
pub(in crate::stencil) fn four_ways(b: Bx) -> Vec<Path> {
    vec![
        b.line(&[(0.5, 0.1), (0.5, 0.9)]),
        b.line(&[(0.1, 0.5), (0.9, 0.5)]),
        b.poly(&[(0.4, 0.78), (0.6, 0.78), (0.5, 0.95)]),
        b.poly(&[(0.4, 0.22), (0.6, 0.22), (0.5, 0.05)]),
        b.poly(&[(0.78, 0.4), (0.78, 0.6), (0.95, 0.5)]),
        b.poly(&[(0.22, 0.4), (0.22, 0.6), (0.05, 0.5)]),
    ]
}

/// Scissors: two rings and two crossed blades.
pub(in crate::stencil) fn scissors(b: Bx) -> Vec<Path> {
    vec![
        b.oval(0.25, 0.2, 0.16, 0.14).open(),
        b.oval(0.75, 0.2, 0.16, 0.14).open(),
        b.line(&[(0.35, 0.3), (0.7, 0.95)]),
        b.line(&[(0.65, 0.3), (0.3, 0.95)]),
    ]
}

/// A clipboard holding a page.
pub(in crate::stencil) fn clipboard(b: Bx) -> Vec<Path> {
    vec![b.rect(0.08, 0.05, 0.92, 0.88), b.rect(0.3, 0.8, 0.7, 0.98), b.rect(0.3, 0.15, 0.8, 0.65).open()]
}

/// Two overlapping pages.
pub(in crate::stencil) fn pages(b: Bx) -> Vec<Path> {
    vec![b.rect(0.05, 0.3, 0.65, 0.95), b.rect(0.35, 0.05, 0.95, 0.7)]
}

/// A loose ring of `n` dots (a spinner, drawn still).
pub(in crate::stencil) fn ring_of_dots(b: Bx, n: u8) -> Vec<Path> {
    (0..n)
        .map(|k| {
            let a = TAU * f64::from(k) / f64::from(n);
            b.oval(0.5 + 0.36 * a.same_cos(), 0.5 + 0.36 * a.same_sin(), 0.07, 0.07)
        })
        .collect()
}

/// A signal mark: four bars of growing height.
pub(in crate::stencil) fn signal(b: Bx) -> Vec<Path> {
    (0..4).map(|k| b.rect(0.05 + 0.24 * f64::from(k), 0.1, 0.2 + 0.24 * f64::from(k), 0.3 + 0.2 * f64::from(k))).collect()
}

/// A battery: a body and a cap.
pub(in crate::stencil) fn battery(b: Bx) -> Vec<Path> {
    vec![b.rect(0.05, 0.25, 0.85, 0.75).open(), b.rect(0.85, 0.4, 0.95, 0.6)]
}

/// A map pin.
pub(in crate::stencil) fn pin(b: Bx) -> Vec<Path> {
    vec![b.poly(&[(0.5, 0.05), (0.25, 0.5), (0.3, 0.75), (0.5, 0.9), (0.7, 0.75), (0.75, 0.5)]), b.oval(0.5, 0.66, 0.08, 0.08).open()]
}

/// A speaker with a sound wave.
pub(in crate::stencil) fn speaker(b: Bx) -> Vec<Path> {
    vec![b.poly(&[(0.1, 0.35), (0.3, 0.35), (0.55, 0.15), (0.55, 0.85), (0.3, 0.65), (0.1, 0.65)]), b.arc((0.55, 0.5), (0.3, 0.3), -0.9, 0.9)]
}

/// A camera: a body and a lens.
pub(in crate::stencil) fn camera(b: Bx) -> Vec<Path> {
    vec![b.rect(0.05, 0.15, 0.95, 0.75), b.rect(0.35, 0.75, 0.65, 0.88), b.oval(0.5, 0.45, 0.2, 0.2).open()]
}

/// A heart, drawn as a polygon.
pub(in crate::stencil) fn heart(b: Bx) -> Path {
    b.poly(&[(0.5, 0.1), (0.1, 0.5), (0.12, 0.75), (0.3, 0.88), (0.5, 0.72), (0.7, 0.88), (0.88, 0.75), (0.9, 0.5)])
}

/// A speech bubble.
pub(in crate::stencil) fn bubble(b: Bx) -> Path {
    b.poly(&[(0.1, 0.35), (0.1, 0.9), (0.9, 0.9), (0.9, 0.35), (0.4, 0.35), (0.2, 0.1), (0.25, 0.35)])
}

/// An envelope.
pub(in crate::stencil) fn envelope(b: Bx) -> Vec<Path> {
    vec![b.rect(0.05, 0.2, 0.95, 0.8), b.line(&[(0.05, 0.8), (0.5, 0.45), (0.95, 0.8)])]
}

/// A telephone handset, drawn as a bent bar.
pub(in crate::stencil) fn phone(b: Bx) -> Path {
    b.poly(&[(0.1, 0.75), (0.3, 0.95), (0.42, 0.82), (0.3, 0.66), (0.66, 0.3), (0.82, 0.42), (0.95, 0.3), (0.75, 0.1), (0.55, 0.15), (0.15, 0.55)])
}

/// A house.
pub(in crate::stencil) fn house(b: Bx) -> Path {
    b.poly(&[(0.15, 0.1), (0.15, 0.55), (0.05, 0.55), (0.5, 0.92), (0.95, 0.55), (0.85, 0.55), (0.85, 0.1)])
}

/// A chart of bars of the given heights (shares of the box).
pub(in crate::stencil) fn bar_chart(b: Bx, heights: &[f64]) -> Vec<Path> {
    let n = heights.len().max(1) as f64;
    let mut out: Vec<Path> = heights
        .iter()
        .enumerate()
        .map(|(k, hgt)| {
            let x = (k as f64 + 0.2) / n;
            b.rect(x, 0.05, x + 0.6 / n, 0.05 + hgt * 0.9)
        })
        .collect();
    out.push(b.line(&[(0.0, 0.05), (1.0, 0.05)]));
    out
}

// ---- composite parts of the screens ------------------------------------------------------------------------------------------------------------

impl Kit {
    /// Adds a part that draws `member`'s paths and holds `words` in `points` and `style`.
    pub(in crate::stencil) fn worded(&mut self, member: Member, words: &'static str, points: f64, style: Style) -> usize {
        let member = Member { text: Some(words), text_height: Some(points / 72.0), ..member };
        let at = self.add(member);
        self.styles.push((at, style));
        at
    }

    /// The text the spec lists for the member `at`, or `or` where it lists none.
    pub(in crate::stencil) fn t(&self, at: usize, or: &'static str) -> &'static str {
        self.wf.text(at).unwrap_or(or)
    }

    /// A button: a rounded dark face and its label in white.
    pub(in crate::stencil) fn button(&mut self, name: &'static str, at: (Span, Span), words: &'static str, points: f64) -> usize {
        let face = noline(fill(part(name, at, vec![rounded(1.0, true)]), DARK));
        self.worded(face, words, points, Style::WHITE)
    }

    /// A light button: a rounded outline and its label in the ink.
    pub(in crate::stencil) fn plain_button(&mut self, name: &'static str, at: (Span, Span), words: &'static str, points: f64) -> usize {
        let face = part(name, at, vec![rounded(1.0, true)]);
        self.worded(face, words, points, Style::TEXT)
    }

    /// An input field: a box with its hint flush left in grey.
    pub(in crate::stencil) fn input(&mut self, name: &'static str, at: (Span, Span), hint: &'static str, points: f64) -> usize {
        let field = part(name, at, vec![rect(0.0, 0.0, 1.0, 1.0)]);
        let field = field.cell("LeftMargin", points_cell(5.0));
        self.worded(field, hint, points, Style::HINT)
    }

    /// A picture's place: a light box crossed by its diagonals.
    pub(in crate::stencil) fn image(&mut self, name: &'static str, at: (Span, Span)) -> usize {
        let mut paths = vec![rect(0.0, 0.0, 1.0, 1.0)];
        paths.extend(picture(Bx::ALL));
        self.add(fill(part(name, at, paths), SHADE))
    }

    /// A video's place: a dark box with a play mark in a ring.
    pub(in crate::stencil) fn video(&mut self, name: &'static str, at: (Span, Span)) -> usize {
        self.add(fill(part(name, at, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(176,180,190)"));
        let mark = vec![oval(0.5, 0.5, 0.5, 0.5), play(Bx(0.1, 0.1, 0.9, 0.9))];
        let size = (Span::At(0.5, 10.0), Span::At(0.5, 10.0));
        let centre = match at {
            (Span::S(x0, x1), Span::S(y0, y1)) => (Span::At((x0 + x1) / 2.0, 10.0), Span::At((y0 + y1) / 2.0, 10.0)),
            _ => size,
        };
        self.add(fill(part("Play", centre, mark), PAPER))
    }

    /// A round picture of a person.
    pub(in crate::stencil) fn avatar(&mut self, name: &'static str, at: (Span, Span)) -> usize {
        let mut paths = vec![disc()];
        paths.extend(person(Bx(0.15, 0.1, 0.85, 0.85)));
        self.add(fill(part(name, at, paths), SHADE))
    }

    /// A line across the group, a separator.
    pub(in crate::stencil) fn rule(&mut self, name: &'static str, x: Span, y: f64) -> usize {
        self.add(part(name, (x, Span::S(y, y)), vec![line(&[(0.0, 0.5), (1.0, 0.5)])]))
    }

    /// The size of the shape in words, shown while its Show Dimension row is ticked (each media spec's M11).
    pub(in crate::stencil) fn dimension(&mut self) {
        let tag = hide(label("Dimension", (Span::In(1.0, 1.0), Span::End(1.0, 5.0)), "", 8.0), "NOT(Sheet.5!User.Dimension)");
        let (w, h) = self.wf.size();
        let shown = |inches: f64| format!("{:.2} in", inches);
        let parts = vec![
            FieldPart { format: "0.00 u", after: " × ", ..field("Sheet.5!Width", shown(w)) },
            FieldPart { format: "0.00 u", ..field("Sheet.5!Height", shown(h)) },
        ];
        self.fields(tag, parts, Style::LEFT);
    }
}

/// A part's line weight, in points on paper.
pub(in crate::stencil) fn weight(member: Member, points: f64) -> Member {
    member.cell("LineWeight", points_cell(points))
}

/// A cell of a length in points on paper (a line's weight, a text's margin), which no drawing scale changes.
pub(in crate::stencil) fn points_cell(points: f64) -> Cell {
    Cell::constant(diacraft_doc::Value::from_text(&number_text(points / 72.0))).with_unit("PT")
}
