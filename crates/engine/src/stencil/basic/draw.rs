//! **Our own geometry of the 58 Basic Shapes**, written from the words about each look in (M18) and from the connection points,
//! handles and locks it records (`facts.rs`). Regular figures are plain trigonometry; every other figure is built here. Nothing is traced from, or measured on, another application's drawing.
//!
//! Every figure that has a handle reads it through a `User` cell that holds it to its limits, so that a handle written beyond the box still draws a figure.

use std::f64::consts::PI;

use super::super::family_general::figure::{E, Path, Pen, UserValue, Z, f, h, mm, w};
use crate::stencil::maths::SameMaths;

/// The corner radius and the cut a rounded or cut rectangle starts with, in millimetres (M12: 4 mm).
const CORNER_MM: f64 = 4.0;

/// How far along the diagonal the middle of a quarter circle is from the corner of the square it rounds: `1 - cos 45`.
const ROUND_MID: f64 = 0.292_893_218_813_452_4;

/// Draws the Basic Shapes master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.24);
    p.text_points(10.0);
    match id {
        "rectangle" | "square" => p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "ellipse" => {
            p.path(Path::full_ellipse());
            p.text_block(0.875, 0.875);
        }
        "circle" => {
            p.path(Path::full_ellipse());
            p.text_block(0.875, 0.75);
        }
        "semi_circle" | "semi_ellipse" => half_disc(p),
        "pointed_oval" => pointed_oval(p),
        "drop" => drop_shape(p),
        "donut" => donut(p),
        "center_drag_circle" => center_drag_circle(p),
        "triangle" => triangle(p),
        "right_triangle" => right_triangle(p),
        "rotated_triangle" => rotated_triangle(p),
        "diamond" => p.path(Path::shares(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])),
        "parallelogram" => parallelogram(p),
        "trapezoid" => trapezoid(p),
        "pentagon" => regular(p, 5, PI / 2.0),
        "hexagon" => regular(p, 6, 0.0),
        "heptagon" => regular(p, 7, PI / 2.0),
        "octagon" => regular(p, 8, PI / 8.0),
        "decagon" => regular(p, 10, 0.0),
        "star_4" => star(p, 4),
        "decorative.star-5" => star(p, 5),
        "decorative.star-6" => star(p, 6),
        "star_7" => star(p, 7),
        "star_16" => star(p, 16),
        "star_24" => star(p, 24),
        "star_32" => star(p, 32),
        "rounded_rectangle"
        | "round_corner_rectangle"
        | "single_round_corner_rectangle"
        | "round_same_side_corner_rectangle"
        | "round_diagonal_corner_rectangle"
        | "snip_corner_rectangle"
        | "single_snip_corner_rectangle"
        | "snip_same_side_corner_rectangle"
        | "snip_diagonal_corner_rectangle"
        | "snip_and_round_single_corner_rectangle"
        | "snip_and_round_corner_rectangle" => cornered(p),
        "cube" => cube(p),
        "can" => can(p),
        "cone" => cone(p),
        "inverted_cone" => inverted_cone(p),
        "pyramid" => pyramid(p),
        "funnel" => funnel(p),
        "frame" => frame(p),
        "frame_corner" => frame_corner(p),
        "l_shape" => l_shape(p),
        "diagonal_stripe" => diagonal_stripe(p),
        "plaque" => plaque(p),
        "decorative.cross" => cross(p),
        "chevron" => chevron(p),
        "gear" => gear(p),
        "no_symbol" => no_symbol(p),
        "left_parenthesis" => parenthesis(p, false),
        "right_parenthesis" => parenthesis(p, true),
        "left_brace" => brace(p, false),
        "right_brace" => brace(p, true),
        // A master with no drawing stays empty, and the catalogue's own tests fail it.
        _ => {}
    }
}

/// `MIN(MAX(<value>,<least>),<most>)`.
fn held(value: &str, least: &str, most: &str) -> String {
    format!("MIN(MAX({value},{least}),{most})")
}

/// Half an ellipse on the bottom edge of the box, one member.
fn half_disc(p: &mut Pen) {
    let arc = Path::from(Z, Z).line(w(1.0), Z).arc((Z, Z), (w(0.5), h(1.0)), f("Width*0.5/Height"));
    p.member(super::super::family_general::figure::Member::new("Arc", vec![arc]));
}

/// Two arcs that meet at the top and the bottom; the handle holds the left arc's middle and mirrors it on the right.
fn pointed_oval(p: &mut Pen) {
    p.handle_at(0, Z, h(0.5));
    p.user("Bulge", UserValue::Length(f(held(&p.hx(0), "0", "Width*0.45"))));
    // A circular arc while the box is taller than wide, and a flatter ellipse when it is wider, so that it never bows past the box.
    let ratio = f("MAX(1,Width/Height*0.8)");
    let path = Path::from(w(0.5), Z).arc((w(0.5), h(1.0)), (f("User.Bulge"), h(0.5)), ratio.clone()).arc(
        (w(0.5), Z),
        (f("Width-User.Bulge"), h(0.5)),
        ratio,
    );
    p.path(path);
    p.point_at(0, f("User.Bulge"), h(0.5));
    p.point_at(3, f("Width-User.Bulge"), h(0.5));
}

/// A drop: a round body that narrows to a point at the top, its lower half half an ellipse about a third up the box.
fn drop_shape(p: &mut Pen) {
    let side = f("Width/Height");
    let path = Path::from(w(0.5), h(1.0))
        .arc((w(1.0), h(0.32)), (w(0.8), h(0.68)), side.clone())
        .arc((Z, h(0.32)), (w(0.5), Z), f("Width/Height*1.5625"))
        .arc((w(0.5), h(1.0)), (w(0.2), h(0.68)), side);
    p.path(path);
}

/// A ring: an ellipse and a concentric hole the handle sizes.
fn donut(p: &mut Pen) {
    p.handle_at(0, w(0.3), h(0.5));
    p.user("Inner", UserValue::Length(f(held(&format!("Width*0.5-{}", p.hx(0)), "Width*0.02", "Width*0.49"))));
    p.path(Path::full_ellipse());
    p.path(Path::ellipse((w(0.5), h(0.5)), f("User.Inner"), f("User.Inner*Height/Width")));
}

/// A circle about the begin point whose radius is the distance to the end point.
fn center_drag_circle(p: &mut Pen) {
    p.path(Path::ellipse((Z, Z), w(1.0), w(1.0)));
    let radius = p.facts.vector_mm.map_or(0.0, |(x, y)| x.same_hypot(y) / 25.4);
    for (i, mark) in p.facts.points.iter().enumerate() {
        if radius > 0.0 {
            p.point_at(i, w(mark.x / radius), w(mark.y / radius));
        }
    }
}

/// An isosceles triangle on the bottom edge whose apex the handle slides along the top.
fn triangle(p: &mut Pen) {
    p.handle_at(0, w(0.5), h(1.0));
    p.user("Apex", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (f("User.Apex"), h(1.0))]));
    p.point_at(3, f("User.Apex"), h(1.0));
}

/// A triangle on the bottom edge whose third corner the handle slides along the top.
fn right_triangle(p: &mut Pen) {
    p.handle_at(0, Z, h(1.0));
    p.user("Apex", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (f("User.Apex"), h(1.0))]));
    p.point_at(0, f("(Width+User.Apex)*0.5"), h(0.5));
    p.point_at(1, f("User.Apex"), h(1.0));
}

/// A triangle on the right edge whose apex the handle slides up and down the left edge.
fn rotated_triangle(p: &mut Pen) {
    p.handle_at(0, Z, h(0.5));
    p.user("Apex", UserValue::Length(f(held(&p.hy(0), "0", "Height"))));
    p.path(Path::polygon(vec![(w(1.0), Z), (w(1.0), h(1.0)), (Z, f("User.Apex"))]));
    p.point_at(1, Z, f("User.Apex"));
}

/// A parallelogram whose slant the handle sets.
fn parallelogram(p: &mut Pen) {
    p.handle_at(0, w(0.1), h(1.0));
    p.user("Offset", UserValue::Length(f(held(&p.hx(0), "0", "Width*0.9"))));
    p.path(Path::polygon(vec![(Z, Z), (f("Width-User.Offset"), Z), (w(1.0), h(1.0)), (f("User.Offset"), h(1.0))]));
    p.point_at(0, f("User.Offset*0.5"), h(0.5));
    p.point_at(1, f("Width-User.Offset*0.5"), h(0.5));
    p.point_at(2, f("(Width-User.Offset)*0.5"), Z);
    p.point_at(3, f("(Width+User.Offset)*0.5"), h(1.0));
}

/// A trapezoid on the bottom edge whose top the handle insets.
fn trapezoid(p: &mut Pen) {
    p.handle_at(0, w(0.1), h(1.0));
    p.user("Inset", UserValue::Length(f(held(&p.hx(0), "0", "Width*0.45"))));
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (f("Width-User.Inset"), h(1.0)), (f("User.Inset"), h(1.0))]));
    p.point_at(0, f("User.Inset*0.5"), h(0.5));
    p.point_at(1, f("Width-User.Inset*0.5"), h(0.5));
}

/// The corners of a regular polygon of `n` sides whose first is at `start` radians, as shares of a box that its height fills. `width_fills` stretches the width too (the figures that fill
/// their box on both sides).
fn corners(n: u32, start: f64, fill_width: bool) -> Vec<(f64, f64)> {
    let unit: Vec<(f64, f64)> = (0..n).map(|k| start + 2.0 * PI * f64::from(k) / f64::from(n)).map(|a| (a.same_cos(), a.same_sin())).collect();
    let span = |of: fn(&(f64, f64)) -> f64| {
        let low = unit.iter().map(of).fold(f64::INFINITY, f64::min);
        let high = unit.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
        (low, high)
    };
    let (bottom, top) = span(|p| p.1);
    let (left, right) = span(|p| p.0);
    let tall = top - bottom;
    let broad = if fill_width { right - left } else { tall };
    let middle = if fill_width { (right + left) / 2.0 } else { 0.0 };
    let share = |v: f64| (v * 1.0e4).round() / 1.0e4;
    unit.iter().map(|(x, y)| (share(0.5 + (x - middle) / broad), share((y - bottom) / tall))).collect()
}

/// A regular polygon: the pentagon, hexagon and heptagon keep their height and let their sides leave the box; the octagon and the decagon fill their box.
fn regular(p: &mut Pen, n: u32, start: f64) {
    let points = corners(n, start, n >= 8);
    p.path(Path::shares(&points));
}

/// A star of `n` points about the middle of the box whose inner corners the handle sets.
fn star(p: &mut Pen, n: u32) {
    let step = PI / f64::from(n);
    // The first inner corner is half a step clockwise of the top.
    let first = PI / 2.0 - step;
    // The inner radius the master starts with: its first inner corner is at the height the tester read, 0.65 for few points and 0.9 for many.
    let start_height = p.facts.handles.first().map_or(0.65, |handle| handle.y);
    let inner = (start_height - 0.5) / first.same_sin();
    let most = 0.5 * step.same_cos();
    p.handle_at(0, w(0.5 + inner * first.same_cos()), h(start_height));
    // The inner radius as a share of the box, from the handle's height.
    p.user("Inner", UserValue::Number(f(held(&format!("({}-Height*0.5)/Height/{}", p.hy(0), n9(first.same_sin())), "0.01", &n9(most)))));
    let mut ring = Vec::new();
    for k in 0..n {
        let outer = PI / 2.0 - 2.0 * step * f64::from(k);
        let round = |v: f64| (v * 1.0e4).round() / 1.0e4;
        ring.push((w(round(0.5 + 0.5 * outer.same_cos())), h(round(0.5 + 0.5 * outer.same_sin()))));
        let angle = outer - step;
        let x = f(format!("Width*0.5+Width*User.Inner*{}", n9(angle.same_cos())));
        let y = f(format!("Height*0.5+Height*User.Inner*{}", n9(angle.same_sin())));
        // The connection points are the outer and the inner corners in turn.
        p.point_at(2 * k as usize + 1, x.clone(), y.clone());
        ring.push((x, y));
    }
    p.path(Path::polygon(ring));
}

/// A number as a formula holds it, to nine places.
fn n9(v: f64) -> String {
    super::super::number_text(v)
}

/// The four corners of a rounded or cut rectangle, in the order of the spec's handles.
const CORNERS: [&str; 4] = ["TopLeft", "TopRight", "BotLeft", "BotRight"];

/// The `User` rows that say whether each corner is cut.
const SNIP_ROWS: [&str; 4] = ["CTypeTopLeftSnip", "CTypeTopRightSnip", "CTypeBotLeftSnip", "CTypeBotRightSnip"];

/// The text of the corner's `User` value the spec records, if it does.
fn recorded(p: &Pen, name: &str) -> Option<&'static str> {
    p.facts.user.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

fn flag(p: &Pen, name: &str) -> bool {
    recorded(p, name) == Some("TRUE")
}

/// A rectangle whose corners are rounded or cut, each by its own handle, with the locks that tie the sizes together.
fn cornered(p: &mut Pen) {
    // The size each corner starts with: 4 mm where the spec records it, and 0 for a square corner.
    let starts: Vec<bool> = CORNERS.iter().map(|c| recorded(p, &format!("{c}Offset")).is_some_and(|v| v.starts_with("4.0000"))).collect();
    let snips: Vec<bool> = SNIP_ROWS.iter().map(|row| flag(p, row)).collect();
    let (horizontal, vertical, diagonal) = (flag(p, "CornerLockHoriz"), flag(p, "CornerLockVert"), flag(p, "CornerLockDiag"));
    let length = |on: bool| if on { mm(CORNER_MM) } else { "0".to_owned() };
    let places: [(E, E); 4] = [
        (f(length(starts.first() == Some(&true))), h(1.0)),
        (f(format!("Width-{}", length(starts.get(1) == Some(&true)))), h(1.0)),
        (f(length(starts.get(2) == Some(&true))), Z),
        (f(format!("Width-{}", length(starts.get(3) == Some(&true)))), Z),
    ];
    for (i, (x, y)) in places.into_iter().enumerate() {
        p.handle_at(i, x, y);
    }
    let limit = "MIN(Width,Height)*0.5";
    let own = [
        held(&p.hx(0), "0", limit),
        held(&format!("Width-{}", p.hx(1)), "0", limit),
        held(&p.hx(2), "0", limit),
        held(&format!("Width-{}", p.hx(3)), "0", limit),
    ];
    // The size each corner takes: the top right one leads, and a lock ties a corner to the one before it in this order. Across a diagonal lock the corner whose handle shows leads its
    // pair: the bottom ones where only theirs shows.
    let shows = |at: usize| p.facts.handles.get(at).is_some_and(|handle| !handle.hidden);
    let (bottom_left_leads, bottom_right_leads) = (shows(2) && !shows(1), shows(3) && !shows(0));
    let top_right = if bottom_left_leads { format!("IF(User.CornerLockDiag,{},{})", own[2], own[1]) } else { own[1].clone() };
    p.user("TopRightOffset", UserValue::Length(f(top_right)));
    let across = if bottom_right_leads { format!("IF(User.CornerLockDiag,{},{})", own[3], own[0]) } else { own[0].clone() };
    p.user("TopLeftOffset", UserValue::Length(f(format!("IF(User.CornerLockHoriz,User.TopRightOffset,{across})"))));
    let bottom_right = if bottom_right_leads { own[3].clone() } else { format!("IF(User.CornerLockDiag,User.TopLeftOffset,{})", own[3]) };
    p.user("BotRightOffset", UserValue::Length(f(format!("IF(User.CornerLockVert,User.TopRightOffset,{bottom_right})"))));
    let tied = format!(
        "IF(User.CornerLockHoriz,User.BotRightOffset,IF(User.CornerLockVert,User.TopLeftOffset,IF(User.CornerLockDiag,User.TopRightOffset,{})))",
        own[2]
    );
    let bottom_left = if bottom_left_leads { format!("IF(User.CornerLockDiag,{},{tied})", own[2]) } else { tied };
    p.user("BotLeftOffset", UserValue::Length(f(bottom_left)));
    for (row, snip) in SNIP_ROWS.into_iter().zip(snips) {
        p.user(row, UserValue::Flag(snip));
    }
    p.user("CornerLockHoriz", UserValue::Flag(horizontal));
    p.user("CornerLockVert", UserValue::Flag(vertical));
    p.user("CornerLockDiag", UserValue::Flag(diagonal));
    p.tick("Lock Corners Horizontally", "User.CornerLockHoriz");
    p.tick("Lock Corners Vertically", "User.CornerLockVert");
    p.tick("Lock Corners Diagonally", "User.CornerLockDiag");

    // The offset of each corner and the share of it the middle of its arc is from the corner: a half for a cut (a straight line), `1 - cos 45` for a quarter circle.
    let sizes: Vec<String> = CORNERS.iter().map(|c| format!("User.{c}Offset")).collect();
    let parts: Vec<String> = sizes.iter().zip(SNIP_ROWS).map(|(size, row)| format!("{size}*IF(User.{row},0.5,{})", n9(ROUND_MID))).collect();
    let [tl, tr, bl, br] = <[String; 4]>::try_from(sizes).unwrap_or_default();
    let [ptl, ptr, pbl, pbr] = <[String; 4]>::try_from(parts).unwrap_or_default();
    // Anticlockwise from the left end of the bottom edge.
    let path = Path::from(f(bl.clone()), Z)
        .line(f(format!("Width-{br}")), Z)
        .arc((w(1.0), f(br.clone())), (f(format!("Width-{pbr}")), f(pbr.clone())), E::N(1.0))
        .line(w(1.0), f(format!("Height-{tr}")))
        .arc((f(format!("Width-{tr}")), h(1.0)), (f(format!("Width-{ptr}")), f(format!("Height-{ptr}"))), E::N(1.0))
        .line(f(tl.clone()), h(1.0))
        .arc((Z, f(format!("Height-{tl}"))), (f(ptl.clone()), f(format!("Height-{ptl}"))), E::N(1.0))
        .line(Z, f(bl.clone()))
        .arc((f(bl), Z), (f(pbl.clone()), f(pbl.clone())), E::N(1.0));
    p.path(path);
    // The corner points sit where the corner's middle is: connection points 5 to 8 are the top left, top right, bottom left and bottom right.
    p.point_at(4, f(ptl.clone()), f(format!("Height-{ptl}")));
    p.point_at(5, f(format!("Width-{ptr}")), f(format!("Height-{ptr}")));
    p.point_at(6, f(pbl.clone()), f(pbl));
    p.point_at(7, f(format!("Width-{pbr}")), f(pbr));
}

/// A box seen from the front and above to the right: the front face is the group, the top and side faces are members in a lighter and a darker tint.
fn cube(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, Z, h(0.8));
    p.user("Depth", UserValue::Length(f(held(&format!("Height-{}", p.hy(0)), "0", "MIN(Width,Height)*0.5"))));
    let d = "User.Depth";
    p.path(Path::polygon(vec![
        (Z, Z),
        (f(format!("Width-{d}")), Z),
        (f(format!("Width-{d}")), f(format!("Height-{d}"))),
        (Z, f(format!("Height-{d}"))),
    ]));
    let g = "Sheet.5!User.Depth";
    let top = Path::polygon(vec![
        (Z, f(format!("Height-{g}"))),
        (f(format!("Width-{g}")), f(format!("Height-{g}"))),
        (w(1.0), h(1.0)),
        (f(g.to_owned()), h(1.0)),
    ]);
    let side = Path::polygon(vec![
        (f(format!("Width-{g}")), Z),
        (w(1.0), f(g.to_owned())),
        (w(1.0), h(1.0)),
        (f(format!("Width-{g}")), f(format!("Height-{g}"))),
    ]);
    p.member(Member::new("Top", vec![top]).tinted(35));
    p.member(Member::new("Side", vec![side]).tinted(-20));
    // The words stand on the front face, from the bottom left corner (M6); the face grows as the depth shrinks.
    for (name, value) in [("TxtPinX", "0"), ("TxtPinY", "0"), ("TxtLocPinX", "0"), ("TxtLocPinY", "0")] {
        p.length(name, value);
    }
    p.length("TxtWidth", format!("Width-{d}"));
    p.length("TxtHeight", format!("Height-{d}"));
    p.point_at(0, Z, f(format!("(Height-{d})*0.5")));
    p.point_at(1, f(format!("Width-{d}")), f(format!("(Height-{d})*0.5")));
    p.point_at(2, w(1.0), f(format!("({d}+Height)*0.5")));
    p.point_at(3, f(format!("({d}+Width)*0.5")), h(1.0));
    p.point_at(4, f(format!("(Width-{d})*0.5")), Z);
    p.point_at(5, f(format!("(Width-{d})*0.5")), f(format!("Height-{d}")));
}

/// A cylinder standing up: the body is the group, the top face a member.
fn can(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, w(0.5), h(0.8));
    p.user("Rim", UserValue::Length(f(held(&format!("(Height-{})*0.5", p.hy(0)), "Height*0.01", "Height*0.4"))));
    let ratio = f("Width*0.5/User.Rim");
    let body = Path::from(Z, f("Height-User.Rim"))
        .line(Z, f("User.Rim"))
        .arc((w(1.0), f("User.Rim")), (w(0.5), Z), ratio.clone())
        .line(w(1.0), f("Height-User.Rim"))
        .arc((Z, f("Height-User.Rim")), (w(0.5), h(1.0)), ratio);
    p.path(body);
    p.members_over();
    let face = Path::ellipse((w(0.5), f("Height-Sheet.5!User.Rim")), w(0.5), f("Sheet.5!User.Rim"));
    p.member(Member::new("Top", vec![face]).tinted(25));
    p.point_at(4, w(0.5), f("Height-User.Rim*2"));
}

/// A cone on an elliptical base, whose apex and base depth the two handles set.
fn cone(p: &mut Pen) {
    p.handle_at(0, w(0.5), Z);
    p.handle_at(1, w(0.5), h(1.0));
    p.user("Base", UserValue::Length(f(held(&format!("Height*0.15-{}", p.hy(0)), "Height*0.01", "Height*0.4"))));
    p.user("Apex", UserValue::Length(f(held(&p.hx(1), "0", "Width"))));
    let ratio = f("Width*0.5/User.Base");
    p.path(
        Path::from(f("User.Apex"), h(1.0))
            .line(w(1.0), h(0.15))
            .arc((Z, h(0.15)), (w(0.5), f("Height*0.15-User.Base")), ratio)
            .line(f("User.Apex"), h(1.0)),
    );
    p.point_at(0, w(0.5), f("Height*0.15-User.Base"));
    p.point_at(1, f("User.Apex"), h(1.0));
}

/// A cone standing on its point under an elliptical top face: the body is the group, the face a member.
fn inverted_cone(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, w(0.499), Z);
    p.handle_at(1, w(0.5), h(1.0));
    p.user("Apex", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    p.user("Face", UserValue::Length(f(held(&format!("{}-Height*0.88", p.hy(1)), "Height*0.01", "Height*0.4"))));
    let ratio = f("Width*0.5/User.Face");
    p.path(
        Path::from(f("User.Apex"), Z).line(w(1.0), h(0.88)).arc((Z, h(0.88)), (w(0.5), f("Height*0.88-User.Face")), ratio).line(f("User.Apex"), Z),
    );
    p.members_over();
    let face = Path::ellipse((w(0.5), h(0.88)), w(0.5), f("Sheet.5!User.Face"));
    p.member(Member::new("Top", vec![face]).tinted(25));
    p.point_at(0, f("User.Apex"), Z);
    p.point_at(1, w(0.5), f("Height*0.88+User.Face"));
}

/// A square pyramid seen from the front and to one side: two faces in different tints.
fn pyramid(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, w(0.276), h(1.0));
    p.user("Apex", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    p.path(Path::polygon(vec![(Z, h(0.2)), (w(0.572), Z), (f("User.Apex"), h(1.0))]));
    let side = Path::polygon(vec![(w(0.572), Z), (w(1.0), h(0.3287)), (f("Sheet.5!User.Apex"), h(1.0))]);
    p.member(Member::new("Side", vec![side]).tinted(-20));
    p.point_at(3, f("User.Apex"), h(1.0));
}

/// A funnel: the body and its mouth are members.
fn funnel(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, w(0.5), h(1.0));
    p.user("Mouth", UserValue::Length(f(held(&format!("{}-Height*0.88", p.hy(0)), "Height*0.01", "Height*0.4"))));
    let g = "Sheet.5!User.Mouth";
    let ratio = f(format!("Width*0.5/{g}"));
    let body = Path::from(Z, h(0.88)).line(w(0.38), h(0.3)).line(w(0.38), Z).line(w(0.62), Z).line(w(0.62), h(0.3)).line(w(1.0), h(0.88)).arc(
        (Z, h(0.88)),
        (w(0.5), f(format!("Height*0.88-{g}"))),
        ratio,
    );
    let mouth = Path::ellipse((w(0.5), h(0.88)), w(0.5), f(g.to_owned()));
    p.member(Member::new("Body", vec![body]));
    p.member(Member::new("Mouth", vec![mouth]).tinted(25));
    p.point_at(0, w(0.5), f("Height*0.88+User.Mouth"));
}

/// A rectangle with a rectangular hole.
fn frame(p: &mut Pen) {
    p.handle_at(0, f(mm(3.0)), h(1.0));
    p.user("Thickness", UserValue::Length(f(held(&p.hx(0), "0", "MIN(Width,Height)*0.45"))));
    let t = "User.Thickness";
    p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
    p.path(Path::polygon(vec![
        (f(t), f(t)),
        (f(format!("Width-{t}")), f(t)),
        (f(format!("Width-{t}")), f(format!("Height-{t}"))),
        (f(t), f(format!("Height-{t}"))),
    ]));
}

/// A corner piece of a frame along the left and top edges, its ends mitred.
fn frame_corner(p: &mut Pen) {
    p.handle_at(0, f(mm(3.0)), h(1.0));
    p.user("Thickness", UserValue::Length(f(held(&p.hx(0), "0", "MIN(Width,Height)*0.45"))));
    let t = "User.Thickness";
    p.path(Path::polygon(vec![
        (Z, Z),
        (f(t), f(t)),
        (f(t), f(format!("Height-{t}"))),
        (f(format!("Width-{t}")), f(format!("Height-{t}"))),
        (w(1.0), h(1.0)),
        (Z, h(1.0)),
    ]));
    p.point_at(1, f(t), h(0.5));
    p.point_at(2, f(format!("{t}*0.5")), f(format!("{t}*0.5")));
    p.point_at(4, w(0.5), f(format!("Height-{t}")));
    p.point_at(5, f(format!("Width-{t}*0.5")), f(format!("Height-{t}*0.5")));
}

/// An L of an upright arm on the left and a lying arm at the bottom.
fn l_shape(p: &mut Pen) {
    p.handle_at(0, w(0.2), h(1.0));
    p.handle_at(1, Z, h(0.2));
    p.user("Upright", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    p.user("Lying", UserValue::Length(f(held(&p.hy(1), "0", "Height"))));
    let (a, b) = ("User.Upright", "User.Lying");
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (w(1.0), f(b)), (f(a), f(b)), (f(a), h(1.0)), (Z, h(1.0))]));
    p.point_at(1, f(a), h(0.6));
    p.point_at(3, w(0.6), f(b));
    p.point_at(4, f(format!("{a}*0.5")), h(1.0));
    p.point_at(5, w(1.0), f(format!("{b}*0.5")));
}

/// A strip across the top left corner.
fn diagonal_stripe(p: &mut Pen) {
    p.handle_at(0, Z, h(0.2));
    p.user("Strip", UserValue::Length(f(held(&p.hy(0), "0", "Height"))));
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), h(1.0)), (f("Width-User.Strip*Width/Height"), h(1.0)), (Z, f("User.Strip"))]));
    p.point_at(0, Z, f("User.Strip*0.5"));
    p.point_at(2, f("Width-User.Strip*Width/Height*0.5"), h(1.0));
    p.point_at(3, f("(Width-User.Strip*Width/Height)*0.5"), f("(Height+User.Strip)*0.5"));
}

/// A rectangle whose corners are scooped out by quarter circles.
fn plaque(p: &mut Pen) {
    p.handle_at(0, f(mm(4.0)), h(1.0));
    p.user("Scoop", UserValue::Length(f(held(&p.hx(0), "0", "MIN(Width,Height)*0.45"))));
    let r = "User.Scoop";
    // The middle of a scoop is the point of a quarter circle about the corner.
    let mid = format!("{r}*{}", n9((PI / 4.0).same_cos()));
    let ratio = E::N(1.0);
    let path = Path::from(f(r), Z)
        .line(f(format!("Width-{r}")), Z)
        .arc((w(1.0), f(r)), (f(format!("Width-{mid}")), f(mid.clone())), ratio.clone())
        .line(w(1.0), f(format!("Height-{r}")))
        .arc((f(format!("Width-{r}")), h(1.0)), (f(format!("Width-{mid}")), f(format!("Height-{mid}"))), ratio.clone())
        .line(f(r), h(1.0))
        .arc((Z, f(format!("Height-{r}"))), (f(mid.clone()), f(format!("Height-{mid}"))), ratio.clone())
        .line(Z, f(r))
        .arc((f(r), Z), (f(mid.clone()), f(mid)), ratio);
    p.path(path);
}

/// Two bars of equal thickness crossing in the middle; the upright bar's handle is on top, and the lying bar's is used when the bars scale apart.
fn cross(p: &mut Pen) {
    p.handle_at(0, Z, f(format!("Height*0.5-{}", mm(3.0))));
    p.handle_at(1, f(format!("Width*0.5-{}", mm(3.0))), Z);
    p.user("LockBars", UserValue::Flag(true));
    p.user("Upright", UserValue::Length(f(held(&format!("Width*0.5-{}", p.hx(1)), "0", "Width*0.5"))));
    p.user(
        "Lying",
        UserValue::Length(f(format!(
            "IF(User.LockBars,MIN(User.Upright,Height*0.5),{})",
            held(&format!("Height*0.5-{}", p.hy(0)), "0", "Height*0.5")
        ))),
    );
    let (a, b) = ("User.Upright", "User.Lying");
    let (left, right) = (format!("Width*0.5-{a}"), format!("Width*0.5+{a}"));
    let (low, high) = (format!("Height*0.5-{b}"), format!("Height*0.5+{b}"));
    p.path(Path::polygon(vec![
        (f(left.clone()), Z),
        (f(right.clone()), Z),
        (f(right.clone()), f(low.clone())),
        (w(1.0), f(low.clone())),
        (w(1.0), f(high.clone())),
        (f(right.clone()), f(high.clone())),
        (f(right), h(1.0)),
        (f(left.clone()), h(1.0)),
        (f(left.clone()), f(high.clone())),
        (Z, f(high)),
        (Z, f(low.clone())),
        (f(left), f(low)),
    ]));
    p.tick("Scale Bars Independently", "NOT(User.LockBars)");
}

/// An arrow-like band with a notch on the left and a point on the right.
fn chevron(p: &mut Pen) {
    p.handle_at(0, w(0.5), h(1.0));
    p.user("Top", UserValue::Length(f(held(&p.hx(0), "0", "Width"))));
    let (top, notch) = ("User.Top", "Width-User.Top");
    p.path(Path::polygon(vec![(Z, Z), (f(top), Z), (w(1.0), h(0.5)), (f(top), h(1.0)), (Z, h(1.0)), (f(notch), h(0.5))]));
    p.point_at(0, f(format!("{top}*0.5")), Z);
    p.point_at(1, f(format!("{top}*0.5")), h(1.0));
    p.point_at(3, f(notch), h(0.5));
}

/// A toothed wheel with a round hole.
fn gear(p: &mut Pen) {
    use super::super::family_general::figure::Member;
    p.handle_at(0, w(0.769), h(0.5));
    p.user("Hole", UserValue::Length(f(held(&format!("{}-Width*0.5", p.hx(0)), "Width*0.05", "Width*0.34"))));
    // Eight teeth, at every 45 degrees, each a flat tip: the tip of a tooth on an axis reaches the box, and a diagonal tip reaches the points the spec records.
    let half_tip = 11.0_f64.to_radians();
    let half_root = 17.0_f64.to_radians();
    let root = 0.38;
    let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let at = |angle: f64, radius: f64| (w(round(0.5 + radius * angle.same_cos())), h(round(0.5 + radius * angle.same_sin())));
    let mut outline = Vec::new();
    for tooth in 0..8_u32 {
        let middle = PI / 4.0 * f64::from(tooth);
        // The tip stands at 0.5 on an axis and 0.495 on a diagonal, which are the places of the spec's connection points.
        let tip = if tooth % 2 == 0 { 0.5 } else { 0.4950 };
        outline.push(at(middle - half_root, root));
        outline.push(at(middle - half_tip, tip / half_tip.same_cos()));
        outline.push(at(middle + half_tip, tip / half_tip.same_cos()));
        outline.push(at(middle + half_root, root));
    }
    let teeth = Path::polygon(outline);
    let hole = Path::ellipse((w(0.5), h(0.5)), f("Sheet.5!User.Hole"), f("Sheet.5!User.Hole*Height/Width"));
    p.member(Member::new("Wheel", vec![teeth, hole]));
}

/// A ring with a bar from the top left to the bottom right: the outline and the two openings are paths of one shape.
fn no_symbol(p: &mut Pen) {
    p.handle_at(0, w(0.2), h(0.5));
    p.user("Band", UserValue::Number(f(held(&format!("{}/Width", p.hx(0)), "0.02", "0.3"))));
    p.user("Ring", UserValue::Number(f("0.5-User.Band")));
    // Half the bar's width across, and the angle either side of the diagonal at which the bar meets the ring.
    p.user("Turn", UserValue::Number(f("ACOS(MIN(User.Band*0.5/User.Ring,0.999))")));
    p.path(Path::full_ellipse());
    for side in [1.0, -1.0] {
        let diagonal = if side > 0.0 { PI / 4.0 } else { PI * 5.0 / 4.0 };
        let point = |angle: String| (f(format!("Width*(0.5+User.Ring*COS({angle}))")), f(format!("Height*(0.5+User.Ring*SIN({angle}))")));
        let from = point(format!("{}-User.Turn", n9(diagonal)));
        let to = point(format!("{}+User.Turn", n9(diagonal)));
        let via = point(n9(diagonal));
        p.path(Path::from(from.0.clone(), from.1.clone()).arc(to, via, f("Width/Height")).line(from.0, from.1));
    }
}

/// A curved stroke bowing out to one side, as tall as the box.
#[allow(
    clippy::approx_constant,
    reason = "the middle of each quarter arc is written to four places in the formula, as the catalogue's stamps hold it"
)]
fn parenthesis(p: &mut Pen, mirrored: bool) {
    let side = if mirrored { w(1.0) } else { Z };
    p.handle_at(0, side.clone(), h(0.9));
    p.user("Curl", UserValue::Length(f(held(&format!("Height-{}", p.hy(0)), "Height*0.01", "Height*0.5"))));
    let end = if mirrored { Z } else { w(1.0) };
    let via_x = if mirrored { w(0.7071) } else { w(0.2929) };
    let ratio = f("Width/User.Curl");
    let path = Path::from(end.clone(), h(1.0))
        .arc((side.clone(), f("Height-User.Curl")), (via_x.clone(), f(format!("Height-User.Curl*{}", n9(ROUND_MID)))), ratio.clone())
        .line(side.clone(), f("User.Curl"))
        .arc((end, Z), (via_x, f(format!("User.Curl*{}", n9(ROUND_MID)))), ratio)
        .open();
    p.path(path);
    // The upper and lower points stand below and above the curls, as the spec records them at the start.
    p.point_at(0, side.clone(), f("Height-User.Curl*1.8"));
    p.point_at(2, side, f("User.Curl*1.8"));
}

/// A curly brace as tall as the box; its point is on the outer edge at the height the second handle sets.
fn brace(p: &mut Pen, mirrored: bool) {
    let (inner, outer, end) = if mirrored { (w(0.5), w(1.0), Z) } else { (w(0.5), Z, w(1.0)) };
    p.handle_at(0, inner.clone(), h(0.9));
    p.handle_at(1, outer.clone(), h(0.5));
    p.user("Point", UserValue::Length(f(held(&p.hy(1), "Height*0.1", "Height*0.9"))));
    p.user("Curl", UserValue::Length(f(held(&format!("Height-{}", p.hy(0)), "Height*0.01", "MIN(User.Point,Height-User.Point)*0.5"))));
    // How far across the box a quarter circle's middle is, from the side its arc starts at.
    let (near, far) = if mirrored { (0.1464, 0.8536) } else { (0.8536, 0.1464) };
    let ratio = f("Width*0.5/User.Curl");
    let drop = n9(ROUND_MID);
    // The upper and lower points stand below and above the curls, and the middle one where the point is.
    p.point_at(0, inner.clone(), f("Height-User.Curl*1.8"));
    p.point_at(1, inner.clone(), f("User.Point"));
    p.point_at(2, inner.clone(), f("User.Curl*1.8"));
    let path = Path::from(end.clone(), h(1.0))
        .arc((inner.clone(), f("Height-User.Curl")), (w(near), f(format!("Height-User.Curl*{drop}"))), ratio.clone())
        .line(inner.clone(), f("User.Point+User.Curl"))
        .arc((outer.clone(), f("User.Point")), (w(far), f(format!("User.Point+User.Curl*{drop}"))), ratio.clone())
        .arc((inner.clone(), f("User.Point-User.Curl")), (w(far), f(format!("User.Point-User.Curl*{drop}"))), ratio.clone())
        .line(inner, f("User.Curl"))
        .arc((end, Z), (w(near), f(format!("User.Curl*{drop}"))), ratio)
        .open();
    p.path(path);
}
