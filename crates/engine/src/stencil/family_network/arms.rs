//! **The backbones' arms** (and M8 of Ethernet and Ring network, and the 3-D files' backbones and Cloud): each of the shape's
//! "Connect To Network Device" control handles is one arm, a straight line from the backbone to the handle, a run of the one section the arms share. While the handle lies on the
//! backbone, or where the drop puts it, the arm runs from its place on the backbone to the same place and draws nothing (the arms lie folded on drop); dragged out, it is a line from the nearest place of the bar, or of the ring towards the handle, to the handle; **dropped on a shape, it glues to that shape's centre** and
//! follows it when the shape moves (ours, from the documented use: "drag a control handle out to a device and drop it on the middle of the device shape").
//!
//! The glue is a drag law of the master's own (`hooks::arms`): the handle's cells read the other shape's centre through `LOCTOLOC`, so a recalculation carries it. A drop on
//! no shape is the generic drag.

use super::super::family_general::figure::{E, Facts, Path, Pen, Seg};
use super::kit::{self, WHOLE, oval, rect};
use crate::stencil::network::glyphs;

/// Draws a backbone (the bar of Ethernet, the ring of Ring network, the 3-D files' Cloud) and one arm for each of its "Connect To Network Device" handles: the handles come first in
/// the `Control` section.
pub(super) fn draw(local: &str, facts: &Facts, arms: usize, p: &mut Pen) {
    let three_d = facts.id.contains("-3d.");
    let body = if three_d && local != "cloud" { kit::block(p) } else { WHOLE };
    let round = local != "ethernet";
    match local {
        "ethernet" => p.path(rect(body, 0.0, 0.2, 1.0, 0.8)),
        "cloud" => kit::glyph(p, glyphs::cloud(), glyphs::CLOUD, WHOLE, facts.metric_inches()),
        _ => p.path(oval(body, 0.5, 0.5, 0.45, 0.45).open()),
    }
    // The arms are the runs of one section: a section each would pass the catalogue's cap of 64 sections. A folded arm runs from its place on the backbone to the same place: no line.
    let mut segs = Vec::with_capacity(arms.saturating_mul(2));
    for at in 0..arms.min(facts.handles.len()) {
        let (x, y) = (p.hx(at), p.hy(at));
        let (from_x, from_y, folded) = if round {
            // The place towards the handle on the ring as it is drawn (0.45 of the body each way, in the body's own middle), or on the ellipse of the box for the Cloud.
            let reach = if local == "cloud" { 0.5 } else { 0.45 };
            let n = crate::stencil::number_text;
            let (cx, cy) = (n(body.sx(0.5)), n(body.sy(0.5)));
            let (rx, ry) = (n(body.sx(0.5 + reach) - body.sx(0.5)), n(body.sy(0.5 + reach) - body.sy(0.5)));
            let angle = format!("ATAN2(({y}-Height*{cy})/MAX(Height*{ry},0.0001),({x}-Width*{cx})/MAX(Width*{rx},0.0001))");
            (
                format!("Width*{cx}+Width*{rx}*COS({angle})"),
                format!("Height*{cy}+Height*{ry}*SIN({angle})"),
                format!("(({x}-Width*{cx})/MAX(Width*{rx},0.0001))^2+(({y}-Height*{cy})/MAX(Height*{ry},0.0001))^2<1"),
            )
        } else {
            // The place of the bar nearest the handle along it.
            (format!("MIN(MAX({x},0),Width)"), "Height*0.5".to_owned(), format!("AND({x}>=0,{x}<=Width,{y}>=0,{y}<=Height)"))
        };
        // Where the drop puts it (M8) the arm lies folded too: a handle the drop places off the bar draws nothing until it is drawn out.
        let (hx, hy) = facts.handles.get(at).map_or((0.5, 0.5), |h| (h.x, h.y));
        let placed =
            format!("AND(ABS({x}-Width*{})<0.000001,ABS({y}-Height*{})<0.000001)", crate::stencil::number_text(hx), crate::stencil::number_text(hy));
        let shut = format!("OR({placed},{folded})");
        segs.push(Seg::Move(E::F(from_x.clone()), E::F(from_y.clone())));
        segs.push(Seg::Line(E::F(format!("IF({shut},{from_x},{x})")), E::F(format!("IF({shut},{from_y},{y})"))));
    }
    if !segs.is_empty() {
        p.path(Path { segs, fill: false, stroke: true, hidden: None });
    }
}
