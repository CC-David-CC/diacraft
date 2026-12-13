//! Our own drawing of Charting Shapes (M18).
//!
//! * M8, M10: Bar graph 1 and Bar graph 2 draw as many bars as their `Number of Bars` row says, 1 to 12, each a member that takes its own fill. The first handle
//!   sets the height that stands for the whole scale and every bar's height follows it; the second sets the width of a bar, and the graph is as wide as its bars together (its width is
//!   locked: a drag of the second handle, or a new number of bars, changes the box). A bar's height is its value (the group's `User.Value<n>`) of the scale.
//! * M10: the 3-D bar graph draws `Bar count` bars, each as high as its `Bar <n> value` of the `Range`, in the colour its `Bar <n> Color` names, with a darker side
//!   and top of our own.
//! * M10: the pie chart is cut into `Slices` slices, 2 to 10, from the top clockwise; slice `n` takes the share `Pie <n>` has of the slices' sum. The group holds the
//!   turn each slice starts at (`User.Turn<n>`, a share of a whole turn) and each slice is a member that reads its two turns; a slice past the count draws nothing.
//! * M10: a chart whose rows count its parts (the line graph's data points, the process chart's steps, the deployment chart's departments and phases, the feature
//!   comparison's features and products, the grid's rows and columns, the graph scale's divisions) draws as many as its row says: a part past the count hides its figure and its words.
//! * M8: an axis master's handles set the length of its axes, which its figure reads.
//!
//! A list row's choice is read by its place in its list (`LOOKUP`), as calc reads one.

use diacraft_doc::Cell;

use super::build::Figure;
use super::kit::{self, GROUP, filled, framed, oval, part, poly, polyline, rect, rounded, tidy, unpainted, words};
use super::spec::Extra;
use crate::stencil::family_general::figure::{E, Facts, Member, Path, UserValue, f, h, w};
use crate::stencil::maths::SameMaths;

/// The list of 1 to `n` as a list row holds it.
fn counting(from: usize, to: usize) -> String {
    (from..=to).map(|n| n.to_string()).collect::<Vec<_>>().join(";")
}

/// A `User` row of the group that holds how many parts a list row `row` of the items `from` to `to` asks for.
fn count_row(fig: &mut Figure, name: &'static str, row: &str, from: usize, to: usize) {
    fig.pen.user(name, UserValue::Number(f(format!("LOOKUP(Prop.{row},\"{}\")+{from}", counting(from, to)))));
}

/// A formula hiding part `n` of a group whose count is `User.<count>`.
fn past(count: &str, n: usize) -> String {
    format!("{GROUP}!User.{count}<{n}")
}

/// A member's own cell holding a formula.
fn with(member: Member, cell: &'static str, formula: &str) -> Member {
    member.cell(cell, Cell::with_formula(formula, None))
}

/// The six colours a colour list of the charts offers, in its order, and our colour for each.
const LIST_COLOURS: [(&str, &str); 7] = [
    ("Red", "RGB(204,51,51)"),
    ("Blue", "RGB(58,110,196)"),
    ("Green", "RGB(70,150,80)"),
    ("Yellow", "RGB(230,190,40)"),
    ("Orange", "RGB(232,130,40)"),
    ("Purple", "RGB(128,80,160)"),
    ("Gray", "RGB(140,140,140)"),
];

/// The colour a colour list row names, as a formula.
pub(super) fn listed_colour(row: &str) -> String {
    let mut formula = "RGB(140,140,140)".to_owned();
    for (name, rgb) in LIST_COLOURS.iter().rev() {
        formula = format!("IF(STRSAME({row},\"{name}\"),{rgb},{formula})");
    }
    formula
}

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    match id {
        "charting.bar-graph-1" | "charting.bar-graph-2" => bar_graph(facts, fig, id == "charting.bar-graph-2"),
        "charting.3-d-bar-graph" => bars_3d(fig),
        "charting.vertical-text-3-d-bar" | "charting.horizontal-text-3-d-bar" => single_bar(fig, id == "charting.vertical-text-3-d-bar"),
        "charting.divided-bar-1" => {
            for (name, (x0, x1), label, n) in [("Part 1", (0.0, 0.4), "2", 1), ("Part 2", (0.4, 0.6), "1", 2), ("Part 3", (0.6, 1.0), "2", 3)] {
                fig.pen.member(words(filled(part(name, (x0, 0.0, x1, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(n, 30)), label, 10.0));
            }
        }
        "charting.divided-bar-2" => divided_by_handles(fig),
        "charting.pie-chart" => pie(fig),
        "charting.pie-slice" | "charting.special-pie-slice" => slice(fig, id == "charting.special-pie-slice"),
        "charting.line-graph" => line_graph(fig),
        "charting.graph-line" => {
            // A thick line with round ends (M18): our own weight, drawn as a line (the reference's band of fill draws nothing as a line).
            fig.pen.path(kit::along());
            fig.line = Some((4.5, 1));
        }
        "charting.data-point" => {
            fig.pen.member(part("Ring", (0.0, 0.0, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0).open()]));
            fig.pen.member(filled(part("Dot", (0.2, 0.2, 0.8, 0.8), vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::accent(1)));
        }
        "charting.normal-curve" => {
            // A bell over a base line: e^(-x²) at thirteen places, from the left end to the right.
            let bell: Vec<(f64, f64)> = (0..=12)
                .map(|k| {
                    let x = f64::from(k) / 12.0;
                    let t = (x - 0.5) * 6.0;
                    (x, tidy((-t * t / 2.0).same_exp()))
                })
                .collect();
            fig.pen.path(polyline(&bell));
            fig.pen.path(polyline(&[(0.0, 0.0), (1.0, 0.0)]));
        }
        "charting.exponential-curve" => {
            let curve: Vec<(f64, f64)> = (0..=10)
                .map(|k| {
                    let x = f64::from(k) / 10.0;
                    (x, tidy(((x * 3.0).same_exp() - 1.0) / (3.0f64.same_exp() - 1.0)))
                })
                .collect();
            fig.pen.member(part("Axes", (0.0, 0.0, 1.0, 1.0), vec![polyline(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)])]));
            fig.pen.member(part("Curve", (0.06, 0.04, 1.0, 1.0), vec![polyline(&curve)]));
        }
        "charting.x-y-axis" => {
            fig.pen.member(framed(
                "Axes",
                whole_frame(),
                vec![
                    Path::from(w(0.0), f(format!("{GROUP}!Controls.Row_1.Y")))
                        .line(w(0.0), h(0.0))
                        .line(f(format!("{GROUP}!Controls.Row_2")), h(0.0))
                        .open(),
                    arrow_head_up(&format!("{GROUP}!Controls.Row_1.Y")),
                    arrow_head_right(&format!("{GROUP}!Controls.Row_2")),
                ],
            ));
            fig.pen.member(kit::upright(words(part("Y-Axis", (-0.06, 0.0, 0.0, 1.0), vec![unpainted()]), "Y-Axis", 10.0)));
            fig.text_member(words(part("X-Axis", (0.0, -0.06, 1.0, 0.0), vec![unpainted()]), "X-Axis", 10.0));
        }
        "charting.x-y-z-axis" => {
            fig.pen.member(framed(
                "Axes",
                whole_frame(),
                vec![
                    Path::from(w(0.5), h(0.5)).line(w(0.5), f(format!("{GROUP}!Controls.Row_1.Y"))).open(),
                    Path::from(w(0.5), h(0.5)).line(f(format!("{GROUP}!Controls.Row_2")), h(0.5)).open(),
                    Path::from(w(0.5), h(0.5)).line(f(format!("{GROUP}!Controls.Row_3")), f(format!("{GROUP}!Controls.Row_3.Y"))).open(),
                ],
            ));
            fig.pen.member(words(part("Z-Axis", (0.0, 0.08, 0.5, 0.2), vec![unpainted()]), "Z-Axis", 10.0));
            fig.pen.member(words(part("Y-Axis", (0.38, 0.5, 0.46, 1.0), vec![unpainted()]), "Y-Axis", 10.0));
            fig.text_member(words(part("X-Axis", (0.5, 0.42, 1.0, 0.5), vec![unpainted()]), "X-Axis", 10.0));
        }
        "charting.3-d-axis" => {
            fig.pen.member(filled(
                part("Floor", (0.0, 0.0, 1.0, 0.3), vec![poly(&[(0.0, 0.0), (0.8, 0.0), (1.0, 1.0), (0.2, 1.0)])]),
                &kit::tint(1, 80),
            ));
            fig.pen.member(filled(part("Back wall", (0.2, 0.3, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 90)));
            fig.pen.member(filled(
                part("Side wall", (0.0, 0.0, 0.2, 1.0), vec![poly(&[(0.0, 0.0), (1.0, 0.3), (1.0, 1.0), (0.0, 0.7)])]),
                &kit::tint(1, 70),
            ));
            let rules: Vec<Path> = (1..=4).map(|k| polyline(&[(0.0, f64::from(k) / 5.0), (1.0, f64::from(k) / 5.0)])).collect();
            fig.pen.member(part("Grid", (0.2, 0.3, 1.0, 1.0), rules));
        }
        "charting.x-axis" | "charting.y-axis" | "charting.z-axis" | "charting.column-header" => fig.pen.path(kit::along()),
        "charting.graph-scale" => graph_scale(fig),
        "charting.x-axis-label" | "charting.y-axis-label" | "charting.z-axis-label" => {
            let tick = match id {
                "charting.x-axis-label" => polyline(&[(0.5, 1.0), (0.5, 0.8)]),
                "charting.y-axis-label" => polyline(&[(1.0, 0.5), (0.8, 0.5)]),
                _ => polyline(&[(1.0, 1.0), (0.82, 0.82)]),
            };
            fig.pen.path(unpainted());
            fig.pen.path(tick);
        }
        "charting.process-chart" => table_rows(fig, "Processes", 10, "STEP"),
        "charting.deployment-chart" => deployment(fig),
        "charting.feature-comparison" => feature_grid(fig),
        "charting.feature-on-off" | "charting.yes-no-box" => on_off(fig, id == "charting.yes-no-box"),
        "charting.grid" => ruled_grid(fig),
        "charting.row-header" => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
        "charting.text-block-8pt" | "charting.text-block-10pt" | "charting.text-block-12pt" => fig.pen.path(unpainted()),
        "charting.2-d-word-balloon" => {
            fig.pen.path(rounded(0.0, 0.2, 1.0, 1.0, 0.15));
            fig.pen.path(Path::from(w(0.2), h(0.2)).line(f("Controls.Row_1"), f("Controls.Row_1.Y")).line(w(0.35), h(0.2)).line(w(0.2), h(0.2)));
            fig.pen.text_block(1.0, 0.8);
            fig.pen.length("TxtPinY", "Height*0.6");
        }
        // The one-dimensional callouts have a size rule of their own: `own_frames.rs` draws them on the frame it gives.
        "charting.1-d-word-balloon" | "charting.horizontal-callout" | "charting.annotation" => {}
        _ => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// The frame of a member over the whole box of its group.
fn whole_frame() -> [String; 4] {
    [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")]
}

/// A small arrowhead at the top of an upright axis whose end is at the height `top`.
fn arrow_head_up(top: &str) -> Path {
    let (half, long) = (kit::fixed_in_member(0.04), kit::fixed_in_member(0.08));
    Path::from(f(format!("-{half}")), f(format!("{top}-{long}")))
        .line(w(0.0), f(top.to_owned()))
        .line(f(half.clone()), f(format!("{top}-{long}")))
        .open()
}

/// A small arrowhead at the right of a level axis whose end is at `right`.
fn arrow_head_right(right: &str) -> Path {
    let (half, long) = (kit::fixed_in_member(0.04), kit::fixed_in_member(0.08));
    Path::from(f(format!("{right}-{long}")), f(half.clone()))
        .line(f(right.to_owned()), h(0.0))
        .line(f(format!("{right}-{long}")), f(format!("-{half}")))
        .open()
}

/// The values the bars of a bar graph start with, in per cent of the scale: our own.
const BAR_VALUES: [u8; 12] = [75, 60, 85, 45, 70, 90, 55, 80, 65, 50, 95, 40];

/// Bar graph 1 (quantities) and Bar graph 2 (per cent).
fn bar_graph(facts: &'static Facts, fig: &mut Figure, per_cent: bool) {
    count_row(fig, "Count", "NumBars", 1, 12);
    // A bar is as wide as the graph's observed width shared by its observed number of bars (ten and twelve): the handle starts there, at every digit.
    let bars = if per_cent { 12.0 } else { 10.0 };
    fig.pen.handle_at(1, f(crate::stencil::family_general::figure::mm(facts.metric_mm.0 / bars)), h(0.0));
    for (n, value) in BAR_VALUES.iter().enumerate() {
        fig.pen.user(VALUE_ROWS[n], UserValue::Number(E::N(f64::from(*value))));
    }
    // The graph is as wide as its bars: the second handle is the width of one.
    fig.pen.length("Width", "GUARD(Controls.Row_2*User.Count)");
    let scale = format!("{GROUP}!Controls.Row_1.Y");
    for (n, value) in BAR_VALUES.iter().enumerate() {
        let k = n + 1;
        #[allow(clippy::cast_precision_loss, reason = "twelve bars")]
        let place = k as f64 - 0.5;
        let height = format!("{scale}*{GROUP}!User.{}/100", VALUE_ROWS[n]);
        let frame = [
            format!("{GROUP}!Controls.Row_2*{place}"),
            format!("({height})/2"),
            format!("{GROUP}!Controls.Row_2*0.8"),
            format!("MAX({height},0.001)"),
        ];
        let bar = framed(BAR_NAMES[n], frame, vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Count", k))]);
        let bar = with(filled(bar, &kit::accent(n % 6 + 1)), "HideText", &past("Count", k));
        // Its value stands above it.
        let bar = with(with(bar, "TxtPinY", &format!("Height+{}", kit::fixed_in_member(0.08))), "TxtHeight", &kit::fixed_in_member(0.16));
        let label: &'static str = if per_cent { PER_CENT_LABELS[n] } else { LABELS[n] };
        let _ = value;
        fig.pen.member(words(bar, label, 7.0));
    }
    fig.pen.member(framed("Base", whole_frame(), vec![polyline(&[(0.0, 0.0), (1.0, 0.0)])]));
}

/// The names of the `User` rows that hold the bars' values.
const VALUE_ROWS: [&str; 12] =
    ["Value1", "Value2", "Value3", "Value4", "Value5", "Value6", "Value7", "Value8", "Value9", "Value10", "Value11", "Value12"];
const BAR_NAMES: [&str; 12] = ["Bar 1", "Bar 2", "Bar 3", "Bar 4", "Bar 5", "Bar 6", "Bar 7", "Bar 8", "Bar 9", "Bar 10", "Bar 11", "Bar 12"];
const LABELS: [&str; 12] = ["75", "60", "85", "45", "70", "90", "55", "80", "65", "50", "95", "40"];
const PER_CENT_LABELS: [&str; 12] = ["75%", "60%", "85%", "45%", "70%", "90%", "55%", "80%", "65%", "50%", "95%", "40%"];

/// The 3-D bar graph: bars of the values its Shape Data holds.
fn bars_3d(fig: &mut Figure) {
    count_row(fig, "Count", "Bars", 1, 5);
    for k in 1..=5usize {
        #[allow(clippy::cast_precision_loss, reason = "five bars")]
        let x0 = tidy(0.04 + (k - 1) as f64 * 0.19);
        let share = format!("MAX(MIN({GROUP}!Prop.Bar{k}/MAX({GROUP}!Prop.Range,0.000001),1),0)");
        let height = format!("{GROUP}!Height*0.72*{share}");
        let front = [
            format!("{GROUP}!Width*{}", tidy(x0 + 0.065)),
            format!("{GROUP}!Height*0.16+({height})/2"),
            format!("{GROUP}!Width*0.13"),
            format!("MAX({height},0.001)"),
        ];
        let colour = listed_colour(&format!("{GROUP}!Prop.Bar{k}Color"));
        let bar = framed(FRONT_NAMES[k - 1], front, vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Count", k))]);
        fig.pen.member(filled(bar, &colour));
        let side = [
            format!("{GROUP}!Width*{}", tidy(x0 + 0.155)),
            format!("{GROUP}!Height*0.19+({height})/2"),
            format!("{GROUP}!Width*0.05"),
            format!("MAX({height},0.001)"),
        ];
        let side = framed(SIDE_NAMES[k - 1], side, vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).hidden_when(past("Count", k))]);
        fig.pen.member(filled(side, &format!("SHADE({colour},40)")));
    }
    fig.pen.member(filled(part("Base", (0.0, 0.1, 1.0, 0.16), vec![poly(&[(0.0, 0.0), (0.95, 0.0), (1.0, 1.0), (0.05, 1.0)])]), &kit::tint(1, 80)));
    fig.text_member(words(part("Title", (0.0, -0.12, 1.0, 0.0), vec![unpainted()]), "Bar graph", 10.0));
}

const FRONT_NAMES: [&str; 5] = ["Bar 1", "Bar 2", "Bar 3", "Bar 4", "Bar 5"];
const SIDE_NAMES: [&str; 5] = ["Bar 1 side", "Bar 2 side", "Bar 3 side", "Bar 4 side", "Bar 5 side"];

/// One upright bar with a darker side and top, the depth set by its handle; its words run upward along the front (`vertical`) or level across it.
fn single_bar(fig: &mut Figure, vertical: bool) {
    let colour = listed_colour(&format!("{GROUP}!Prop.Color"));
    fig.pen.member(filled(
        part("Top", (0.0, 0.92, 1.0, 1.0), vec![poly(&[(0.0, 0.0), (0.7, 0.0), (1.0, 1.0), (0.3, 1.0)])]),
        &format!("TINT({colour},30)"),
    ));
    fig.pen.member(filled(
        part("Side", (0.7, 0.0, 1.0, 0.92), vec![poly(&[(0.0, 0.0), (1.0, 0.1), (1.0, 1.0), (0.0, 0.92)])]),
        &format!("SHADE({colour},35)"),
    ));
    let front = filled(part("Front", (0.0, 0.0, 0.7, 0.92), vec![rect(0.0, 0.0, 1.0, 1.0)]), &colour);
    let front = if vertical { kit::upright(front) } else { front };
    fig.text_member(words(front, "Text", 8.0));
}

/// Divided bar 2: three parts whose borders are the first two handles.
fn divided_by_handles(fig: &mut Figure) {
    let border = |n: usize| format!("{GROUP}!Controls.Row_{n}");
    let parts = [("Part 1", "0".to_owned(), border(1), 1), ("Part 2", border(1), border(2), 2), ("Part 3", border(2), format!("{GROUP}!Width"), 3)];
    for (name, left, right, n) in parts {
        let frame =
            [format!("(({left})+({right}))/2"), format!("{GROUP}!Height*0.5"), format!("MAX(({right})-({left}),0.001)"), format!("{GROUP}!Height")];
        fig.pen.member(filled(framed(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(n, 30)));
    }
}

/// The pie chart.
fn pie(fig: &mut Figure) {
    count_row(fig, "Count", "Slices", 2, 10);
    let share = |n: usize| format!("IF(User.Count>={n},MAX(Prop.Pie{n},0),0)");
    let total = (1..=10).map(share).collect::<Vec<_>>().join("+");
    fig.pen.user("Total", UserValue::Number(f(format!("MAX({total},0.000001)"))));
    fig.pen.user(TURNS[0], UserValue::Number(E::N(0.0)));
    for n in 1..=10 {
        fig.pen.user(TURNS[n], UserValue::Number(f(format!("User.{}+{}/User.Total", TURNS[n - 1], share(n)))));
    }
    for n in 1..=10 {
        let path = wedge(&format!("{GROUP}!User.{}", TURNS[n - 1]), &format!("{GROUP}!User.{}", TURNS[n])).hidden_when(past("Count", n));
        let slice = framed(SLICE_NAMES[n - 1], whole_frame(), vec![path]);
        fig.pen.member(with(filled(slice, &kit::accent((n - 1) % 6 + 1)), "HideText", &past("Count", n)));
    }
}

const TURNS: [&str; 11] = ["Turn0", "Turn1", "Turn2", "Turn3", "Turn4", "Turn5", "Turn6", "Turn7", "Turn8", "Turn9", "Turn10"];
const SLICE_NAMES: [&str; 10] = ["Slice 1", "Slice 2", "Slice 3", "Slice 4", "Slice 5", "Slice 6", "Slice 7", "Slice 8", "Slice 9", "Slice 10"];

/// The place on the circle that fills the box at the share `turn` of a whole turn from the top, clockwise. Shared with the Infographics family's charts.
pub(in crate::stencil) fn on_circle(turn: &str) -> (E, E) {
    let angle = format!("(PI()/2-2*PI()*({turn}))");
    (f(format!("Width*0.5+Width*0.5*COS{angle}")), f(format!("Height*0.5+Height*0.5*SIN{angle}")))
}

/// A slice of the circle that fills the box, from the turn `from` to the turn `to`, in two arcs of at most half a turn each. Shared with the Infographics family's charts.
pub(in crate::stencil) fn wedge(from: &str, to: &str) -> Path {
    let middle = format!("(({from})+({to}))/2");
    let quarter = |a: &str, b: &str| format!("(3*({a})+({b}))/4");
    Path::from(w(0.5), h(0.5))
        .line(on_circle(from).0, on_circle(from).1)
        .arc(on_circle(&middle), on_circle(&quarter(from, to)), f("Width/Height"))
        .arc(on_circle(to), on_circle(&quarter(to, from)), f("Width/Height"))
        .line(w(0.5), h(0.5))
}

/// The place on the circle of the share `r` (a formula: 1 is the circle that fills the box) at the share `turn` of a whole turn from the top, clockwise.
pub(in crate::stencil) fn on_ring_at(turn: &str, r: &str) -> (E, E) {
    let angle = format!("(PI()/2-2*PI()*({turn}))");
    (f(format!("Width*0.5+Width*0.5*({r})*COS{angle}")), f(format!("Height*0.5+Height*0.5*({r})*SIN{angle}")))
}

/// A slice of a ring, from the turn `from` to the turn `to`, between the circle that fills the box and the circle of the share `inner` of it (a formula): [`wedge`]'s outer arcs,
/// then the inner circle back in two arcs. An inner share of 0 draws the slice of the whole disc. Shared with the Infographics family's donut charts.
pub(in crate::stencil) fn ring_wedge(from: &str, to: &str, inner: &str) -> Path {
    let middle = format!("(({from})+({to}))/2");
    let quarter = |a: &str, b: &str| format!("(3*({a})+({b}))/4");
    let at = |turn: &str| on_ring_at(turn, inner);
    Path::from(on_circle(from).0, on_circle(from).1)
        .arc(on_circle(&middle), on_circle(&quarter(from, to)), f("Width/Height"))
        .arc(on_circle(to), on_circle(&quarter(to, from)), f("Width/Height"))
        .line(at(to).0, at(to).1)
        .arc(at(&middle), at(&quarter(to, from)), f("Width/Height"))
        .arc(at(from), at(&quarter(from, to)), f("Width/Height"))
        .line(on_circle(from).0, on_circle(from).1)
}

/// A pie slice master: a wedge from its begin (the centre) to its end and round to its handle; the special one stands a little away from the centre.
fn slice(fig: &mut Figure, special: bool) {
    let angle = "ATAN2(Controls.Row_1.Y,Controls.Row_1)";
    let (path, text) = slice_of(angle, special);
    fig.pen.path(path);
    // Its words stand in the middle of the wedge.
    for (name, formula) in text {
        fig.pen.length(name, formula);
    }
}

/// The wedge of a pie slice master whose angle is the formula `angle` (radians, anticlockwise from its begin-to-end line), from its begin to its end and round, and the text block
/// that puts its words in the middle of the wedge: the shared builder of the Charting Shapes' slices and the Infographics family's Pie Slice.
pub(in crate::stencil) fn slice_of(angle: &str, special: bool) -> (Path, [(&'static str, String); 4]) {
    let at = |turn: &str| (f(format!("Width*COS({turn})")), f(format!("Width*SIN({turn})")));
    let start = if special { (f("Width*0.08"), f("Width*0.08*SIN((".to_owned() + angle + ")/2)")) } else { (w(0.0), E::N(0.0)) };
    let path = Path::from(start.0.clone(), start.1.clone())
        .line(w(1.0), E::N(0.0))
        .arc(at(&format!("({angle})/2")), at(&format!("({angle})/4")), E::N(1.0))
        .arc(at(angle), at(&format!("3*({angle})/4")), E::N(1.0))
        .line(start.0, start.1);
    let text = [
        ("TxtPinX", format!("Width*0.6*COS(({angle})/2)")),
        ("TxtPinY", format!("Width*0.6*SIN(({angle})/2)")),
        ("TxtWidth", "Width*0.5".to_owned()),
        ("TxtHeight", kit::fixed(0.25)),
    ];
    (path, text)
}

/// The line graph: a line through as many of its data points as `Data Points` says, each point a handle.
fn line_graph(fig: &mut Figure) {
    count_row(fig, "Count", "Points", 2, 13);
    let x_axis = format!("{GROUP}!Controls.Row_16");
    let y_axis = format!("{GROUP}!Controls.Row_17.Y");
    fig.pen.member(framed(
        "Axes",
        whole_frame(),
        vec![
            Path::from(w(0.0), f(y_axis.clone())).line(w(0.0), h(0.0)).line(f(x_axis.clone()), h(0.0)).open(),
            arrow_head_up(&y_axis),
            arrow_head_right(&x_axis),
        ],
    ));
    let point = |n: usize| (f(format!("{GROUP}!Controls.Row_{n}")), f(format!("{GROUP}!Controls.Row_{n}.Y")));
    let segments: Vec<Path> = (2..=15)
        .map(|n| {
            let (x0, y0) = point(n - 1);
            let (x1, y1) = point(n);
            Path::from(x0, y0).line(x1, y1).open().hidden_when(past("Count", n))
        })
        .collect();
    for member in kit::in_chunks(&["Line 1", "Line 2"], &whole_frame(), segments) {
        fig.pen.member(member);
    }
    fig.pen.member(kit::upright(words(part("Y-Axis", (-0.08, 0.0, 0.0, 1.0), vec![unpainted()]), "Y-Axis", 10.0)));
    fig.text_member(words(part("X-Axis", (0.0, -0.1, 1.0, 0.0), vec![unpainted()]), "X-Axis", 10.0));
}

/// The graph scale: a rule with a tick at each division its `Number of Divisions` row gives (2, 4 or 5).
fn graph_scale(fig: &mut Figure) {
    fig.pen.user("Divisions", UserValue::Number(f("INDEX(LOOKUP(Prop.Divisions,\"2;4;5\"),\"2;4;5\")")));
    fig.pen.path(kit::along());
    for (choice, count) in [(0, 2u8), (1, 4), (2, 5)] {
        for k in 0..=count {
            let x = tidy(f64::from(k) / f64::from(count));
            let tick =
                Path::from(w(x), E::N(0.0)).line(w(x), f(kit::fixed(0.06))).open().hidden_when(format!("LOOKUP(Prop.Divisions,\"2;4;5\")<>{choice}"));
            fig.pen.path(tick);
        }
    }
}

/// A table of a title row and numbered rows of steps, as many as its row `row` says.
fn table_rows(fig: &mut Figure, row: &str, most: usize, word: &str) {
    count_row(fig, "Count", row, 1, most);
    let heading = filled(part("Title", (0.0, 0.92, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 40));
    fig.pen.member(words(heading, "Process chart", 12.0));
    let _ = word;
    for n in 1..=most {
        #[allow(clippy::cast_precision_loss, reason = "ten rows")]
        let top = 0.92 - (n - 1) as f64 * 0.092;
        let bottom = tidy(top - 0.092);
        let label = part(STEP_NAMES[n - 1], (0.0, bottom, 0.22, tidy(top)), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Count", n))]);
        fig.pen.member(with(words(filled(label, &kit::tint(1, 70)), STEP_LABELS[n - 1], 10.0), "HideText", &past("Count", n)));
        let body = part(STEP_BODIES[n - 1], (0.22, bottom, 1.0, tidy(top)), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Count", n))]);
        fig.pen.member(with(body, "HideText", &past("Count", n)));
    }
}

const STEP_NAMES: [&str; 10] = ["Step 1", "Step 2", "Step 3", "Step 4", "Step 5", "Step 6", "Step 7", "Step 8", "Step 9", "Step 10"];
const STEP_BODIES: [&str; 10] = [
    "Step 1 text",
    "Step 2 text",
    "Step 3 text",
    "Step 4 text",
    "Step 5 text",
    "Step 6 text",
    "Step 7 text",
    "Step 8 text",
    "Step 9 text",
    "Step 10 text",
];
const STEP_LABELS: [&str; 10] = ["STEP 1", "STEP 2", "STEP 3", "STEP 4", "STEP 5", "STEP 6", "STEP 7", "STEP 8", "STEP 9", "STEP 10"];

/// The deployment chart: department headings across the top, phase headings down the side, ruled cells.
fn deployment(fig: &mut Figure) {
    count_row(fig, "Departments", "Dept", 1, 6);
    count_row(fig, "Phases", "Phase", 1, 5);
    fig.pen.member(words(filled(part("Title", (0.0, 0.9, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 40)), "Deployment chart", 12.0));
    for n in 1..=6 {
        #[allow(clippy::cast_precision_loss, reason = "six departments")]
        let x0 = tidy(0.16 + (n - 1) as f64 * 0.14);
        let cell = part(DEPT_NAMES[n - 1], (x0, 0.8, tidy(x0 + 0.14), 0.9), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Departments", n))]);
        fig.pen.member(with(words(filled(cell, &kit::tint(2, 60)), DEPT_LABELS[n - 1], 9.0), "HideText", &past("Departments", n)));
        // The column's own sides, and across it a rule under each phase there is (the phase headings are fifths of the body, and the fifth's rule is the column's foot).
        let mut ruled = vec![rect(0.0, 0.0, 1.0, 1.0).open().hidden_when(past("Departments", n))];
        for phase in 1..=4u8 {
            let y = tidy(1.0 - f64::from(phase) * 0.2);
            let gone = format!("OR({},{})", past("Departments", n), past("Phases", usize::from(phase)));
            ruled.push(polyline(&[(0.0, y), (1.0, y)]).hidden_when(gone));
        }
        fig.pen.member(part(DEPT_COLUMNS[n - 1], (x0, 0.0, tidy(x0 + 0.14), 0.8), ruled));
    }
    for n in 1..=5 {
        #[allow(clippy::cast_precision_loss, reason = "five phases")]
        let top = tidy(0.8 - (n - 1) as f64 * 0.16);
        let cell = part(PHASE_NAMES[n - 1], (0.0, tidy(top - 0.16), 0.16, top), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Phases", n))]);
        fig.pen.member(with(words(filled(cell, &kit::tint(3, 60)), PHASE_LABELS[n - 1], 9.0), "HideText", &past("Phases", n)));
    }
}

const DEPT_NAMES: [&str; 6] = ["Department 1", "Department 2", "Department 3", "Department 4", "Department 5", "Department 6"];
const DEPT_COLUMNS: [&str; 6] = ["Column 1", "Column 2", "Column 3", "Column 4", "Column 5", "Column 6"];
const DEPT_LABELS: [&str; 6] = ["DEPT 1", "DEPT 2", "DEPT 3", "DEPT 4", "DEPT 5", "DEPT 6"];
const PHASE_NAMES: [&str; 5] = ["Phase 1", "Phase 2", "Phase 3", "Phase 4", "Phase 5"];
const PHASE_LABELS: [&str; 5] = ["PHASE 1", "PHASE 2", "PHASE 3", "PHASE 4", "PHASE 5"];

/// The feature comparison: products across, features down, one ruled cell each pair.
fn feature_grid(fig: &mut Figure) {
    count_row(fig, "Features", "subtype1", 1, 10);
    count_row(fig, "Products", "subtype2", 1, 10);
    fig.pen.member(words(
        filled(part("Title", (0.0, 0.92, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 40)),
        "Feature by Feature Comparison",
        12.0,
    ));
    for n in 1..=10 {
        #[allow(clippy::cast_precision_loss, reason = "ten products")]
        let x0 = tidy(0.2 + (n - 1) as f64 * 0.08);
        let head = part(PRODUCT_NAMES[n - 1], (x0, 0.84, tidy(x0 + 0.08), 0.92), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Products", n))]);
        fig.pen.member(with(words(filled(head, &kit::tint(2, 60)), "Product", 7.0), "HideText", &past("Products", n)));
        #[allow(clippy::cast_precision_loss, reason = "ten features")]
        let top = tidy(0.84 - (n - 1) as f64 * 0.084);
        let side = part(FEATURE_NAMES[n - 1], (0.0, tidy(top - 0.084), 0.2, top), vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(past("Features", n))]);
        fig.pen.member(with(words(filled(side, &kit::tint(3, 60)), "Feature", 8.0), "HideText", &past("Features", n)));
    }
    // The cells: a rule under each feature and beside each product that is there.
    let mut rules = Vec::new();
    for n in 1..=10usize {
        #[allow(clippy::cast_precision_loss, reason = "ten rows and columns")]
        let k = n as f64;
        rules.push(polyline(&[(0.2, tidy(0.84 - k * 0.084)), (1.0, tidy(0.84 - k * 0.084))]).hidden_when(past("Features", n)));
        rules.push(polyline(&[(tidy(0.2 + k * 0.08), 0.0), (tidy(0.2 + k * 0.08), 0.84)]).hidden_when(past("Products", n)));
    }
    for member in kit::in_chunks(&["Cells 1", "Cells 2", "Cells 3"], &whole_frame(), rules) {
        fig.pen.member(member);
    }
}

const PRODUCT_NAMES: [&str; 10] =
    ["Product 1", "Product 2", "Product 3", "Product 4", "Product 5", "Product 6", "Product 7", "Product 8", "Product 9", "Product 10"];
const FEATURE_NAMES: [&str; 10] =
    ["Feature 1", "Feature 2", "Feature 3", "Feature 4", "Feature 5", "Feature 6", "Feature 7", "Feature 8", "Feature 9", "Feature 10"];

/// A feature mark: a filled circle, a hollow circle or nothing, as its `Status` row says; in a long cell for the yes/no box.
fn on_off(fig: &mut Figure, in_cell: bool) {
    let status = if in_cell { "0".to_owned() } else { "LOOKUP(Sheet.5!Prop.subtype,\"Filled circle;Hollow circle;Blank\")".to_owned() };
    if in_cell {
        fig.pen.member(part("Cell", (0.0, 0.0, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]));
    }
    let frame = if in_cell { (0.04, 0.3, 0.12, 0.7) } else { (0.25, 0.25, 0.75, 0.75) };
    let mark = part("Mark", frame, vec![oval(0.0, 0.0, 1.0, 1.0).hidden_when(format!("{status}=2"))]);
    fig.pen.member(with(mark, "FillPattern", &format!("IF({status}=0,1,0)")));
}

/// The grid: rows and columns of equal cells, as many as its rows say.
fn ruled_grid(fig: &mut Figure) {
    count_row(fig, "Rows", "subtype1", 1, 10);
    count_row(fig, "Columns", "subtype2", 1, 10);
    let mut rules = vec![polyline(&[(0.0, 1.0), (1.0, 1.0)]), polyline(&[(0.0, 0.0), (0.0, 1.0)])];
    for n in 1..=10usize {
        rules.push(
            Path::from(w(0.0), f(format!("Height*(1-{n}/{GROUP}!User.Rows)")))
                .line(w(1.0), f(format!("Height*(1-{n}/{GROUP}!User.Rows)")))
                .open()
                .hidden_when(past("Rows", n)),
        );
        rules.push(
            Path::from(f(format!("Width*{n}/{GROUP}!User.Columns")), h(0.0))
                .line(f(format!("Width*{n}/{GROUP}!User.Columns")), h(1.0))
                .open()
                .hidden_when(past("Columns", n)),
        );
    }
    for member in kit::in_chunks(&["Cells 1", "Cells 2", "Cells 3"], &whole_frame(), rules) {
        fig.pen.member(member);
    }
}
