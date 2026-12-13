//! Our own drawing of Brainstorming Shapes (M18).
//!
//! * M10, M12: a topic draws one outline of the list its hidden `shapelook` row offers, the one its `User.shapelook` names: the main topic Oval (1), Cloud (2),
//!   Rectangle (3) or Starburst (4), starting with the Oval; a topic Oval, Cloud, Rectangle, Line (5), Freehand (6) or Wave (7), starting with the Line. Each outline is a `Geometry` section
//!   hidden unless its number is the one named, so that Change Topic Shape (`hooks::topics`) changes the outline by writing the two cells.

use super::build::Figure;
use super::kit::{self, part, poly, rect, star, words};
use super::spec::Extra;
use crate::stencil::family_general::figure::{E, Facts, Path, UserValue, f, h, w};
use crate::stencil::hooks::topics::{MAIN_LOOKS, TOPIC_LOOKS};

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    match facts.id {
        "brainstorming.main-topic" => {
            outlines(fig, &MAIN_LOOKS);
            fig.pen.user("shapetype", UserValue::Number(E::N(1.0)));
            fig.pen.user("shapelook", UserValue::Number(E::N(1.0)));
            fig.pen.set("FillForegnd", diacraft_doc::Cell::with_formula(&kit::tint(1, 40), None));
        }
        "brainstorming.topic" => {
            outlines(fig, &TOPIC_LOOKS);
            fig.pen.user("shapetype", UserValue::Number(E::N(2.0)));
            fig.pen.user("shapelook", UserValue::Number(E::N(5.0)));
            fig.pen.user("OPRIndicator", UserValue::Number(E::N(0.0)));
            fig.pen.set("FillForegnd", diacraft_doc::Cell::with_formula(&kit::tint(1, 70), None));
        }
        "brainstorming.multiple-topic" => {
            // Two topic outlines, one offset behind the other (M18).
            let back = part("Topic", (0.0, 0.42, 0.92, 1.0), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.3)]);
            let front = part("Topic", (0.08, 0.0, 1.0, 0.58), vec![kit::rounded(0.0, 0.0, 1.0, 1.0, 0.3)]);
            fig.pen.member(words(kit::filled(back, &kit::tint(1, 60)), "New Topic", 10.0));
            fig.pen.member(words(kit::filled(front, &kit::tint(1, 70)), "New Topic", 10.0));
            fig.pen.user("shapetype", UserValue::Number(E::N(2.0)));
        }
        _ => {}
    }
}

/// The outlines of a topic, each hidden unless `User.shapelook` names it.
fn outlines(fig: &mut Figure, looks: &[u8]) {
    for look in looks {
        let path = outline(*look).hidden_when(format!("User.shapelook<>{look}"));
        fig.pen.path(path);
    }
}

/// The outline numbered `look` in the topics' list.
pub(super) fn outline(look: u8) -> Path {
    match look {
        2 => cloud(),
        3 => rect(0.0, 0.0, 1.0, 1.0),
        4 => star(12, 0.72),
        5 => kit::polyline(&[(0.0, 0.0), (1.0, 0.0)]),
        6 => freehand(),
        7 => wave(),
        _ => kit::oval(0.0, 0.0, 1.0, 1.0),
    }
}

/// A cloud: ten bulges round an oval, each an arc through a point pushed out from its chord.
fn cloud() -> Path {
    let corners = kit::star_points(10, 90.0, 0.84);
    let bulges = kit::star_points(10, 108.0, 1.0);
    let mut it = corners.iter();
    let Some(&(x0, y0)) = it.next() else { return rect(0.0, 0.0, 1.0, 1.0) };
    let mut path = Path::from(w(x0), h(y0));
    for (n, &(x, y)) in corners.iter().cycle().skip(1).take(corners.len()).enumerate() {
        let (bx, by) = bulges.get(n).copied().unwrap_or((0.5, 1.0));
        path = path.arc((w(x), h(y)), (w(bx), h(by)), E::N(1.0));
    }
    path
}

/// A freehand outline: a closed hand-drawn round, a little uneven.
fn freehand() -> Path {
    poly(&[(0.04, 0.18), (0.3, 0.02), (0.62, 0.05), (0.93, 0.12), (0.99, 0.48), (0.95, 0.84), (0.66, 0.97), (0.3, 0.95), (0.03, 0.82), (0.0, 0.5)])
}

/// A wave under the words: an open line that rises and falls twice along the bottom.
fn wave() -> Path {
    Path::from(w(0.0), h(0.06))
        .arc((w(0.25), h(0.06)), (w(0.125), h(0.14)), f("Width/Height"))
        .arc((w(0.5), h(0.06)), (w(0.375), h(-0.02)), f("Width/Height"))
        .arc((w(0.75), h(0.06)), (w(0.625), h(0.14)), f("Width/Height"))
        .arc((w(1.0), h(0.06)), (w(0.875), h(-0.02)), f("Width/Height"))
        .open()
}
