//! Our own drawing of Marketing Diagrams (M18): matrices, step charts, cycles, bands, curves, nested scopes and
//! blocks in our depth effect.
//!
//! * M10: the circle-spoke diagram draws as many outer circles as its `Number of Circles` row says, evenly round the centre, each joined to it by a spoke.
//! * M10: the triangle and the 3-D pyramid draw as many bands as their `Number of Levels` row says.
//! * Each arrow of Circular arrows holds its words on itself: its text block is pinned at the middle of the arrow's band at the count the group holds,
//!   upright, as wide as the arrow from its start to the tip of its head. No block is wider than its arrow, and no two overlap.

use diacraft_doc::{Cell, Value};

use super::build::{Figure, points};
use super::charting::listed_colour;
use super::kit::{
    self, GROUP, arrow_band, band, block, cell_of, filled, framed, oval, part, poly, polyline, rect, rounded, tidy, tint, unpainted, words,
};
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member, Path, UserValue, f, h, w};
use crate::stencil::maths::SameMaths;

/// Circular arrows' ring: the inner and outer shares of the half box of each arrow's band, where it starts and ends in 60ths of its step on from its place, and the degrees its head
/// reaches ahead of the band.
const ARROW_INNER: f64 = 0.55;
const ARROW_OUTER: f64 = 0.9;
const ARROW_START: f64 = 4.0;
const ARROW_END: f64 = 52.0;
const ARROW_HEAD: f64 = 10.0;
/// The height of an arrow's text block, a share of the group's height.
const ARROW_WORDS_HEIGHT: f64 = 0.2;

const CELLS: [&str; 4] = ["Cell 1", "Cell 2", "Cell 3", "Cell 4"];
const LEVELS: [&str; 15] = [
    "Level 1", "Level 2", "Level 3", "Level 4", "Level 5", "Level 6", "Level 7", "Level 8", "Level 9", "Level 10", "Level 11", "Level 12",
    "Level 13", "Level 14", "Level 15",
];
const CIRCLES: [&str; 15] = [
    "Circle 1",
    "Circle 2",
    "Circle 3",
    "Circle 4",
    "Circle 5",
    "Circle 6",
    "Circle 7",
    "Circle 8",
    "Circle 9",
    "Circle 10",
    "Circle 11",
    "Circle 12",
    "Circle 13",
    "Circle 14",
    "Circle 15",
];

/// A cell of a matrix in a tint of the accent `n`, with its words.
fn cell(name: &'static str, frame: (f64, f64, f64, f64), n: usize, text: &'static str) -> Member {
    words(filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(n, 55)), text, 10.0)
}

/// A label that hides when the menu's Hide Labels is chosen: no figure, its words only.
fn label(name: &'static str, frame: (f64, f64, f64, f64), text: &'static str) -> Member {
    words(part(name, frame, vec![unpainted()]), text, 9.0)
}

/// A formula hiding part `n` of a group whose count is `User.Count`.
fn past(n: usize) -> String {
    format!("{GROUP}!User.Count<{n}")
}

/// The text block of arrow `k` of Circular arrows. The member's frame is the group's box, so its `Width` and `Height` are the group's.
fn words_on_arrow(member: Member, k: usize) -> Member {
    let count = format!("MAX(3,MIN(6,{GROUP}!User.Count))");
    // The middle of the band, clockwise from the top: the place of arrow `k` and half the way from its band's start to its end, in steps.
    let place = format!("({}+{})", k.saturating_sub(1), tidy((ARROW_START + ARROW_END) / 120.0));
    let angle = format!("PI()/2-2*PI()/{count}*{place}");
    // The distance of the band's middle from the middle of the ring, a share of the width or the height.
    let out = tidy((ARROW_INNER + ARROW_OUTER) / 4.0);
    // Half the angle the arrow spans from its start to its tip: half its band of the step and half its head.
    let half = format!("PI()*{}/{count}+PI()*{}", tidy((ARROW_END - ARROW_START) / 60.0), tidy(ARROW_HEAD / 360.0));
    let block = [
        ("TxtPinX", format!("Width*(0.5+{out}*COS({angle}))")),
        ("TxtPinY", format!("Height*(0.5+{out}*SIN({angle}))")),
        ("TxtWidth", format!("Width*{}*SIN({half})", tidy(2.0 * out))),
        ("TxtHeight", format!("Height*{ARROW_WORDS_HEIGHT}")),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ];
    block
        .into_iter()
        .fold(member, |member, (name, formula)| member.cell(name, Cell::with_formula(&formula, None).with_unit("IN")))
        .cell("LeftMargin", points(0.0))
        .cell("RightMargin", points(0.0))
        .cell("TxtAngle", Cell::constant(Value::from_text("0")))
}

fn count_row(fig: &mut Figure, row: &str, from: usize, to: usize) {
    let items = (from..=to).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    fig.pen.user("Count", UserValue::Number(f(format!("LOOKUP(Prop.{row},\"{items}\")+{from}"))));
}

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    match id {
        "marketing.matrix" => {
            for (k, name) in CELLS.into_iter().enumerate() {
                fig.pen.member(cell(name, cell_of((0.25, 0.25, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.0), k + 1, "text"));
            }
            for (name, frame) in [
                ("Bottom 1", (0.25, 0.0, 0.625, 0.25)),
                ("Bottom 2", (0.625, 0.0, 1.0, 0.25)),
                ("Left 1", (0.0, 0.625, 0.25, 1.0)),
                ("Left 2", (0.0, 0.25, 0.25, 0.625)),
            ] {
                fig.pen.member(label(name, frame, "text"));
            }
        }
        "marketing.3-d-matrix" | "marketing.3-d-matrix-with-labels" => {
            for (k, name) in CELLS.into_iter().enumerate() {
                let [top, side, front] = block(name, 0.12, &kit::accent(k + 1), cell_of((0.2, 0.2, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.02));
                fig.pen.member(top);
                fig.pen.member(side);
                fig.pen.member(words(front, "text", 10.0));
            }
            fig.pen.member(label("Bottom", (0.2, 0.0, 1.0, 0.18), "text"));
            fig.pen.member(label("Left", (0.0, 0.2, 0.18, 1.0), "text"));
        }
        "marketing.swot" => {
            for (k, name) in ["Strengths", "Weaknesses", "Opportunities", "Threats"].into_iter().enumerate() {
                let frame = cell_of((0.0, 0.0, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.03);
                fig.pen.member(filled(part(CELLS[k], frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(k + 1, 60)));
                let (x0, _, x1, y1) = frame;
                fig.pen.member(words(part(name, (x0, tidy(y1 - 0.09), x1, y1), vec![unpainted()]), name, 11.0));
            }
        }
        "marketing.ansoff-matrix" => {
            for (k, name) in ["Market Penetration", "Product Development", "Market Development", "Diversification"].into_iter().enumerate() {
                fig.pen.member(cell(CELLS[k], cell_of((0.15, 0.0, 1.0, 0.85), 2, 2, 1 - k / 2, k % 2, 0.02), k + 1, name));
            }
            fig.pen.member(part(
                "Arrows",
                (0.0, 0.0, 1.0, 1.0),
                vec![polyline(&[(0.15, 0.92), (1.0, 0.92)]), polyline(&[(0.07, 0.0), (0.07, 0.85)])],
            ));
            fig.pen.member(label("Products", (0.15, 0.93, 1.0, 1.0), "Products"));
            fig.pen.member(kit::upright(label("Markets", (0.0, 0.0, 0.06, 0.85), "Markets")));
        }
        "marketing.boston-matrix" => {
            fig.pen.member(part(
                "Grid",
                (0.15, 0.15, 1.0, 1.0),
                (1..4)
                    .flat_map(|k| {
                        let s = f64::from(k) / 4.0;
                        [polyline(&[(s, 0.0), (s, 1.0)]), polyline(&[(0.0, s), (1.0, s)])]
                    })
                    .collect(),
            ));
            for (k, name) in ["Question Marks", "Stars", "Dogs", "Cash Cows"].into_iter().enumerate() {
                fig.pen.member(cell(CELLS[k], cell_of((0.15, 0.15, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.04), k + 1, name));
            }
            fig.pen.member(label("Share", (0.15, 0.0, 1.0, 0.13), "Relative market share"));
            fig.pen.member(kit::upright(label("Growth", (0.0, 0.15, 0.13, 1.0), "Market growth rate")));
        }
        "marketing.market-share" => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
        "marketing.position-map" => {
            fig.pen.member(part("Axes", (0.0, 0.0, 1.0, 1.0), vec![polyline(&[(0.5, 0.06), (0.5, 0.94)]), polyline(&[(0.06, 0.5), (0.94, 0.5)])]));
            for (name, frame, text) in [
                ("High 1", (0.35, 0.94, 0.65, 1.0), "High"),
                ("Low 1", (0.35, 0.0, 0.65, 0.06), "Low"),
                ("Low 2", (0.0, 0.42, 0.14, 0.48), "Low"),
                ("High 2", (0.86, 0.42, 1.0, 0.48), "High"),
            ] {
                fig.pen.member(label(name, frame, text));
            }
        }
        "marketing.step-chart" => {
            for (k, name) in ["Step 1", "Step 2", "Step 3"].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "three steps")]
                let (x0, top) = (k as f64 / 3.0, (k as f64 + 1.0) / 3.0);
                fig.pen.member(words(
                    filled(part(LEVELS[k], (tidy(x0), 0.0, tidy(x0 + 1.0 / 3.0), tidy(top)), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(k + 1, 40)),
                    name,
                    10.0,
                ));
            }
        }
        "marketing.add-on-step" => {
            fig.pen.member(filled(part("Step", (0.0, 0.0, 1.0, 0.72), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(4, 40)));
            fig.text_member(words(part("Label", (0.0, 0.72, 1.0, 1.0), vec![unpainted()]), "Step x", 10.0));
        }
        "marketing.circular-arrows" => {
            count_row(fig, "subtype", 2, 15);
            for k in 1..=6usize {
                // The arrow's path for each count of arrows it can be one of, the starts `360 / count` degrees apart round the circle; the one for the count the group holds is drawn. Each is a curved
                // arrow whose head points clockwise (the way the arrows are numbered), so that they chase each other round the circle (M18).
                let paths = (k.max(3)..=6)
                    .map(|count| {
                        #[allow(clippy::cast_precision_loss, reason = "six arrows")]
                        let (step, place) = (360.0 / count as f64, k as f64 - 1.0);
                        let from = 90.0 - place * step;
                        arrow_band(ARROW_INNER, ARROW_OUTER, 0.1, from - step * ARROW_START / 60.0, from - step * ARROW_END / 60.0, ARROW_HEAD)
                            .hidden_when(format!("OR({},MAX(3,MIN(6,{GROUP}!User.Count))<>{count})", past(k)))
                    })
                    .collect();
                let arrow =
                    filled(part(CIRCLES[k - 1], (0.0, 0.0, 1.0, 1.0), paths), &tint(k, 40)).cell("HideText", Cell::with_formula(&past(k), None));
                fig.pen.member(words_on_arrow(arrow, k));
            }
        }
        "marketing.circle-spoke-diagram" => spokes(fig),
        "marketing.triangle" | "marketing.3-d-pyramid" => levels(fig, id == "marketing.3-d-pyramid"),
        "marketing.plc" | "marketing.adoption-process" | "marketing.normal-curve" => curve_chart(fig, id),
        "marketing.scope-1" | "marketing.scope-2" => {
            let round = id == "marketing.scope-1";
            for (k, name) in ["Product", "Promotion", "Price", "Place", "Target market"].into_iter().enumerate() {
                #[allow(clippy::cast_precision_loss, reason = "five rings")]
                let inset = k as f64 * 0.1;
                let outline = if round { oval(0.0, 0.0, 1.0, 1.0) } else { rounded(0.0, 0.0, 1.0, 1.0, 0.12) };
                let text = ["product", "promotion", "price", "place", "target market"][k];
                let member = filled(part(name, (tidy(inset), tidy(inset), tidy(1.0 - inset), tidy(1.0 - inset)), vec![outline]), &tint(k + 1, 40));
                fig.pen.member(words(
                    member.cell("TxtPinY", Cell::with_formula(if k == 4 { "Height*0.5" } else { "Height*0.93" }, None)),
                    text,
                    10.0,
                ));
            }
        }
        "marketing.marketing-mix" => {
            for (k, (name, from)) in [("Product", 90.0), ("Promotion", 0.0), ("Price", 270.0), ("Distribution", 180.0)].into_iter().enumerate() {
                fig.pen.member(words(
                    filled(part(name, (0.0, 0.0, 1.0, 1.0), vec![band(0.68, 1.0, from - 44.0, from + 44.0)]), &tint(k + 1, 40)),
                    name,
                    10.0,
                ));
            }
            fig.pen.member(words(
                filled(part("Customers", (0.17, 0.17, 0.83, 0.83), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(5, 30)),
                "Customers",
                12.0,
            ));
        }
        "marketing.market-analysis" => {
            fig.pen.member(filled(part("Top", (0.0, 0.8, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(1, 60)));
            fig.pen.member(filled(part("Bottom", (0.0, 0.0, 1.0, 0.2), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(1, 60)));
            fig.pen.member(filled(part("Left", (0.0, 0.2, 0.125, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(2, 60)));
            fig.pen.member(filled(part("Right", (0.875, 0.2, 1.0, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(2, 60)));
            fig.pen.member(part("Centre", (0.125, 0.2, 0.875, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]));
        }
        "marketing.venn-diagram" => {
            for (k, frame) in [(0.0, 0.3, 0.64, 1.0), (0.36, 0.3, 1.0, 1.0), (0.18, 0.0, 0.82, 0.7)].into_iter().enumerate() {
                let circle = filled(part(["Set 1", "Set 2", "Set 3"][k], frame, vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::accent(k + 1));
                fig.pen.member(circle.cell("FillForegndTrans", Cell::with_formula("50%", None)));
            }
        }
        "marketing.3-d-box" | "marketing.divided-3-d-box" | "marketing.patterned-block" | "marketing.colored-block" => {
            let colour = if id.ends_with("box") { kit::accent(1) } else { listed_colour(&format!("{GROUP}!Prop.Color")) };
            let [top, side, front] = block("Front", 0.12, &colour, (0.0, 0.0, 1.0, 1.0));
            fig.pen.member(top);
            fig.pen.member(side);
            // The patterned block's front is hatched by lines of its own, which every program draws (a fill pattern is not drawn alike everywhere).
            let front = if id == "marketing.patterned-block" {
                let mut front = front;
                // Seven hatch lines across the face, so that the face is eight paths, as many as the window reads of a shape.
                front.paths.extend((1..8).map(|k| {
                    let s = f64::from(k) / 4.0;
                    if s <= 1.0 { polyline(&[(s, 0.0), (0.0, s)]) } else { polyline(&[(1.0, s - 1.0), (s - 1.0, 1.0)]) }
                }));
                front
            } else {
                front
            };
            if id == "marketing.divided-3-d-box" {
                fig.pen.member(part("Divider", (0.0, 0.0, 0.88, 0.88), vec![polyline(&[(0.0, 0.5), (1.0, 0.5)])]));
            }
            let text = if id.ends_with("block") { "TEXT" } else { "Text" };
            fig.text_member(words(front, text, 10.0));
        }
        "marketing.3-d-circle" => {
            let colour = listed_colour(&format!("{GROUP}!Prop.Color"));
            fig.pen.member(filled(part("Edge", (0.0, 0.0, 1.0, 0.9), vec![oval(0.0, 0.0, 1.0, 1.0)]), &format!("SHADE({colour},35)")));
            fig.text_member(words(filled(part("Face", (0.0, 0.1, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0)]), &colour), "Text", 10.0));
        }
        "marketing.rectangle" => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
        "marketing.circle" => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
        _ => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// The circle-spoke diagram: up to fifteen outer circles round the centre.
fn spokes(fig: &mut Figure) {
    count_row(fig, "subtype", 2, 15);
    let mut lines = Vec::new();
    for k in 1..=15usize {
        // Circle k stands at the share k of a turn of the count, from the top.
        let angle = format!("(PI()/2-2*PI()*({}-1)/{GROUP}!User.Count)", k);
        let (cx, cy) = (format!("{GROUP}!Width*(0.5+0.36*COS{angle})"), format!("{GROUP}!Height*(0.5+0.36*SIN{angle})"));
        let frame = [cx.clone(), cy.clone(), format!("{GROUP}!Width*0.24"), format!("{GROUP}!Height*0.24")];
        let circle = framed(CIRCLES[k - 1], frame, vec![oval(0.0, 0.0, 1.0, 1.0).hidden_when(past(k))]);
        fig.pen.member(filled(circle, &tint((k - 1) % 6 + 1, 45)).cell("HideText", Cell::with_formula(&past(k), None)));
        lines.push(
            Path::from(w(0.5), h(0.5))
                .line(f(format!("Width*(0.5+0.36*COS{angle})")), f(format!("Height*(0.5+0.36*SIN{angle})")))
                .open()
                .hidden_when(past(k)),
        );
    }
    let whole = [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")];
    for member in kit::in_chunks(&["Spokes 1", "Spokes 2"], &whole, lines) {
        fig.pen.member(member);
    }
    fig.text_member(filled(part("Centre", (0.36, 0.36, 0.64, 0.64), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(1, 25)));
}

/// The triangle and the 3-D pyramid: as many level bands as `Number of Levels` says, the bands sharing the height.
fn levels(fig: &mut Figure, three_d: bool) {
    let most = if three_d { 10 } else { 15 };
    let items = (1..=most).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    fig.pen.user("Count", UserValue::Number(f(format!("LOOKUP(Prop.Rows,\"{items}\")+1"))));
    let right = if three_d { 0.8 } else { 1.0 };
    for k in 1..=most {
        // Band k from the bottom spans the shares (k-1)/n to k/n of the height; its half width at a height share y is the half base times 1 - y.
        let y0 = format!("({}-1)/{GROUP}!User.Count", k);
        let y1 = format!("{}/{GROUP}!User.Count", k);
        let half = |y: &str| format!("{}*(1-({y}))", right / 2.0);
        let x = |sign: &str, y: &str| f(format!("Width*({}{sign}{})", right / 2.0, half(y)));
        let path = Path::from(x("-", &y0), f(format!("Height*{y0}")))
            .line(x("+", &y0), f(format!("Height*{y0}")))
            .line(x("+", &y1), f(format!("Height*{y1}")))
            .line(x("-", &y1), f(format!("Height*{y1}")))
            .line(x("-", &y0), f(format!("Height*{y0}")))
            .hidden_when(past(k));
        let band = framed(
            LEVELS[k - 1],
            [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")],
            vec![path],
        );
        let colour = if three_d { listed_colour(&format!("{GROUP}!Prop.Color")) } else { tint((k - 1) % 6 + 1, 40) };
        fig.pen.member(filled(band, &colour).cell("HideText", Cell::with_formula(&past(k), None)));
    }
    if three_d {
        let side = poly(&[(0.4, 0.0), (0.8, 0.0), (0.95, 0.12), (0.4, 1.0)]);
        fig.pen
            .member(filled(part("Side", (0.0, 0.0, 1.0, 1.0), vec![side]), &format!("SHADE({},35)", listed_colour(&format!("{GROUP}!Prop.Color")))));
    }
}

/// The product life cycle, the adoption process and the normal curve: a curve over a time axis with dividers and labels.
fn curve_chart(fig: &mut Figure, id: &str) {
    let points: Vec<(f64, f64)> = (0..=20)
        .map(|k| {
            let x = f64::from(k) / 20.0;
            let y = match id {
                "marketing.plc" => (x * 3.2).same_sin().max(0.0) * (1.0 - 0.3 * x),
                _ => {
                    let t = (x - 0.5) * 5.0;
                    (-t * t / 2.0).same_exp()
                }
            };
            (x, tidy(0.12 + 0.72 * y))
        })
        .collect();
    fig.pen.member(part("Axis", (0.0, 0.0, 1.0, 1.0), vec![polyline(&[(0.0, 0.12), (1.0, 0.12)]), polyline(&points)]));
    let (names, dividers): (&[&'static str], &[f64]) = match id {
        "marketing.plc" => (&["Introductory Stage", "Growth Stage", "Maturity Stage", "Decline Stage"], &[0.2, 0.42, 0.72]),
        "marketing.adoption-process" => (&["Innovators", "Early Adopters", "Early Majority", "Late Majority", "Laggards"], &[0.16, 0.34, 0.5, 0.66]),
        _ => (&["Text", "Text", "Text", "Text"], &[0.25, 0.5, 0.75]),
    };
    fig.pen.member(part("Dividers", (0.0, 0.0, 1.0, 1.0), dividers.iter().map(|x| polyline(&[(*x, 0.12), (*x, 0.86)])).collect()));
    let mut left = 0.0;
    for (k, name) in names.iter().enumerate() {
        let right = dividers.get(k).copied().unwrap_or(1.0);
        fig.pen.member(label(LEVELS[k], (tidy(left), 0.0, tidy(right), 0.11), name));
        left = right;
    }
    let title = match id {
        "marketing.plc" => "Total Market Sales",
        "marketing.adoption-process" => "Technology Adoption Process",
        _ => "Title",
    };
    fig.text_member(label("Title", (0.0, 0.88, 1.0, 1.0), title));
}
