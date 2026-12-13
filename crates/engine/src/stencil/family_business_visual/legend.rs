//! Our own drawing of Legend Shapes (M18): 23 small marks and the Legend box.
//!
//! * M8, M12: a mark's one control handle stands at its bottom-left corner and glues to a connection point of another shape: a drag that ends on one makes the mark
//!   ride on it (`MasterSpec::control_drag_writes`, `hooks::legend`). A mark holds `User.visLegendShape` 2, and the Legend box 1.
//! * The Legend box is a heading, a subtitle and the three column headings as members; the rows it lists of the marks on its page are not built yet (`docs/gaps.md`).

use diacraft_doc::Cell;

use super::build::Figure;
use super::kit::{self, filled, oval, part, poly, rect, star, words};
use super::spec::Extra;
use crate::stencil::family_general::figure::{E, Facts, UserValue};

/// The fill of the marks that are signs rather than figures: a strong accent.
fn strong(n: usize) -> String {
    kit::accent(n)
}

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    if id == "legend.legend" {
        legend_box(fig);
        return;
    }
    fig.pen.user("visLegendShape", UserValue::Number(E::N(2.0)));
    let solid = |colour: &str| Cell::with_formula(colour, None);
    match id {
        "legend.to-do" => {
            fig.pen.member(part("Box", (0.0, 0.0, 1.0, 1.0), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.2)]));
            fig.pen.member(filled(part("Inside", (0.14, 0.14, 0.86, 0.86), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.15)]), "RGB(255,255,255)"));
        }
        "legend.task" => {
            fig.pen.member(filled(part("Board", (0.0, 0.0, 1.0, 0.92), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.12)]), &strong(3)));
            fig.pen.member(filled(part("Paper", (0.12, 0.08, 0.88, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(255,255,255)"));
            fig.pen.member(filled(part("Clip", (0.3, 0.78, 0.7, 1.0), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.3)]), "RGB(128,128,128)"));
            fig.pen.member(part(
                "Rules",
                (0.22, 0.2, 0.78, 0.6),
                vec![kit::polyline(&[(0.0, 1.0), (1.0, 1.0)]), kit::polyline(&[(0.0, 0.0), (0.7, 0.0)])],
            ));
        }
        "legend.done" => {
            fig.pen.member(part("Box", (0.0, 0.0, 1.0, 1.0), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.2)]));
            fig.pen.member(filled(part("Inside", (0.14, 0.14, 0.86, 0.86), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.15)]), "RGB(255,255,255)"));
            fig.pen.member(filled(
                part("Tick", (0.18, 0.18, 0.86, 0.86), vec![poly(&[(0.0, 0.5), (0.18, 0.62), (0.4, 0.3), (0.86, 1.0), (1.0, 0.86), (0.4, 0.0)])]),
                &strong(4),
            ));
        }
        "legend.needs-follow-up" => {
            fig.pen.member(filled(part("Pole", (0.12, 0.0, 0.22, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(96,96,96)"));
            fig.pen.member(filled(
                part("Flag", (0.22, 0.45, 1.0, 1.0), vec![poly(&[(0.0, 0.0), (1.0, 0.1), (0.7, 0.5), (1.0, 0.95), (0.0, 1.0)])]),
                &strong(2),
            ));
        }
        "legend.delete" => {
            fig.pen.path(poly(&[
                (0.0, 0.15),
                (0.15, 0.0),
                (0.5, 0.35),
                (0.85, 0.0),
                (1.0, 0.15),
                (0.65, 0.5),
                (1.0, 0.85),
                (0.85, 1.0),
                (0.5, 0.65),
                (0.15, 1.0),
                (0.0, 0.85),
                (0.35, 0.5),
            ]));
            fig.pen.set("FillForegnd", solid(&strong(2)));
        }
        "legend.do-not-do" => {
            fig.pen.path(oval(0.0, 0.0, 1.0, 1.0));
            fig.pen.path(oval(0.14, 0.14, 0.86, 0.86));
            fig.pen.path(poly(&[(0.2, 0.28), (0.28, 0.2), (0.8, 0.72), (0.72, 0.8)]));
            fig.pen.set("FillForegnd", solid(&strong(2)));
        }
        "legend.priority-1" | "legend.priority-2" | "legend.priority-3" => {
            fig.pen.path(oval(0.0, 0.0, 1.0, 1.0));
            let (shade, digit) = match id {
                "legend.priority-1" => (strong(2), "1"),
                "legend.priority-2" => (kit::tint(2, 35), "2"),
                _ => (kit::tint(2, 65), "3"),
            };
            fig.pen.set("FillForegnd", solid(&shade));
            fig.pen.words(digit);
            fig.pen.text_points(9.0);
        }
        "legend.high-importance" | "legend.low-importance" => {
            let up = [(0.5, 1.0), (1.0, 0.55), (0.68, 0.55), (0.68, 0.0), (0.32, 0.0), (0.32, 0.55), (0.0, 0.55)];
            let points: Vec<(f64, f64)> = if id == "legend.high-importance" { up.to_vec() } else { up.iter().map(|(x, y)| (*x, 1.0 - y)).collect() };
            fig.pen.path(poly(&points));
            fig.pen.set("FillForegnd", solid(&strong(if id == "legend.high-importance" { 2 } else { 1 })));
        }
        "legend.important" => {
            fig.pen.path(poly(&[(0.1, 1.0), (0.9, 1.0), (0.72, 0.32), (0.28, 0.32)]));
            fig.pen.path(oval(0.18, 0.0, 0.82, 0.2));
            fig.pen.set("FillForegnd", solid(&strong(2)));
        }
        "legend.star" => {
            fig.pen.path(star(5, 0.42));
            fig.pen.set("FillForegnd", solid(&strong(3)));
        }
        "legend.idea" => {
            fig.pen.member(filled(part("Bulb", (0.1, 0.25, 0.9, 0.78), vec![oval(0.0, 0.0, 1.0, 1.0)]), &strong(3)));
            fig.pen.member(filled(part("Base", (0.3, 0.05, 0.7, 0.28), vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(128,128,128)"));
            fig.pen.member(part(
                "Rays",
                (0.0, 0.8, 1.0, 1.0),
                vec![kit::polyline(&[(0.1, 0.0), (0.0, 1.0)]), kit::polyline(&[(0.5, 0.1), (0.5, 1.0)]), kit::polyline(&[(0.9, 0.0), (1.0, 1.0)])],
            ));
        }
        "legend.question" => {
            fig.pen.path(oval(0.0, 0.2, 1.0, 0.8));
            fig.pen.set("FillForegnd", solid(&strong(1)));
            fig.pen.words("?");
            fig.pen.text_points(9.0);
        }
        "legend.information" => {
            fig.pen.member(filled(part("Disc", (0.0, 0.0, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0)]), &strong(1)));
            fig.pen.member(filled(
                part("Letter", (0.4, 0.15, 0.6, 0.85), vec![rect(0.0, 0.0, 1.0, 0.62), oval(0.0, 0.78, 1.0, 1.0)]),
                "RGB(255,255,255)",
            ));
        }
        "legend.note" => {
            fig.pen.member(filled(
                part("Page", (0.1, 0.0, 0.9, 1.0), vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.75), (0.75, 1.0), (0.0, 1.0)])]),
                "RGB(255,255,255)",
            ));
            fig.pen.member(filled(part("Fold", (0.7, 0.75, 0.9, 1.0), vec![poly(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)])]), "RGB(200,200,200)"));
            fig.pen.member(part(
                "Lines",
                (0.25, 0.2, 0.75, 0.6),
                vec![kit::polyline(&[(0.0, 1.0), (1.0, 1.0)]), kit::polyline(&[(0.0, 0.5), (1.0, 0.5)]), kit::polyline(&[(0.0, 0.0), (0.7, 0.0)])],
            ));
        }
        "legend.meeting" => {
            for (name, x0) in [("Left", 0.0), ("Right", 0.5)] {
                fig.pen.member(filled(
                    part(name, (x0, 0.0, x0 + 0.5, 1.0), vec![oval(0.25, 0.55, 0.75, 1.0), kit::rounded(0.05, 0.0, 0.95, 0.5, 0.25)]),
                    &strong(1),
                ));
            }
        }
        "legend.time" => {
            fig.pen.member(filled(part("Face", (0.0, 0.0, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0)]), "RGB(255,255,255)"));
            fig.pen.member(part("Hands", (0.0, 0.0, 1.0, 1.0), vec![kit::polyline(&[(0.5, 0.85), (0.5, 0.5), (0.75, 0.5)])]));
        }
        "legend.attention" => {
            fig.pen.member(filled(
                part(
                    "Bell",
                    (0.1, 0.15, 0.9, 0.95),
                    vec![poly(&[(0.0, 0.0), (1.0, 0.0), (0.85, 0.2), (0.8, 0.75), (0.5, 1.0), (0.2, 0.75), (0.15, 0.2)])],
                ),
                &strong(3),
            ));
            fig.pen.member(filled(part("Clapper", (0.38, 0.0, 0.62, 0.18), vec![oval(0.0, 0.0, 1.0, 1.0)]), &strong(3)));
        }
        "legend.warning" => {
            fig.pen.member(filled(part("Sign", (0.0, 0.0, 1.0, 1.0), vec![poly(&[(0.0, 0.05), (1.0, 0.05), (0.5, 0.95)])]), &strong(3)));
            fig.pen.member(filled(part("Mark", (0.45, 0.15, 0.55, 0.72), vec![rect(0.0, 0.3, 1.0, 1.0), rect(0.0, 0.0, 1.0, 0.15)]), "RGB(0,0,0)"));
        }
        "legend.good" | "legend.bad" => {
            let thumb = [(0.0, 0.0), (0.3, 0.0), (0.3, 0.55), (0.0, 0.55)];
            let hand = [(0.32, 0.0), (0.9, 0.0), (1.0, 0.5), (0.62, 0.55), (0.68, 0.95), (0.55, 1.0), (0.32, 0.55)];
            let turn = |points: &[(f64, f64)]| -> Vec<(f64, f64)> {
                if id == "legend.bad" { points.iter().map(|(x, y)| (*x, 1.0 - y)).collect() } else { points.to_vec() }
            };
            let colour = strong(if id == "legend.good" { 4 } else { 2 });
            fig.pen.member(filled(part("Cuff", (0.0, 0.0, 1.0, 1.0), vec![poly(&turn(&thumb))]), &colour));
            fig.pen.member(filled(part("Hand", (0.0, 0.0, 1.0, 1.0), vec![poly(&turn(&hand))]), &colour));
        }
        _ => {
            fig.pen.path(oval(0.0, 0.0, 1.0, 1.0));
        }
    }
    // A sign whose words are its digit or its mark stands level with no margin.
    if matches!(id, "legend.priority-1" | "legend.priority-2" | "legend.priority-3" | "legend.question") {
        for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            fig.pen.number(side, 0.0);
        }
    }
}

/// The Legend box: its heading, its subtitle and the headings of its columns (M4, M18).
fn legend_box(fig: &mut Figure) {
    fig.pen.user("visLegendShape", UserValue::Number(E::N(1.0)));
    for (name, on) in [("visShowSubtitle", true), ("visShowCount", true), ("visShowHeaders", true)] {
        fig.pen.user(name, UserValue::Flag(on));
    }
    fig.pen.member(part("Frame", (0.0, 0.0, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]));
    fig.pen.member(words(part("Symbol", (0.0, 0.42, 0.29, 0.62), vec![rect(0.0, 0.0, 1.0, 1.0)]), "Symbol", 8.0));
    fig.pen.member(words(part("Count", (0.29, 0.42, 0.54, 0.62), vec![rect(0.0, 0.0, 1.0, 1.0)]), "Count", 8.0));
    fig.pen.member(words(part("Description", (0.54, 0.42, 1.0, 0.62), vec![rect(0.0, 0.0, 1.0, 1.0)]), "Description", 8.0));
    fig.pen.member(words(part("Subtitle", (0.0, 0.62, 1.0, 0.8), vec![kit::unpainted()]), "Legend Subtitle", 8.0));
    let heading = words(filled(part("Legend", (0.0, 0.8, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 60)), "Legend", 12.0);
    fig.text_member(heading);
}
