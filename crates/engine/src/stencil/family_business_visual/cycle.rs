//! Our own drawing of Cycle Diagram Shapes (M18): bands of rings, arrows chasing round a circle, nested and
//! touching circles.

use super::build::Figure;
use super::kit::{self, band, filled, oval, part, poly, ring, star_points, tint};
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member};
use crate::stencil::maths::SameMaths;

/// A member over the whole box that draws `paths` in a tint of the accent `n`.
fn whole(name: &'static str, paths: Vec<crate::stencil::family_general::figure::Path>, n: usize) -> Member {
    filled(part(name, (0.0, 0.0, 1.0, 1.0), paths), &tint(n, 40))
}

/// The arrowhead at the end `to` (in degrees) of a band of a ring between the shares `inner` and `outer` of the half box, pointing on round the ring away from `from`.
fn ring_arrow(inner: f64, outer: f64, from: f64, to: f64) -> crate::stencil::family_general::figure::Path {
    let ahead = if to < from { -10.0 } else { 10.0 };
    let wide = (outer - inner) * 0.35;
    let tip = kit::on_ring((inner + outer) / 2.0, to + ahead);
    let base_out = kit::on_ring(outer + wide, to);
    let base_in = kit::on_ring((inner - wide).max(0.05), to);
    crate::stencil::family_general::figure::Path::polygon(vec![base_out, tip, base_in])
}

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    match id {
        "cycle.circular-arrow" => {
            fig.pen.path(band(0.62, 0.9, 40.0, 320.0));
            fig.pen.path(ring_arrow(0.62, 0.9, 320.0, 40.0));
        }
        "cycle.pie-arc" => fig.pen.path(band(0.62, 0.9, 30.0, 150.0)),
        "cycle.4-phase-circular-motion" => {
            for (n, name) in ["Phase 1", "Phase 2", "Phase 3", "Phase 4"].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "four phases")]
                let from = 90.0 - n as f64 * 90.0;
                fig.pen.member(kit::label_handle(whole(
                    name,
                    vec![band(0.6, 0.95, from - 80.0, from - 5.0), ring_arrow(0.6, 0.95, from - 5.0, from - 80.0)],
                    n + 1,
                )));
            }
        }
        "cycle.6-step-arrow-circle" => {
            let segments: Vec<_> = (0..6)
                .map(|k| {
                    #[allow(clippy::cast_precision_loss, reason = "six steps")]
                    let from = 90.0 - f64::from(k) * 60.0;
                    band(0.55, 0.9, from - 56.0, from - 4.0)
                })
                .collect();
            fig.pen.member(whole("Ring", segments, 1));
            for (k, name) in ["Step 1", "Step 2", "Step 3", "Step 4", "Step 5", "Step 6"].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "six steps")]
                let a = (60.0 - k as f64 * 60.0).to_radians();
                let (cx, cy) = (kit::tidy(0.5 + 0.36 * a.same_cos()), kit::tidy(0.5 + 0.36 * a.same_sin()));
                fig.pen.member(part(name, (cx - 0.09, cy - 0.045, cx + 0.09, cy + 0.045), vec![kit::unpainted()]));
            }
        }
        "cycle.arrow-loop" | "cycle.radial-cycle" => {
            fig.pen.member(part("Ring", (0.0, 0.0, 1.0, 1.0), vec![oval(0.12, 0.12, 0.88, 0.88).open()]));
            let count = if id == "cycle.arrow-loop" { 4 } else { 6 };
            let names = ["Item 1", "Item 2", "Item 3", "Item 4", "Item 5", "Item 6"];
            let places = star_points(count, 90.0, 0.76);
            for (k, (x, y)) in places.iter().enumerate() {
                let r = if count == 4 { 0.13 } else { 0.115 };
                fig.pen.member(filled(
                    part(names.get(k).copied().unwrap_or("Item"), (x - r, y - r, x + r, y + r), vec![oval(0.0, 0.0, 1.0, 1.0)]),
                    &tint(k + 1, 40),
                ));
            }
            if count == 4 {
                for k in 0..4 {
                    #[allow(clippy::cast_precision_loss, reason = "four arrows")]
                    let a = (45.0 - k as f64 * 90.0).to_radians();
                    let (cx, cy) = (kit::tidy(0.5 + 0.38 * a.same_cos()), kit::tidy(0.5 + 0.38 * a.same_sin()));
                    fig.pen.member(filled(
                        part("Arrow", (cx - 0.04, cy - 0.04, cx + 0.04, cy + 0.04), vec![poly(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])]),
                        &kit::accent(1),
                    ));
                }
            }
        }
        "cycle.hexagonal-loop" => {
            let hexagon = || kit::poly(&star_points(6, 0.0, 1.0));
            let w = 0.3;
            let places = [(0.5, 0.5), (0.5, 0.84), (0.79, 0.67), (0.79, 0.33), (0.5, 0.16), (0.21, 0.33), (0.21, 0.67)];
            for (k, (x, y)) in places.iter().enumerate() {
                let name = ["Centre", "Cell 1", "Cell 2", "Cell 3", "Cell 4", "Cell 5", "Cell 6"].get(k).copied().unwrap_or("Cell");
                fig.pen.member(filled(part(name, (x - w / 2.0, y - 0.13, x + w / 2.0, y + 0.13), vec![hexagon()]), &tint(k % 6 + 1, 45)));
            }
        }
        "cycle.radial-diagram" => {
            for (k, (x, y)) in [(0.5, 0.84), (0.84, 0.5), (0.5, 0.16), (0.16, 0.5)].iter().enumerate() {
                let name = ["Item 1", "Item 2", "Item 3", "Item 4"].get(k).copied().unwrap_or("Item");
                fig.pen.member(filled(part(name, (x - 0.16, y - 0.16, x + 0.16, y + 0.16), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(k + 2, 45)));
            }
            fig.pen.member(filled(part("Centre", (0.3, 0.3, 0.7, 0.7), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(1, 25)));
        }
        "cycle.concentric-layer-1" | "cycle.concentric-layer-2" | "cycle.concentric-layer-3" => {
            for path in ring(0.75, 1.0) {
                fig.pen.path(path);
            }
            fig.pen.text_block(0.8, 0.12);
            fig.pen.length("TxtPinY", "Height*0.94");
        }
        "cycle.concentric-center" => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
        "cycle.partial-layer-1" | "cycle.partial-layer-2" | "cycle.partial-layer-3" => {
            // A quarter of a ring whose centre is the box's lower left corner.
            fig.pen.path(quarter(0.62));
        }
        "cycle.partial-layer-4" => fig.pen.path(quarter(0.0)),
        "cycle.target" => {
            for (k, r) in [1.0, 0.745, 0.48, 0.225].into_iter().enumerate() {
                let (lo, hi) = (kit::tidy(0.5 - r / 2.0), kit::tidy(0.5 + r / 2.0));
                let name = ["Ring 1", "Ring 2", "Ring 3", "Centre"].get(k).copied().unwrap_or("Ring");
                fig.pen
                    .member(filled(part(name, (lo, lo, hi, hi), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(1, u8::try_from(15 + k * 20).unwrap_or(60))));
            }
        }
        "cycle.target-segments" | "cycle.2-level-target-segments" => {
            let two = id == "cycle.2-level-target-segments";
            let names = ["Segment 1", "Segment 2", "Segment 3", "Segment 4", "Segment 5", "Segment 6", "Segment 7", "Segment 8"];
            let levels: &[(f64, f64)] = if two { &[(0.7, 1.0), (0.4, 0.7)] } else { &[(0.5, 1.0)] };
            for (level, (inner, outer)) in levels.iter().enumerate() {
                for k in 0..4 {
                    #[allow(clippy::cast_precision_loss, reason = "four quarters")]
                    let from = 90.0 - k as f64 * 90.0;
                    let n = level * 4 + k;
                    fig.pen.member(kit::label_handle(whole(
                        names.get(n).copied().unwrap_or("Segment"),
                        vec![band(*inner, *outer, from - 88.0, from - 2.0)],
                        k + 1,
                    )));
                }
            }
            let r = if two { 0.38 } else { 0.48 };
            let (lo, hi) = (kit::tidy(0.5 - r / 2.0), kit::tidy(0.5 + r / 2.0));
            fig.pen.member(filled(part("Centre", (lo, lo, hi, hi), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(5, 30)));
        }
        "cycle.onion-diagram" => {
            for (k, r) in [1.0, 0.852, 0.705, 0.557, 0.409].into_iter().enumerate() {
                let name = ["Layer 1", "Layer 2", "Layer 3", "Layer 4", "Layer 5"].get(k).copied().unwrap_or("Layer");
                fig.pen.member(kit::label_handle(filled(
                    part(name, (kit::tidy(0.5 - r / 2.0), 0.0, kit::tidy(0.5 + r / 2.0), r), vec![oval(0.0, 0.0, 1.0, 1.0)]),
                    &tint(k + 1, 40),
                )));
            }
        }
        _ => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
    }
}

/// A quarter of a ring (or of a disc where `inner` is 0) whose centre is the lower left corner of the box: shares of the box from that corner.
fn quarter(inner: f64) -> crate::stencil::family_general::figure::Path {
    use crate::stencil::family_general::figure::{Path, h, w};
    let ring = |r: f64, degrees: f64| {
        let a = f64::to_radians(degrees);
        (w(kit::tidy(r * a.same_cos())), h(kit::tidy(r * a.same_sin())))
    };
    let mut path = Path::from(ring(1.0, 0.0).0, ring(1.0, 0.0).1).arc(
        ring(1.0, 90.0),
        ring(1.0, 45.0),
        crate::stencil::family_general::figure::f("Width/Height"),
    );
    if inner > 0.0 {
        path = path.line(ring(inner, 90.0).0, ring(inner, 90.0).1).arc(
            ring(inner, 0.0),
            ring(inner, 45.0),
            crate::stencil::family_general::figure::f("Width/Height"),
        );
    } else {
        path = path.line(w(0.0), h(0.0));
    }
    path.line(ring(1.0, 0.0).0, ring(1.0, 0.0).1)
}
