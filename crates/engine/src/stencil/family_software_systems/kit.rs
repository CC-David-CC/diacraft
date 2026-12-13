//! Small drawing words the family's figures are written in: rectangles, polygons, lines, circles, a page with a folded corner, a cylinder and a cloud, all in
//! shares of the box of the sheet that draws them, so that a resize reshapes the figure. They are DiaCraft's own figures.

use std::f64::consts::TAU;

use diacraft_doc::Cell;

use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{E, Member, Path, f, h, w};
use crate::stencil::maths::SameMaths;

/// A closed rectangle from `(x0, y0)` to `(x1, y1)`, in shares of the box.
pub(in crate::stencil) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    Path::shares(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// A closed polygon through shares of the box.
pub(in crate::stencil) fn poly(points: &[(f64, f64)]) -> Path {
    Path::shares(points)
}

/// An open line through shares of the box.
pub(in crate::stencil) fn line(points: &[(f64, f64)]) -> Path {
    let mut rest = points.iter();
    let Some((x, y)) = rest.next() else { return Path::from(E::N(0.0), E::N(0.0)).open() };
    let mut path = Path::from(w(*x), h(*y));
    for (px, py) in rest {
        path = path.line(w(*px), h(*py));
    }
    path.open()
}

/// An open line through places that are expressions.
pub(in crate::stencil) fn line_e(points: Vec<(E, E)>) -> Path {
    let mut rest = points.into_iter();
    let Some((x, y)) = rest.next() else { return Path::from(E::N(0.0), E::N(0.0)).open() };
    let mut path = Path::from(x, y);
    for (px, py) in rest {
        path = path.line(px, py);
    }
    path.open()
}

/// The ellipse about `(cx, cy)` with the half axes `rx` and `ry`, in shares of the box.
pub(in crate::stencil) fn oval(cx: f64, cy: f64, rx: f64, ry: f64) -> Path {
    Path::ellipse((w(cx), h(cy)), w(rx), h(ry))
}

/// The outline of a page with its top right corner folded, in the box `(x0, y0)` to `(x1, y1)`; the fold is `k` of the page's width.
pub(in crate::stencil) fn page(x0: f64, y0: f64, x1: f64, y1: f64, k: f64) -> Vec<Path> {
    let fold = (x1 - x0) * k;
    let fy = fold * 1.2;
    vec![poly(&[(x0, y0), (x1, y0), (x1, y1 - fy), (x1 - fold, y1), (x0, y1)]), line(&[(x1 - fold, y1), (x1 - fold, y1 - fy), (x1, y1 - fy)])]
}

/// Lines of text on a page: `n` lines between `x0` and `x1`, from `top` down to `bottom`.
pub(in crate::stencil) fn text_lines(x0: f64, x1: f64, top: f64, bottom: f64, n: usize) -> Vec<Path> {
    let n = n.max(1);
    let step = if n == 1 { 0.0 } else { (top - bottom) / (n - 1) as f64 };
    (0..n).map(|k| line(&[(x0, top - step * k as f64), (x1, top - step * k as f64)])).collect()
}

/// A cylinder in the box `(x0, y0)` to `(x1, y1)` whose ellipses are `depth` of the box's height deep: the body, closed, and the front of the top ellipse.
pub(in crate::stencil) fn cylinder(x0: f64, y0: f64, x1: f64, y1: f64, depth: f64) -> Vec<Path> {
    let cx = (x0 + x1) / 2.0;
    let ry = depth * (y1 - y0) / 2.0;
    let top = y1 - ry;
    let bottom = y0 + ry;
    let ratio = f(format!("Width*{}/(Height*{})", crate::stencil::number_text((x1 - x0) / 2.0), crate::stencil::number_text(ry)));
    vec![
        Path::from(w(x0), h(top))
            .line(w(x0), h(bottom))
            .arc((w(x1), h(bottom)), (w(cx), h(y0)), ratio.clone())
            .line(w(x1), h(top))
            .arc((w(x0), h(top)), (w(cx), h(y1)), ratio.clone())
            .line(w(x0), h(top)),
        Path::from(w(x0), h(top)).arc((w(x1), h(top)), (w(cx), h(top - ry)), ratio).open(),
    ]
}

/// A cloud of `n` round bulges round the ellipse that fills the box `(x0, y0)` to `(x1, y1)`.
pub(in crate::stencil) fn cloud(x0: f64, y0: f64, x1: f64, y1: f64, n: usize) -> Path {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (rx, ry) = ((x1 - x0) / 2.0 * 0.86, (y1 - y0) / 2.0 * 0.78);
    let n = n.max(3);
    let at = |k: usize| {
        let a = TAU * k as f64 / n as f64;
        (cx + rx * a.same_cos(), cy + ry * a.same_sin())
    };
    let (sx, sy) = at(0);
    let mut path = Path::from(w(sx), h(sy));
    for k in 0..n {
        let (bx, by) = at(k + 1);
        // The bulge's top: the middle of the chord pushed out from the middle of the cloud.
        let mid = TAU * (k as f64 + 0.5) / n as f64;
        let bulge = 1.0 + (TAU / n as f64 / 2.0).same_sin() * 0.9;
        let (vx, vy) = (cx + rx * bulge * mid.same_cos(), cy + ry * bulge * mid.same_sin());
        path = path.arc((w(bx), h(by)), (w(vx), h(vy)), E::N(1.0));
    }
    path.line(w(sx), h(sy))
}

/// A member of the group over the box `(x0, y0)` to `(x1, y1)` of the group's own box, in shares.
pub(in crate::stencil) fn member_in(name: &'static str, paths: Vec<Path>, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Member {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let n = crate::stencil::number_text;
    let frame = [
        format!("{g}!Width*{}", n((x0 + x1) / 2.0)),
        format!("{g}!Height*{}", n((y0 + y1) / 2.0)),
        format!("{g}!Width*{}", n(x1 - x0)),
        format!("{g}!Height*{}", n(y1 - y0)),
    ];
    Member { frame: Some(frame), ..Member::new(name, paths) }
}

/// A member's fill of a colour of its own.
pub(in crate::stencil) fn filled(member: Member, rgb: (u8, u8, u8)) -> Member {
    member
        .cell("FillForegnd", Cell::with_formula(&format!("RGB({},{},{})", rgb.0, rgb.1, rgb.2), None))
        .cell("FillPattern", Cell::with_formula("1", None))
}

/// A member's line pattern (2 a dash).
pub(in crate::stencil) fn dashed(member: Member) -> Member {
    member.cell("LinePattern", Cell::with_formula("2", None))
}

/// The cell of the group's `name`, as a member's formula reads it.
pub(in crate::stencil) fn group(name: &str) -> String {
    format!("Sheet.{MASTER_SHAPE_ID}!{name}")
}
