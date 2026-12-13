//! **Our own geometry of the 28 Blocks DiaCraft's General batch draws**, written from the words about each look in (M18) and from the
//! connection points, handles, locks and menu rows it records (`facts.rs`). The thirteen connectors and lines the stencil shares with Connectors (its places 29 to 41) are that stencil's masters
//! and are not drawn here. Nothing is traced from, or measured on, another application's drawing.

use std::f64::consts::PI;

use diacraft_doc::Cell;

use super::super::figure::{E, Member, Path, Pen, UserValue, Z, f, from_middle, h, mm, w};
use crate::stencil::maths::SameMaths;

/// Draws the Blocks master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.75);
    p.text_points(8.0);
    match id {
        "blocks.box" => p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])),
        "blocks.circle" => p.path(Path::full_ellipse()),
        "blocks.diamond" => {
            p.path(Path::shares(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]));
            p.text_block(0.75, 0.5);
        }
        "blocks.layered-box" => layered_box(p),
        "blocks.3d-box" => box_3d(p),
        "blocks.3d-circle" => circle_3d(p),
        "blocks.button" => button(p),
        "blocks.auto-height-box" => auto_box(p, false),
        "blocks.auto-size-box" => auto_box(p, true),
        "blocks.arrow-box" => arrow_box(p),
        "blocks.double-arrow-box" => double_arrow_box(p),
        "blocks.quad-arrow-box" => quad_arrow_box(p),
        "blocks.1d-single" => block_arrow(p, false),
        "blocks.1d-double" => double_arrow(p),
        "blocks.1d-single-open" => block_arrow(p, true),
        "blocks.2d-single" => block_arrow(p, false),
        "blocks.2d-double" => double_arrow(p),
        "blocks.2d-single-open" => block_arrow(p, true),
        "blocks.curved-arrow" => curved_arrow(p),
        "blocks.open-closed-bar" => open_closed_bar(p),
        "blocks.concentric-layer-1" => concentric_layer(p, 0.035, 0.078),
        "blocks.concentric-layer-2" => concentric_layer(p, 0.047, 0.103),
        "blocks.concentric-layer-3" => concentric_layer(p, 0.071, 0.155),
        "blocks.concentric-center" => p.path(Path::full_ellipse()),
        "blocks.partial-layer-1" | "blocks.partial-layer-2" | "blocks.partial-layer-3" => partial_layer(p, true),
        "blocks.partial-layer-4" => partial_layer(p, false),
        _ => {}
    }
}

fn held(value: &str, least: &str, most: &str) -> String {
    format!("MIN(MAX({value},{least}),{most})")
}

fn n9(v: f64) -> String {
    super::super::super::number_text(v)
}

/// Three equal rectangles, each a step to the right and down behind the one before; the front one takes the text.
fn layered_box(p: &mut Pen) {
    // The front face is at the top left; the spec's text block is centred at 0.43 across and 0.596 up, 0.861 wide and 0.809 high.
    let (front_w, front_h) = (0.861, 0.809);
    for (name, step) in [("Back", 2.0), ("Middle", 1.0), ("Front", 0.0)] {
        let across = (1.0 - front_w) * step / 2.0;
        let down = (1.0 - front_h) * step / 2.0;
        let frame = [
            format!("Sheet.5!Width*{}", n9(across + front_w / 2.0)),
            format!("Sheet.5!Height*{}", n9(1.0 - down - front_h / 2.0)),
            format!("Sheet.5!Width*{}", n9(front_w)),
            format!("Sheet.5!Height*{}", n9(front_h)),
        ];
        let rect = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let mut member = Member::new(name, vec![rect]);
        member.frame = Some(frame);
        if step > 0.0 {
            member = member.tinted(-8 * step as i32);
        }
        p.member(member);
    }
    for (name, value) in [("TxtPinX", "Width*0.43"), ("TxtPinY", "Height*0.596"), ("TxtWidth", "Width*0.861"), ("TxtHeight", "Height*0.809")] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    p.text_points(10.0);
}

/// A front face with a face along the side and along the bottom or top receding the way the handle points, as far as it stands from the corner.
fn box_3d(p: &mut Pen) {
    p.handle_at(0, f(format!("-{}", mm(5.0))), f(format!("-{}", mm(5.0))));
    p.user("DepthX", UserValue::Length(f(held(&p.hx(0), "-Width*0.5", "Width*0.5"))));
    p.user("DepthY", UserValue::Length(f(held(&p.hy(0), "-Height*0.5", "Height*0.5"))));
    let (dx, dy) = ("Sheet.5!User.DepthX", "Sheet.5!User.DepthY");
    let edge_x = format!("IF({dx}<0,0,Width)");
    let edge_y = format!("IF({dy}<0,0,Height)");
    let side = Path::polygon(vec![
        (f(edge_x.clone()), Z),
        (f(format!("{edge_x}+{dx}")), f(dy.to_owned())),
        (f(format!("{edge_x}+{dx}")), f(format!("Height+{dy}"))),
        (f(edge_x), h(1.0)),
    ]);
    let cap = Path::polygon(vec![
        (Z, f(edge_y.clone())),
        (f(dx.to_owned()), f(format!("{edge_y}+{dy}"))),
        (f(format!("Width+{dx}")), f(format!("{edge_y}+{dy}"))),
        (w(1.0), f(edge_y)),
    ]);
    let front = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    p.member(Member::new("Cap", vec![cap]).tinted(-20));
    p.member(Member::new("Side", vec![side]).tinted(-35));
    p.member(Member::new("Front", vec![front]));
}

/// A disc with the side of a short cylinder behind it, reaching the way the handle points.
fn circle_3d(p: &mut Pen) {
    p.handle_at(0, w(0.926), h(0.072));
    // The back face stands a quarter of the way from the middle of the disc to the handle.
    p.user("OffsetX", UserValue::Length(f(format!("({}-Width*0.5)*0.25", p.hx(0)))));
    p.user("OffsetY", UserValue::Length(f(format!("({}-Height*0.5)*0.25", p.hy(0)))));
    p.user("Turn", UserValue::Number(f("ATAN2(User.OffsetY,User.OffsetX)".to_owned())));
    let (ox, oy, turn) = ("Sheet.5!User.OffsetX", "Sheet.5!User.OffsetY", "Sheet.5!User.Turn");
    // The two places the side leaves the discs, a quarter turn either side of the way it recedes: `sign` -1 is on the left of that way, 1 on its right.
    let at = |left: bool, shift: bool| {
        let (a, b) = if left { (format!("-SIN({turn})"), format!("COS({turn})")) } else { (format!("SIN({turn})"), format!("-COS({turn})")) };
        let plus_x = if shift { format!("+{ox}") } else { String::new() };
        let plus_y = if shift { format!("+{oy}") } else { String::new() };
        (f(format!("Width*0.5+Width*0.5*{a}{plus_x}")), f(format!("Height*0.5+Height*0.5*{b}{plus_y}")))
    };
    let (left_near, right_near) = (at(true, false), at(false, false));
    let (left_far, right_far) = (at(true, true), at(false, true));
    let far_tip = (f(format!("Width*0.5+Width*0.5*COS({turn})+{ox}")), f(format!("Height*0.5+Height*0.5*SIN({turn})+{oy}")));
    let near_tip = (f(format!("Width*0.5+Width*0.5*COS({turn})")), f(format!("Height*0.5+Height*0.5*SIN({turn})")));
    let side = Path::from(left_near.0.clone(), left_near.1.clone())
        .line(left_far.0, left_far.1)
        .arc(right_far.clone(), far_tip, f("Width/Height"))
        .line(right_near.0, right_near.1)
        .arc(left_near, near_tip, f("Width/Height"));
    p.member(Member::new("Side", vec![side]).tinted(-25));
    p.member(Member::new("Front", vec![Path::full_ellipse()]));
}

/// A raised button: a bevelled edge round a flat face that holds the text.
fn button(p: &mut Pen) {
    p.handle_at(0, f(mm(4.0)), Z);
    p.user("Bevel", UserValue::Length(f(held(&p.hx(0), "0", "MIN(Width,Height)*0.45"))));
    let b = "Sheet.5!User.Bevel";
    let light = Path::polygon(vec![
        (Z, Z),
        (f(b.to_owned()), f(b.to_owned())),
        (f(b.to_owned()), f(format!("Height-{b}"))),
        (f(format!("Width-{b}")), f(format!("Height-{b}"))),
        (w(1.0), h(1.0)),
        (Z, h(1.0)),
    ]);
    let dark = Path::polygon(vec![
        (Z, Z),
        (w(1.0), Z),
        (w(1.0), h(1.0)),
        (f(format!("Width-{b}")), f(format!("Height-{b}"))),
        (f(format!("Width-{b}")), f(b.to_owned())),
        (f(b.to_owned()), f(b.to_owned())),
    ]);
    let face = Path::polygon(vec![
        (f(b.to_owned()), f(b.to_owned())),
        (f(format!("Width-{b}")), f(b.to_owned())),
        (f(format!("Width-{b}")), f(format!("Height-{b}"))),
        (f(b.to_owned()), f(format!("Height-{b}"))),
    ]);
    let mut label = Member::new("Face", vec![face]);
    label.text = Some("Button");
    // The words keep to the raised face.
    let (face_wide, face_high) = (format!("Width-{b}*2"), format!("Height-{b}*2"));
    for (name, value) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5"), ("TxtWidth", face_wide.as_str()), ("TxtHeight", face_high.as_str())] {
        label = label.cell(name, Cell::with_formula(value, None).with_unit("IN"));
    }
    label = label
        .cell("TxtLocPinX", Cell::with_formula("TxtWidth*0.5", None).with_unit("IN"))
        .cell("TxtLocPinY", Cell::with_formula("TxtHeight*0.5", None).with_unit("IN"))
        .text_size(8.0);
    p.member(label);
    p.member(Member::new("Light edge", vec![light]).tinted(40));
    p.member(Member::new("Dark edge", vec![dark]).tinted(-35));
    p.number("IsTextEditTarget", 0.0);
}

/// A plain rectangle whose height, or whole size, follows its text. A box with no text keeps the size it drops with.
fn auto_box(p: &mut Pen, width_too: bool) {
    p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
    if width_too {
        let width = format!("GUARD(IF(STRSAME(SHAPETEXT(TheText),\"\"),{},MAX({},TEXTWIDTH(TheText))))", mm(32.0), mm(6.0));
        let height = format!("GUARD(IF(STRSAME(SHAPETEXT(TheText),\"\"),{},MAX({},TEXTHEIGHT(TheText,Width))))", mm(14.0), mm(14.0));
        p.set("Width", Cell::with_formula(&width, None).with_unit("IN"));
        p.set("Height", Cell::with_formula(&height, None).with_unit("IN"));
        p.number("LockHeight", 0.0);
    } else {
        let height = format!("GUARD(MAX({},TEXTHEIGHT(TheText,Width)))", mm(20.0));
        p.set("Height", Cell::with_formula(&height, None).with_unit("IN"));
    }
}

/// A rectangle with an arrowhead tab below it.
fn arrow_box(p: &mut Pen) {
    p.handle_at(0, w(0.5), f("Height*0.25".to_owned()));
    p.handle_at(1, w(0.25), f("Height*0.125".to_owned()));
    p.user("Box", UserValue::Length(f(held(&p.hy(0), "Height*0.05", "Height*0.9"))));
    p.user("Head", UserValue::Length(f(held(&format!("Width*0.5-{}", p.hx(1)), "Width*0.02", "Width*0.5"))));
    p.user("HeadBase", UserValue::Length(f(held(&p.hy(1), "Height*0.01", "User.Box"))));
    let (bottom, a, ay) = ("User.Box", "User.Head", "User.HeadBase");
    let shaft = format!("{a}*0.5");
    p.path(Path::polygon(vec![
        (Z, f(bottom)),
        (Z, h(1.0)),
        (w(1.0), h(1.0)),
        (w(1.0), f(bottom)),
        (f(format!("Width*0.5+{shaft}")), f(bottom)),
        (f(format!("Width*0.5+{shaft}")), f(ay)),
        (f(format!("Width*0.5+{a}")), f(ay)),
        (w(0.5), Z),
        (f(format!("Width*0.5-{a}")), f(ay)),
        (f(format!("Width*0.5-{shaft}")), f(ay)),
        (f(format!("Width*0.5-{shaft}")), f(bottom)),
    ]));
    // The words and the side points keep to the box part.
    for (name, value) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "(Height+User.Box)*0.5"), ("TxtWidth", "Width*1"), ("TxtHeight", "Height-User.Box")] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    p.point_at(2, Z, f("(Height+User.Box)*0.5"));
    p.point_at(3, w(1.0), f("(Height+User.Box)*0.5"));
}

/// A rectangle with an arrowhead tab above and below.
fn double_arrow_box(p: &mut Pen) {
    p.handle_at(0, w(0.5), f("Height*0.2262".to_owned()));
    p.handle_at(1, w(0.35), f("Height*0.0762".to_owned()));
    p.user("Box", UserValue::Length(f(held(&p.hy(0), "Height*0.05", "Height*0.45"))));
    p.user("Head", UserValue::Length(f(held(&format!("Width*0.5-{}", p.hx(1)), "Width*0.02", "Width*0.5"))));
    p.user("HeadBase", UserValue::Length(f(held(&p.hy(1), "Height*0.01", "User.Box"))));
    let (b, a, ay) = ("User.Box", "User.Head", "User.HeadBase");
    let shaft = format!("{a}*0.5");
    let (low, high) = (b.to_owned(), format!("Height-{b}"));
    let (low_base, high_base) = (ay.to_owned(), format!("Height-{ay}"));
    p.path(Path::polygon(vec![
        (Z, f(low.clone())),
        (Z, f(high.clone())),
        (f(format!("Width*0.5-{shaft}")), f(high.clone())),
        (f(format!("Width*0.5-{shaft}")), f(high_base.clone())),
        (f(format!("Width*0.5-{a}")), f(high_base.clone())),
        (w(0.5), h(1.0)),
        (f(format!("Width*0.5+{a}")), f(high_base.clone())),
        (f(format!("Width*0.5+{shaft}")), f(high_base)),
        (f(format!("Width*0.5+{shaft}")), f(high.clone())),
        (w(1.0), f(high)),
        (w(1.0), f(low.clone())),
        (f(format!("Width*0.5+{shaft}")), f(low.clone())),
        (f(format!("Width*0.5+{shaft}")), f(low_base.clone())),
        (f(format!("Width*0.5+{a}")), f(low_base.clone())),
        (w(0.5), Z),
        (f(format!("Width*0.5-{a}")), f(low_base.clone())),
        (f(format!("Width*0.5-{shaft}")), f(low_base)),
        (f(format!("Width*0.5-{shaft}")), f(low)),
    ]));
    p.text_block(1.0, 0.548);
    // The words keep to the box part between the two shafts.
    p.length("TxtHeight", format!("Height-{b}*2"));
    p.point_at(2, Z, f(b));
    p.point_at(3, w(1.0), f(b));
    p.point_at(4, Z, f(format!("Height-{b}")));
    p.point_at(5, w(1.0), f(format!("Height-{b}")));
}

/// A middle square with an arrow on each side.
fn quad_arrow_box(p: &mut Pen) {
    p.handle_at(0, f("Width*0.421".to_owned()), f("Height*0.9141".to_owned()));
    p.handle_at(1, w(0.159), f("Height*0.4741".to_owned()));
    p.handle_at(2, f("Width*0.8413".to_owned()), f("Height*0.8348".to_owned()));
    // A side head's length lies on the width and a top head's on the height, and each half width on the other side: both are held to the room of the smaller side, so that two heads
    // never cross.
    p.user("Head", UserValue::Length(f(held(&format!("Width*0.5-{}", p.hx(0)), "Width*0.01", "MIN(Width,Height)*0.5-User.HeadLength"))));
    p.user("HeadLength", UserValue::Length(f(held(&format!("Height-{}", p.hy(0)), "Height*0.01", "MIN(Width,Height)*0.4"))));
    p.user("Shaft", UserValue::Length(f(held(&format!("Height*0.5-{}", p.hy(1)), "Height*0.005", "User.Head"))));
    p.user("HalfBoxX", UserValue::Length(f(held(&format!("{}-Width*0.5", p.hx(2)), "User.Shaft", "Width*0.5-User.HeadLength"))));
    p.user("HalfBoxY", UserValue::Length(f(held(&format!("{}-Height*0.5", p.hy(2)), "User.Shaft", "Height*0.5-User.HeadLength"))));
    let (a, k, s, bx, by) = ("User.Head", "User.HeadLength", "User.Shaft", "User.HalfBoxX", "User.HalfBoxY");
    // The place `across` and `up` from the middle, as formulas: the arrow on the top, then turned a quarter at a time.
    let at = |x: String, y: String| (from_middle(&x, "Width"), from_middle(&y, "Height"));
    let neg = |v: &str| format!("-{v}");
    let zero = "0".to_owned();
    let top = format!("Height*0.5-{k}");
    let side = format!("Width*0.5-{k}");
    let outline = vec![
        at(neg(s), by.to_owned()),
        at(neg(s), top.clone()),
        at(neg(a), top.clone()),
        at(zero.clone(), "Height*0.5".to_owned()),
        at(a.to_owned(), top.clone()),
        at(s.to_owned(), top),
        at(s.to_owned(), by.to_owned()),
        at(bx.to_owned(), by.to_owned()),
        at(bx.to_owned(), s.to_owned()),
        at(side.clone(), s.to_owned()),
        at(side.clone(), a.to_owned()),
        at("Width*0.5".to_owned(), zero.clone()),
        at(side.clone(), neg(a)),
        at(side.clone(), neg(s)),
        at(bx.to_owned(), neg(s)),
        at(bx.to_owned(), neg(by)),
        at(s.to_owned(), neg(by)),
        at(s.to_owned(), format!("-({}-{k})", "Height*0.5")),
        at(a.to_owned(), format!("-({}-{k})", "Height*0.5")),
        at(zero.clone(), "-Height*0.5".to_owned()),
        at(neg(a), format!("-({}-{k})", "Height*0.5")),
        at(neg(s), format!("-({}-{k})", "Height*0.5")),
        at(neg(s), neg(by)),
        at(neg(bx), neg(by)),
        at(neg(bx), neg(s)),
        at(format!("-({side})"), neg(s)),
        at(format!("-({side})"), neg(a)),
        at("-Width*0.5".to_owned(), zero),
        at(format!("-({side})"), a.to_owned()),
        at(format!("-({side})"), s.to_owned()),
        at(neg(bx), s.to_owned()),
        at(neg(bx), by.to_owned()),
    ];
    p.path(Path::polygon(outline));
    p.text_block(0.682, 0.669);
    p.text_points(10.0);
}

/// A thick arrow with a head at the end: a one-dimensional shape from its begin to its end, or a box that points right. An open one leaves its tail with no edge.
fn block_arrow(p: &mut Pen, open: bool) {
    p.user("OpenTail", UserValue::Flag(open));
    // The head is as long as the shape is high, and never more than half its length.
    let g_head = "MIN(Sheet.5!Height*0.75,Sheet.5!Width*0.5)";
    let body = |head: &str| {
        Path::polygon(vec![
            (Z, h(0.25)),
            (f(format!("Width-{head}")), h(0.25)),
            (f(format!("Width-{head}")), Z),
            (w(1.0), h(0.5)),
            (f(format!("Width-{head}")), h(1.0)),
            (f(format!("Width-{head}")), h(0.75)),
            (Z, h(0.75)),
        ])
    };
    let edge = Path::from(Z, h(0.25))
        .line(f(format!("Width-{g_head}")), h(0.25))
        .line(f(format!("Width-{g_head}")), Z)
        .line(w(1.0), h(0.5))
        .line(f(format!("Width-{g_head}")), h(1.0))
        .line(f(format!("Width-{g_head}")), h(0.75))
        .line(Z, h(0.75))
        .open();
    let tail = Path::from(Z, h(0.25)).line(Z, h(0.75)).open().hidden_when("Sheet.5!User.OpenTail");
    p.member(Member::new("Body", vec![body(g_head).unlined()]));
    p.member(Member::new("Edge", vec![edge]));
    p.member(Member::new("Tail", vec![tail]));
}

/// A thick arrow with a head at both ends.
fn double_arrow(p: &mut Pen) {
    let head = "MIN(Height*0.75,Width*0.4)";
    p.path(Path::polygon(vec![
        (Z, h(0.5)),
        (f(head.to_owned()), Z),
        (f(head.to_owned()), h(0.25)),
        (f(format!("Width-{head}")), h(0.25)),
        (f(format!("Width-{head}")), Z),
        (w(1.0), h(0.5)),
        (f(format!("Width-{head}")), h(1.0)),
        (f(format!("Width-{head}")), h(0.75)),
        (f(head.to_owned()), h(0.75)),
        (f(head.to_owned()), h(1.0)),
    ]));
}

/// A thick arrow bending along an arc, its head where the first handle holds it and the bend set by the second.
fn curved_arrow(p: &mut Pen) {
    // The first handle keeps its distance past the right edge and its height in proportion: the tip is at its x less that distance, at two thirds of its height.
    let a = mm(25.0);
    p.handle_at(0, f(format!("Width+{a}")), h(1.5));
    p.handle_at(1, f(format!("Width-{}", mm(35.0 * 0.297))), h(0.5));
    p.user("TipX", UserValue::Length(f(format!("MAX({}-{a},Width*0.2)", p.hx(0)))));
    p.user("TipY", UserValue::Length(f(format!("MAX({}/1.5,Height*0.5)", p.hy(0)))));
    p.user("Bend", UserValue::Length(f(held(&p.hx(1), "Width*0.1", "Width*0.95"))));
    let head = "MIN(Height*0.35,Width*0.25)";
    let thick = "Height*0.35";
    // The outer edge bows up through the bend, from the tail's bottom to the head's lower barb; the inner edge runs back to the tail's top.
    let base_x = format!("User.TipX-{head}");
    let outer_end = (f(base_x.clone()), f(format!("User.TipY-{thick}")));
    let barb_low = (f(base_x.clone()), f(format!("User.TipY-{thick}-{head}*0.4")));
    let tip = (f("User.TipX".to_owned()), f(format!("User.TipY-{thick}*0.5")));
    let barb_high = (f(base_x.clone()), f(format!("User.TipY+{head}*0.4")));
    let inner_start = (f(base_x), f("User.TipY".to_owned()));
    let path = Path::from(Z, Z)
        .arc(outer_end, (f("User.Bend".to_owned()), h(0.15)), E::N(1.0))
        .line(barb_low.0, barb_low.1)
        .line(tip.0, tip.1)
        .line(barb_high.0, barb_high.1)
        .line(inner_start.0, inner_start.1)
        .arc((Z, h(0.35)), (f("User.Bend-Height*0.35".to_owned()), h(0.55)), E::N(1.0))
        .line(Z, Z);
    p.path(path);
}

/// A thick bar whose two ends the menu opens or closes.
fn open_closed_bar(p: &mut Pen) {
    // 3 both closed (the start), 1 the left end open, 2 the right end open, 0 both open.
    p.user("OpenEnd", UserValue::Number(E::N(3.0)));
    let body = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unlined();
    let edges = vec![Path::from(Z, Z).line(w(1.0), Z).open(), Path::from(Z, h(1.0)).line(w(1.0), h(1.0)).open()];
    let end = |x: E, hidden: &str| Path::from(x.clone(), Z).line(x, h(1.0)).open().hidden_when(hidden);
    p.member(Member::new("Body", vec![body]));
    p.member(Member::new("Edges", edges));
    p.member(Member::new("Left end", vec![end(Z, "OR(Sheet.5!User.OpenEnd=0,Sheet.5!User.OpenEnd=1)")]));
    p.member(Member::new("Right end", vec![end(w(1.0), "OR(Sheet.5!User.OpenEnd=0,Sheet.5!User.OpenEnd=2)")]));
    for (label, value) in [("Open Left End Only", 1), ("Open Right End Only", 2), ("Open Both Ends", 0), ("Close Both Ends", 3)] {
        p.tick(label, format!("User.OpenEnd={value}"));
    }
}

/// A ring whose thickness the first handle sets and whose text sits in the ring's top band where the second handle holds it.
fn concentric_layer(p: &mut Pen, text_w: f64, text_h: f64) {
    let thickness = p.facts.handles.first().map_or(0.125, |handle| handle.x);
    let text_at = p.facts.handles.get(1).map_or(0.9, |handle| handle.y);
    p.handle_at(0, f(mm(thickness * p.facts.metric_mm.0)), h(0.5));
    p.handle_at(1, w(0.5), h(text_at));
    p.user("Thickness", UserValue::Length(f(held(&p.hx(0), "Width*0.01", "Width*0.49"))));
    let t = "User.Thickness";
    p.path(Path::full_ellipse());
    p.path(Path::ellipse((w(0.5), h(0.5)), f(format!("Width*0.5-{t}")), f(format!("Height*0.5-{t}*Height/Width"))));
    for (name, value) in [
        ("TxtPinX", p.hx(1)),
        ("TxtPinY", p.hy(1)),
        ("TxtWidth", format!("Width*{}", n9(text_w))),
        ("TxtHeight", format!("Height*{}", n9(text_h))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        p.length(name, value);
    }
    p.point_at(5, w(0.5), f(format!("Height-{t}*Height/Width")));
    p.point_at(6, w(0.5), f(format!("{t}*Height/Width")));
    p.point_at(7, f(format!("Width-{t}")), h(0.5));
    p.point_at(8, f(t.to_owned()), h(0.5));
}

/// A quarter of a ring (or of a disc) drawn from its begin point, the rings' centre; one handle sets the ring's inner edge and the other the slice's angle.
fn partial_layer(p: &mut Pen, ring: bool) {
    let length = p.facts.vector_mm.map_or(0.0, |(x, y)| x.same_hypot(y));
    let angle_handle = if ring { 1 } else { 0 };
    // The outer edge's radius is the length; the ring's handle keeps its distance from the end.
    if ring {
        let thickness = length - p.facts.handles.first().map_or(0.0, |handle| handle.x) * 25.4;
        p.handle_at(0, f(format!("Width-{}", mm(thickness))), Z);
        p.user("Inner", UserValue::Length(f(held(&p.hx(0), "Width*0.01", "Width*0.99"))));
    }
    p.handle_at(angle_handle, Z, w(1.0));
    p.user("Angle", UserValue::Number(f(held(&format!("ATAN2({},{})", p.hy(angle_handle), p.hx(angle_handle)), "0.1", &n9(PI - 0.1)))));
    let (angle, inner) = ("User.Angle", "User.Inner");
    let outer_at = |a: &str| (f(format!("Width*COS({a})")), f(format!("Width*SIN({a})")));
    let inner_at = |a: &str| (f(format!("{inner}*COS({a})")), f(format!("{inner}*SIN({a})")));
    let half = format!("{angle}*0.5");
    let path = if ring {
        Path::from(w(1.0), Z)
            .arc(outer_at(angle), outer_at(&half), E::N(1.0))
            .line(inner_at(angle).0, inner_at(angle).1)
            .arc((f(inner.to_owned()), Z), inner_at(&half), E::N(1.0))
            .line(w(1.0), Z)
    } else {
        Path::from(Z, Z).line(w(1.0), Z).arc(outer_at(angle), outer_at(&half), E::N(1.0)).line(Z, Z)
    };
    p.path(path);
    // The text sits on the middle of the angle: half way across the ring, or half way out on the disc (M6), a block of one size.
    let radius = if ring { format!("({inner}+Width)*0.5") } else { "Width*0.5".to_owned() };
    for (name, value) in [
        ("TxtPinX", format!("{radius}*COS({half})")),
        ("TxtPinY", format!("{radius}*SIN({half})")),
        ("TxtWidth", mm(2.822)),
        ("TxtHeight", mm(6.208)),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        p.length(name, value);
    }
    // The points on the straight edges and at the corners follow the angle.
    let zero = (E::N(0.0), E::N(0.0));
    let places: Vec<(E, E)> = if ring {
        vec![zero, inner_at(angle), outer_at(angle), (w(1.0), Z), (f(inner.to_owned()), Z)]
    } else {
        vec![zero, outer_at(angle), (w(1.0), Z)]
    };
    for (i, (x, y)) in places.into_iter().enumerate() {
        p.point_at(i, x, y);
    }
}
