//! **Our own geometry of the 12 Venn Diagram Shapes**, written from the words about each look in (M18) and from the connection points,
//! handles and locks it records (`facts.rs`). The regions of overlapping circles and squares are worked out here from the circles; each region is a member of the group that takes text. A
//! caption shows our own short word in the place of the reference's sentence. Nothing is traced from another application's drawing.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use diacraft_doc::Cell;

use super::super::figure::{E, Member, Path, Pen, Z, f, h, mm_member, w};
use super::super::graph_math::draw::MARK;
use crate::stencil::maths::SameMaths;

/// Draws the Venn master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.75);
    p.text_points(10.0);
    match id {
        "venn.venn-diagram-shape" => single(p, Path::full_ellipse()),
        "venn.square-venn-diagram" => {
            single(p, Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
            p.text_points(12.0);
            for cell in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                p.length(cell, super::super::super::number_text(10.0 / 72.0));
            }
        }
        "venn.2-sets-venn-diagram" => two_sets(p, [false; 3], false),
        "venn.2-sets-venn-with-caption" => two_sets(p, [false; 3], true),
        "venn.2-sets-square-venn-diagram" => square_sets(p),
        "venn.3-sets-venn-diagram" => three_sets(p, false),
        "venn.3-sets-venn-with-caption" => three_sets(p, true),
        "venn.union-of-2-sets" => two_sets(p, [true, true, true], false),
        "venn.intersection-of-2-sets" => two_sets(p, [false, true, false], false),
        "venn.difference-of-2-sets" => two_sets(p, [true, false, false], false),
        "venn.complement-of-2-sets" => complement(p),
        "venn.onion-diagram" => onion(p),
        _ => {}
    }
}

fn n9(v: f64) -> String {
    super::super::super::number_text(v)
}

fn round6(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

/// A single area whose accent fill is half see-through, with no line.
fn single(p: &mut Pen, area: Path) {
    p.path(area.unlined());
    p.set("FillForegnd", Cell::with_formula(MARK, None));
    p.number("FillForegndTrans", 0.5);
    p.number("LinePattern", 0.0);
}

/// A circle (an ellipse of the box) in shares of the box: its middle and half axes.
#[derive(Clone, Copy)]
struct Disc {
    x: f64,
    y: f64,
    rx: f64,
    ry: f64,
}

impl Disc {
    /// The place on the circle at angle `a`.
    fn at(&self, a: f64) -> (f64, f64) {
        (self.x + self.rx * a.same_cos(), self.y + self.ry * a.same_sin())
    }

    /// Whether the place is inside.
    fn holds(&self, (x, y): (f64, f64)) -> bool {
        ((x - self.x) / self.rx).powi(2) + ((y - self.y) / self.ry).powi(2) < 1.0
    }

    /// The angle at which the place stands, from 0 to a whole turn.
    fn angle(&self, (x, y): (f64, f64)) -> f64 {
        ((y - self.y) / self.ry).same_atan2((x - self.x) / self.rx).rem_euclid(TAU)
    }

    /// The places where two circles of the same shape cross: none when they do not.
    fn crossings(&self, other: &Disc) -> Vec<(f64, f64)> {
        // In the frame where this circle is the unit circle, the other is a circle of the same radius at a distance `d`.
        let (dx, dy) = ((other.x - self.x) / self.rx, (other.y - self.y) / self.ry);
        let d = dx.same_hypot(dy);
        if !(d > 0.0 && d < 2.0) {
            return Vec::new();
        }
        let half = (1.0 - (d / 2.0).powi(2)).sqrt();
        let (ux, uy) = (dx / d, dy / d);
        let middle = (dx / 2.0, dy / 2.0);
        [(-uy, ux), (uy, -ux)].iter().map(|(px, py)| (self.x + (middle.0 + px * half) * self.rx, self.y + (middle.1 + py * half) * self.ry)).collect()
    }
}

/// A part of a circle's edge between two crossings.
#[derive(Clone, Copy)]
struct Edge {
    disc: Disc,
    from: f64,
    sweep: f64,
}

impl Edge {
    fn start(&self) -> (f64, f64) {
        self.disc.at(self.from)
    }

    fn end(&self) -> (f64, f64) {
        self.disc.at(self.from + self.sweep)
    }

    fn middle(&self) -> (f64, f64) {
        self.disc.at(self.from + self.sweep / 2.0)
    }

    fn reversed(&self) -> Edge {
        Edge { disc: self.disc, from: self.from + self.sweep, sweep: -self.sweep }
    }
}

/// The edges of every circle, cut where the others cross it, and each cut again so that no piece turns more than a quarter: a program that walks an arc in a fixed number of pieces (the
/// Shapes window's tiles) then keeps close to it.
fn edges(discs: &[Disc]) -> Vec<(usize, Edge)> {
    let mut all = Vec::new();
    for (i, disc) in discs.iter().enumerate() {
        let mut cuts: Vec<f64> =
            discs.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, other)| disc.crossings(other)).map(|c| disc.angle(c)).collect();
        cuts.sort_by(f64::total_cmp);
        for (k, &from) in cuts.iter().enumerate() {
            let to = cuts.get(k + 1).copied().unwrap_or_else(|| cuts.first().copied().unwrap_or(from) + TAU);
            let sweep = to - from;
            let count: u32 = 1 + [1.0, 2.0, 3.0].iter().map(|quarters| u32::from(sweep > quarters * FRAC_PI_2 + 1e-9)).sum::<u32>();
            let piece = sweep / f64::from(count);
            all.extend((0..count).map(|n| (i, Edge { disc: *disc, from: from + f64::from(n) * piece, sweep: piece })));
        }
    }
    all
}

/// The boundary of the region inside exactly the circles `inside` (a bit for each), as one path of arcs: every edge that has the region on one side, taken so that the region is on its
/// left, and chained end to start.
fn region(discs: &[Disc], inside: u8) -> Option<Path> {
    let mut mine = Vec::new();
    for (i, edge) in edges(discs) {
        // Which circles hold the middle of the edge, besides the one it is an edge of.
        let middle = edge.middle();
        let others = discs.iter().enumerate().filter(|(j, d)| *j != i && d.holds(middle)).fold(0_u8, |bits, (j, _)| bits | (1 << j));
        if others | (1 << i) == inside {
            mine.push(edge);
        } else if others == inside {
            mine.push(edge.reversed());
        }
    }
    let first = mine.pop()?;
    let mut chain = vec![first];
    while !mine.is_empty() {
        let end = chain.last()?.end();
        let next = mine.iter().position(|e| (e.start().0 - end.0).abs() < 1e-6 && (e.start().1 - end.1).abs() < 1e-6)?;
        chain.push(mine.swap_remove(next));
    }
    let at = |(x, y): (f64, f64)| (w(round6(x)), h(round6(y)));
    let start = at(chain.first()?.start());
    let mut path = Path::from(start.0, start.1);
    // The circle in the proportion of the box.
    for edge in &chain {
        let ratio = f(format!("Width*{}/(Height*{})", n9(edge.disc.rx), n9(edge.disc.ry)));
        path = path.arc(at(edge.end()), at(edge.middle()), ratio);
    }
    Some(path)
}

/// The size of a caption beside a set circle and under them, in millimetres, as the spec records the members (M4).
const SIDE_CAPTION: (f64, f64) = (18.065, 42.499);
const BOTTOM_CAPTION: (f64, f64) = (23.144, 38.456);

/// A caption beside the figure: a member with no fill and no line, with our own word in it.
fn caption(name: &'static str, centre: (f64, f64), (width, height): (f64, f64)) -> Member {
    // A box that draws nothing, so that a program that reads no text box of a shape without a figure still has one.
    let mut member = Member::new(name, vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open().unlined()]);
    member.frame = Some([format!("Sheet.5!Width*{}", n9(centre.0)), format!("Sheet.5!Height*{}", n9(centre.1)), mm_member(width), mm_member(height)]);
    member.text = Some("Caption");
    member
        .cell("FillPattern", Cell::constant(diacraft_doc::Value::from_text("0")))
        .cell("LinePattern", Cell::constant(diacraft_doc::Value::from_text("0")))
        .text_size(8.0)
}

/// A region as a member of the group; a marked one is filled with the accent.
fn area(name: &'static str, path: Option<Path>, marked: bool) -> Member {
    let mut member = Member::new(name, path.into_iter().collect());
    if marked {
        member = member.cell("FillForegnd", Cell::with_formula(MARK, None));
    }
    member.cell("FillForegndTrans", Cell::constant(diacraft_doc::Value::from_text("0.3")))
}

const LEFT: Disc = Disc { x: 0.3, y: 0.5, rx: 0.3, ry: 0.5 };
const RIGHT: Disc = Disc { x: 0.7, y: 0.5, rx: 0.3, ry: 0.5 };

/// Two overlapping circles side by side, cut into the regions left only, both and right only; `marked` says which carry the marking fill.
fn two_sets(p: &mut Pen, marked: [bool; 3], captions: bool) {
    let discs = [LEFT, RIGHT];
    let [left, both, right] = marked;
    p.member(area("Left only", region(&discs, 0b01), left));
    p.member(area("Both", region(&discs, 0b11), both));
    p.member(area("Right only", region(&discs, 0b10), right));
    if captions {
        p.member(caption("Left caption", (-0.12, 0.8), SIDE_CAPTION));
        p.member(caption("Right caption", (1.12, 0.8), SIDE_CAPTION));
    }
    p.number("IsTextEditTarget", 0.0);
}

/// The two squares and their overlap.
fn square_sets(p: &mut Pen) {
    for (name, x0, x1) in [("Left only", 0.0, 0.33), ("Both", 0.33, 0.67), ("Right only", 0.67, 1.0)] {
        p.member(area(name, Some(Path::shares(&[(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)])), false));
    }
    p.number("IsTextEditTarget", 0.0);
}

/// Three overlapping circles in a triangle, cut into seven regions.
fn three_sets(p: &mut Pen, captions: bool) {
    let disc = |x: f64, y: f64| Disc { x, y, rx: 0.33, ry: 0.33 };
    let discs = [disc(0.33, 0.67), disc(0.67, 0.67), disc(0.5, 0.33)];
    for (name, inside) in [
        ("Top left only", 0b001),
        ("Top right only", 0b010),
        ("Bottom only", 0b100),
        ("Top two", 0b011),
        ("Left and bottom", 0b101),
        ("Right and bottom", 0b110),
        ("All three", 0b111),
    ] {
        p.member(area(name, region(&discs, inside), false));
    }
    if captions {
        p.member(caption("Left caption", (-0.1, 0.8), SIDE_CAPTION));
        p.member(caption("Right caption", (1.1, 0.8), SIDE_CAPTION));
        p.member(caption("Bottom caption", (0.5, -0.1), BOTTOM_CAPTION));
    }
    p.number("IsTextEditTarget", 0.0);
}

/// Two sets whose outside, in the box, carries the marking fill: the group draws the box with the two sets left out, the three regions are plain, and a handle moves the label below.
fn complement(p: &mut Pen) {
    p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
    // The union of the two sets is a hole in the box.
    let outline = union_outline(&[LEFT, RIGHT]);
    p.path(outline);
    p.set("FillForegnd", Cell::with_formula(MARK, None));
    let discs = [LEFT, RIGHT];
    for (name, inside) in [("Left only", 0b01), ("Both", 0b11), ("Right only", 0b10)] {
        p.member(area(name, region(&discs, inside), false));
    }
    p.handle_at(0, w(0.5), f("-Height*0.061"));
    p.length("TxtPinX", p.hx(0));
    p.length("TxtPinY", p.hy(0));
    p.length("TxtWidth", "Width*0.5");
    p.length("TxtHeight", "Height*0.12");
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    p.text_points(12.0);
}

/// The outline of two overlapping circles together: the edges that have no circle over their middle.
fn union_outline(discs: &[Disc; 2]) -> Path {
    let outer: Vec<Edge> =
        edges(discs).into_iter().filter(|(i, e)| !discs.iter().enumerate().any(|(j, d)| j != *i && d.holds(e.middle()))).map(|(_, e)| e).collect();
    let at = |(x, y): (f64, f64)| (w(round6(x)), h(round6(y)));
    let Some(first) = outer.first() else { return Path::full_ellipse() };
    let start = at(first.start());
    let mut path = Path::from(start.0, start.1);
    for edge in &outer {
        let ratio = f(format!("Width*{}/(Height*{})", n9(edge.disc.rx), n9(edge.disc.ry)));
        path = path.arc(at(edge.end()), at(edge.middle()), ratio);
    }
    path
}

/// Five circles one inside another about the middle; each takes text near its top.
fn onion(p: &mut Pen) {
    for (n, (name, size)) in [("Outer", 1.0), ("Second", 0.8), ("Third", 0.6), ("Fourth", 0.4), ("Core", 0.2)].into_iter().enumerate() {
        let frame = [
            "Sheet.5!Width*0.5".to_owned(),
            "Sheet.5!Height*0.5".to_owned(),
            format!("Sheet.5!Width*{}", n9(size)),
            format!("Sheet.5!Height*{}", n9(size)),
        ];
        let step = i32::try_from(n).unwrap_or(0);
        let mut member = Member::new(name, vec![Path::full_ellipse()]).tinted(40 - step * 15);
        member.frame = Some(frame);
        // The words stand in the band that shows: the top tenth of each circle but the core.
        let (place, height) = if name == "Core" { (0.5, 0.8) } else { (0.9, 0.18) };
        // The member's handle sets where its words stand (a drag of it moved the words).
        member.text_handle = Some(("Width*0.5", format!("Height*{}", n9(place))));
        member = member
            .cell("TxtHeight", Cell::with_formula(&format!("Height*{}", n9(height)), None).with_unit("IN"))
            .cell("TxtLocPinY", Cell::with_formula("TxtHeight*0.5", None).with_unit("IN"))
            .cell("TxtWidth", Cell::with_formula("Width*1", None).with_unit("IN"))
            .cell("TxtLocPinX", Cell::with_formula("TxtWidth*0.5", None).with_unit("IN"));
        p.member(member);
    }
    p.number("IsTextEditTarget", 0.0);
    let _ = (PI, Z, E::N(0.0));
}
