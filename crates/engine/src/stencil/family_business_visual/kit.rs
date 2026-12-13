//! The shapes the nine stencils' drawings are made of, in shares of a box (0 at the left and at the bottom, 1 at the right and at the top), on the General batch's pen. Every figure here is
//! our own: a rectangle, a rounded box, an oval, a polygon, a wedge, a member framed over a part of its group's box, and the accent colours of the page's theme.

use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{E, Member, Path, f, h, w};
use crate::stencil::maths::SameMaths;

/// The group's sheet, as a member's formulas name it.
pub(in crate::stencil) const GROUP: &str = "Sheet.5";

const _: () = assert!(MASTER_SHAPE_ID == 5, "a member names its group as Sheet.5");

/// A rectangle over the shares `(x0, y0)` to `(x1, y1)` of the box.
pub(in crate::stencil) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    Path::shares(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// The whole box.
pub(in crate::stencil) fn whole() -> Path {
    rect(0.0, 0.0, 1.0, 1.0)
}

/// The oval inside the shares `(x0, y0)` to `(x1, y1)` of the box.
pub(in crate::stencil) fn oval(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    Path::ellipse((w((x0 + x1) / 2.0), h((y0 + y1) / 2.0)), w((x1 - x0) / 2.0), h((y1 - y0) / 2.0))
}

/// A closed polygon through shares of the box.
pub(in crate::stencil) fn poly(points: &[(f64, f64)]) -> Path {
    Path::shares(points)
}

/// An open line through shares of the box: strokes and no fill.
pub(in crate::stencil) fn polyline(points: &[(f64, f64)]) -> Path {
    let mut it = points.iter();
    let Some((x, y)) = it.next() else { return Path::shares(&[]).open() };
    let mut path = Path::from(w(*x), h(*y));
    for (px, py) in it {
        path = path.line(w(*px), h(*py));
    }
    path.open()
}

/// A box over the shares `(x0, y0)` to `(x1, y1)` whose corners are rounded by a quarter circle of `r` times the shorter side of the whole box.
pub(in crate::stencil) fn rounded(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> Path {
    let rad = format!("MIN(Width,Height)*{r}");
    let x = |share: f64, off: f64| if off == 0.0 { w(share) } else { f(format!("Width*{share}{}{rad}", if off > 0.0 { "+" } else { "-" })) };
    let y = |share: f64, off: f64| if off == 0.0 { h(share) } else { f(format!("Height*{share}{}{rad}", if off > 0.0 { "+" } else { "-" })) };
    // The point a quarter circle passes half way, 1 - cos 45° of the radius in from each side.
    let inset = |share: f64, sign: f64, of: &str| f(format!("{of}*{share}{}{rad}*0.292893219", if sign > 0.0 { "+" } else { "-" }));
    Path::from(x(x0, 1.0), y(y0, 0.0))
        .line(x(x1, -1.0), y(y0, 0.0))
        .arc((x(x1, 0.0), y(y0, 1.0)), (inset(x1, -1.0, "Width"), inset(y0, 1.0, "Height")), E::N(1.0))
        .line(x(x1, 0.0), y(y1, -1.0))
        .arc((x(x1, -1.0), y(y1, 0.0)), (inset(x1, -1.0, "Width"), inset(y1, -1.0, "Height")), E::N(1.0))
        .line(x(x0, 1.0), y(y1, 0.0))
        .arc((x(x0, 0.0), y(y1, -1.0)), (inset(x0, 1.0, "Width"), inset(y1, -1.0, "Height")), E::N(1.0))
        .line(x(x0, 0.0), y(y0, 1.0))
        .arc((x(x0, 1.0), y(y0, 0.0)), (inset(x0, 1.0, "Width"), inset(y0, 1.0, "Height")), E::N(1.0))
}

/// The points of a regular figure of `n` corners in the box, the first at the angle `start` in degrees (anticlockwise from the x axis), each a share `r` of the half box from the middle.
pub(in crate::stencil) fn star_points(n: usize, start: f64, r: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            #[allow(clippy::cast_precision_loss, reason = "a corner count of a figure, a few dozen at most")]
            let a = (start + 360.0 * k as f64 / n as f64).to_radians();
            (tidy(0.5 + 0.5 * r * a.same_cos()), tidy(0.5 + 0.5 * r * a.same_sin()))
        })
        .collect()
}

/// A share to a millionth, so that the number a formula writes is the number its value is worked out with.
pub(in crate::stencil) fn tidy(v: f64) -> f64 {
    let rounded = (v * 1.0e6).round() / 1.0e6;
    if rounded == 0.0 || !rounded.is_finite() { 0.0 } else { rounded }
}

/// A star of `n` points: corners on the whole half box and on `inner` of it between them.
pub(in crate::stencil) fn star(n: usize, inner: f64) -> Path {
    let outer = star_points(n, 90.0, 1.0);
    #[allow(clippy::cast_precision_loss, reason = "a corner count of a figure")]
    let between = star_points(n, 90.0 + 180.0 / n as f64, inner);
    let points: Vec<(f64, f64)> = outer.into_iter().zip(between).flat_map(|(a, b)| [a, b]).collect();
    poly(&points)
}

/// A member framed over the shares `(x0, y0)` to `(x1, y1)` of the group's box, which draws `paths` in shares of its own box.
pub(in crate::stencil) fn part(name: &'static str, (x0, y0, x1, y1): (f64, f64, f64, f64), paths: Vec<Path>) -> Member {
    let mut member = Member::new(name, paths);
    member.frame = Some([
        format!("{GROUP}!Width*{}", tidy((x0 + x1) / 2.0)),
        format!("{GROUP}!Height*{}", tidy((y0 + y1) / 2.0)),
        format!("{GROUP}!Width*{}", tidy(x1 - x0)),
        format!("{GROUP}!Height*{}", tidy(y1 - y0)),
    ]);
    member
}

/// A member with its frame given as formulas of the group: the pin's x and y, the width and the height.
pub(in crate::stencil) fn framed(name: &'static str, frame: [String; 4], paths: Vec<Path>) -> Member {
    let mut member = Member::new(name, paths);
    member.frame = Some(frame);
    member
}

/// The fill of the page theme's accent `n` (1 to 6), with a colour of ours where the page has no theme.
pub(in crate::stencil) fn accent(n: usize) -> String {
    const FALLBACK: [&str; 6] = ["RGB(58,127,192)", "RGB(184,98,66)", "RGB(219,166,62)", "RGB(90,138,80)", "RGB(148,190,214)", "RGB(122,92,140)"];
    let at = n.saturating_sub(1) % FALLBACK.len();
    let name = if at == 0 { "AccentColor".to_owned() } else { format!("AccentColor{}", at + 1) };
    format!("THEMEVAL(\"{name}\",{})", FALLBACK.get(at).copied().unwrap_or("RGB(58,127,192)"))
}

/// A member that fills with `colour`, a formula.
pub(in crate::stencil) fn filled(member: Member, colour: &str) -> Member {
    member.cell("FillForegnd", diacraft_doc::Cell::with_formula(colour, None))
}

/// A tint of the accent `n`: lighter by `percent`.
pub(in crate::stencil) fn tint(n: usize, percent: u8) -> String {
    format!("TINT({},{percent})", accent(n))
}

/// A member that shows `words` in `points`.
pub(in crate::stencil) fn words(member: Member, text: &'static str, points: f64) -> Member {
    let mut member = member.text_size(points);
    member.text = Some(text);
    member
}

/// A box that paints nothing: a figure's frame that a connector glues to and a file draws as nothing.
pub(in crate::stencil) fn unpainted() -> Path {
    let mut path = whole();
    path.fill = false;
    path.stroke = false;
    path
}

/// A straight line of a one-dimensional master, from its begin to its end along its own frame.
pub(in crate::stencil) fn along() -> Path {
    Path::from(w(0.0), E::N(0.0)).line(w(1.0), E::N(0.0)).open()
}

/// The place on the ellipse that fills the box, a share `r` of the half box out from the middle, at `degrees` anticlockwise from the x axis.
pub(in crate::stencil) fn on_ring(r: f64, degrees: f64) -> (E, E) {
    let a = degrees.to_radians();
    (w(tidy(0.5 + 0.5 * r * a.same_cos())), h(tidy(0.5 + 0.5 * r * a.same_sin())))
}

/// The steps of an arc from `from` to `to` degrees, each at most 120 degrees, as (end, middle) angles.
fn arc_steps(from: f64, to: f64) -> Vec<(f64, f64)> {
    let sweep = to - from;
    let n = (sweep.abs() / 120.0).ceil().max(1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few steps of a sweep of at most a turn")]
    let count = n as usize;
    (1..=count)
        .map(|k| {
            #[allow(clippy::cast_precision_loss, reason = "a few steps")]
            let (end, middle) = (from + sweep * k as f64 / n, from + sweep * (k as f64 - 0.5) / n);
            (end, middle)
        })
        .collect()
}

/// A band of the ring between the shares `inner` and `outer` of the half box, from `from` to `to` degrees anticlockwise; a whole disc's sector where `inner` is 0.
pub(in crate::stencil) fn band(inner: f64, outer: f64, from: f64, to: f64) -> Path {
    let start = on_ring(outer, from);
    let mut path = Path::from(start.0, start.1);
    for (end, middle) in arc_steps(from, to) {
        path = path.arc(on_ring(outer, end), on_ring(outer, middle), f("Width/Height"));
    }
    if inner <= 0.0 {
        return path.line(w(0.5), h(0.5)).line(on_ring(outer, from).0, on_ring(outer, from).1);
    }
    let back = on_ring(inner, to);
    path = path.line(back.0, back.1);
    for (end, middle) in arc_steps(to, from) {
        path = path.arc(on_ring(inner, end), on_ring(inner, middle), f("Width/Height"));
    }
    path.line(on_ring(outer, from).0, on_ring(outer, from).1)
}

/// An arrow bent round the ring: a band between `inner` and `outer` from `from` to `to` degrees that ends in an arrowhead, whose barbs stand `wide` outside the band at `to` and whose tip is
/// `ahead` degrees further on, on the band's middle. One closed outline, so that it is filled and stroked as one arrow.
pub(in crate::stencil) fn arrow_band(inner: f64, outer: f64, wide: f64, from: f64, to: f64, ahead: f64) -> Path {
    let tip = to + if to < from { -ahead } else { ahead };
    let start = on_ring(outer, from);
    let mut path = Path::from(start.0, start.1);
    for (end, middle) in arc_steps(from, to) {
        path = path.arc(on_ring(outer, end), on_ring(outer, middle), f("Width/Height"));
    }
    let barb = on_ring(outer + wide, to);
    let point = on_ring((inner + outer) / 2.0, tip);
    let other = on_ring(inner - wide, to);
    let back = on_ring(inner, to);
    path = path.line(barb.0, barb.1).line(point.0, point.1).line(other.0, other.1).line(back.0, back.1);
    for (end, middle) in arc_steps(to, from) {
        path = path.arc(on_ring(inner, end), on_ring(inner, middle), f("Width/Height"));
    }
    path.line(on_ring(outer, from).0, on_ring(outer, from).1)
}

/// A whole ring between the shares `inner` and `outer` of the half box: two half bands that fill and draw no line, and the two circles that draw it; the oval where `inner` is 0.
pub(in crate::stencil) fn ring(inner: f64, outer: f64) -> Vec<Path> {
    let circle = |r: f64| {
        let (lo, hi) = (tidy(0.5 - 0.5 * r), tidy(0.5 + 0.5 * r));
        oval(lo, lo, hi, hi)
    };
    if inner <= 0.0 {
        return vec![circle(outer)];
    }
    vec![band(inner, outer, 0.0, 180.0).unlined(), band(inner, outer, 180.0, 360.0).unlined(), circle(outer).open(), circle(inner).open()]
}

/// A member whose words run upward: turned a quarter, its text block as long as the member is high.
pub(in crate::stencil) fn upright(member: Member) -> Member {
    member
        .cell("TxtAngle", diacraft_doc::Cell::with_formula("PI()/2", None))
        .cell("TxtWidth", diacraft_doc::Cell::with_formula("Height", None).with_unit("IN"))
        .cell("TxtHeight", diacraft_doc::Cell::with_formula("Width", None).with_unit("IN"))
}

/// A box in our depth effect over the part `frame` of the group's box: the front face in its lower left, a top and a side face a share `depth` of the part deep. Three members
/// filled with tints and shades of `colour`, the front last.
pub(in crate::stencil) fn block(name_front: &'static str, depth: f64, colour: &str, frame: (f64, f64, f64, f64)) -> [Member; 3] {
    let d = depth;
    let (x0, y0, x1, y1) = frame;
    let inside = |(a, b, c, e): (f64, f64, f64, f64)| (x0 + a * (x1 - x0), y0 + b * (y1 - y0), x0 + c * (x1 - x0), y0 + e * (y1 - y0));
    let top = filled(
        part("Top", inside((0.0, 1.0 - d, 1.0, 1.0)), vec![poly(&[(0.0, 0.0), (1.0 - d, 0.0), (1.0, 1.0), (d, 1.0)])]),
        &format!("TINT({colour},35)"),
    );
    let side = filled(
        part("Side", inside((1.0 - d, 0.0, 1.0, 1.0)), vec![poly(&[(0.0, 0.0), (1.0, d), (1.0, 1.0), (0.0, 1.0 - d)])]),
        &format!("SHADE({colour},30)"),
    );
    let front = filled(part(name_front, inside((0.0, 0.0, 1.0 - d, 1.0 - d)), vec![rect(0.0, 0.0, 1.0, 1.0)]), colour);
    [top, side, front]
}

/// Cells of a grid: the box `(x0, y0)` to `(x1, y1)` of the cell in row `row` and column `col` of a grid of `rows` by `cols` over the box `frame`, with a `gap` share between cells.
pub(in crate::stencil) fn cell_of(frame: (f64, f64, f64, f64), rows: usize, cols: usize, row: usize, col: usize, gap: f64) -> (f64, f64, f64, f64) {
    let (x0, y0, x1, y1) = frame;
    #[allow(clippy::cast_precision_loss, reason = "a grid of a few cells")]
    let (cw, ch) = ((x1 - x0) / cols as f64, (y1 - y0) / rows as f64);
    #[allow(clippy::cast_precision_loss, reason = "a grid of a few cells")]
    let (cx, cy) = (x0 + col as f64 * cw, y1 - (row as f64 + 1.0) * ch);
    (tidy(cx + gap / 2.0), tidy(cy + gap / 2.0), tidy(cx + cw - gap / 2.0), tidy(cy + ch - gap / 2.0))
}

/// A member whose words a handle of its own moves (`Controls.Row_1` of the member, which its text pin reads): the label drag the specs measure on a selected member
/// The handle starts at the middle of the member.
pub(in crate::stencil) fn label_handle(mut member: Member) -> Member {
    member.text_handle = Some(("Width*0.5", "Height*0.5".to_owned()));
    member
}

/// A fixed length of `inches` on the master's paper in a formula of the top shape: times the factor a drop beyond the range of eight writes, so that it is as long on paper.
pub(in crate::stencil) fn fixed(inches: f64) -> String {
    crate::stencil::family_general::figure::mm(inches * 25.4)
}

/// The same in a formula of a member, whose factor is its group's.
pub(in crate::stencil) fn fixed_in_member(inches: f64) -> String {
    crate::stencil::family_general::figure::mm_member(inches * 25.4)
}

/// The most `Geometry` sections the window reads of one shape (its scene's outline): a member draws at most this many paths, so that the window's outline of it is what the page draws.
pub(in crate::stencil) const PATHS_PER_MEMBER: usize = 8;

/// Members over the frame `frame` that draw `paths` between them, [`PATHS_PER_MEMBER`] at most each, named in turn from `names` (the last name is reused past the list).
pub(in crate::stencil) fn in_chunks(names: &[&'static str], frame: &[String; 4], paths: Vec<Path>) -> Vec<Member> {
    let mut out = Vec::new();
    let mut rest = paths;
    while !rest.is_empty() {
        let tail = rest.split_off(rest.len().min(PATHS_PER_MEMBER));
        let name = names.get(out.len()).or(names.last()).copied().unwrap_or("Part");
        out.push(framed(name, frame.clone(), rest));
        rest = tail;
    }
    out
}
