//! DiaCraft's drawings of Multi-bar graph, Stacked bar 1 and Stacked bar 2:
//!
//! * **Multi-bar graph**: a column for each value, standing on one line, each in its own colour.
//! * **Stacked bar 1**: one bar lying, holding the values end to end from its left. Each value has an equal part of the bar for its whole range, so that the bar is full when
//!   every value is at its maximum. Words said to stand inside follow their value's part of the bar; the others are listed above, under or beside it.
//! * **Stacked bar 2**: the same bar standing, holding the values one on another from its foot.

use super::super::board::{letters, line_of, words};
use super::super::build::{Mark, Part, Span, mark};
use super::layout::{Side, Word, arrange};
use super::{Body, Composed, Grows, LABEL_PARTS, Letting, Pieces, Shown, TAG_PARTS, Together, named};
use crate::draw::decor::Ink;

/// The colours the values take in turn.
const INKS: [Ink; 5] = [Ink::Teal, Ink::Ochre, Ink::Rust, Ink::Mist, Ink::Fibre];
/// A bar that lies, and one that stands: width and height in units.
const LYING: (f64, f64) = (96.0, 14.0);
const STANDING: (f64, f64) = (20.0, 64.0);
/// The least width of words on a part of a lying bar, in units.
const WORDS_WIDE: f64 = 18.0;

pub(super) const GRAPH: Pieces = Pieces {
    together: Together::Columns,
    // Words inside stand under the foot of their column.
    body: |inside| if inside { Body { size: (24.0, 62.0), interior: Some((0.0, 48.0, 24.0, 14.0)) } } else { Body::whole(24.0, 48.0) },
    taller: false,
    parts: column,
    sized_by: "Callout Height",
    grows: Grows::Tall,
};

fn ink_of(n: usize) -> Ink {
    n.checked_rem(INKS.len()).and_then(|at| INKS.get(at)).copied().unwrap_or(Ink::Teal)
}

fn column((x, y, _, _): (f64, f64, f64, f64), share: &super::super::build::Share, n: usize) -> Vec<Part> {
    vec![
        Part::new(format!("column{n}"), (x + 4.0, y, 16.0, 48.0)).fill(ink_of(n.saturating_sub(1))).bar_from_foot(share, 0.0),
        Part::new(format!("base{n}"), (x, y + 47.0, 24.0, 1.0)).line((0.0, 1.0), (24.0, 1.0)).stroke(Ink::Black, 1.0),
    ]
}

/// The bar of every value of a stacked bar, with its words.
pub(super) fn stack(made: &mut Composed, upward: bool, values: &[Shown<'_>], letting: Letting) {
    let count = u8::try_from(values.len()).unwrap_or(u8::MAX).max(1);
    let (width, height) = if upward { STANDING } else { LYING };
    // A lying bar is high enough for the words on it.
    let on_it = |side: Side, points: f64| if side == Side::Interior { line_of(points) } else { 0.0 };
    let height = if upward { height } else { height.max(on_it(letting.label, letting.label_points)).max(on_it(letting.value, letting.value_points)) };
    // Words outside the bar are listed: in a row of columns above or under a bar that lies, and in a column of lines otherwise.
    let lines = |side: Side| match side {
        Side::Interior => 1,
        Side::Top | Side::Bottom if !upward => 1,
        _ => count,
    };
    let labelled = values.iter().any(|v| !v.label.is_empty());
    let label = labelled.then_some(Word { side: letting.label, points: letting.label_points, lines: lines(letting.label) });
    let value = Some(Word { side: letting.value, points: letting.value_points, lines: lines(letting.value) });
    let cell = arrange((width, height), None, false, label, value);
    made.size = cell.size;
    let body = cell.body;
    made.parts.push(Part::new("track", body).rectangle().fill(Ink::Paper).stroke(Ink::Teal, 0.75));
    // Where the part of each value begins and ends, as a share of the bar.
    let mut segments: Vec<(Mark, Mark)> = Vec::with_capacity(values.len());
    let mut from = mark(0.0);
    for (at, v) in values.iter().enumerate() {
        let part = f64::from(count);
        let to = (format!("{}+{}/{count}", from.0, v.share.reference), from.1 + v.share.value / part);
        let (zero, one) = (mark(0.0), mark(1.0));
        let (a, b) = (from.clone(), to.clone());
        let corners = if upward {
            [(zero.clone(), a.clone()), (one.clone(), a.clone()), (one, b.clone()), (zero.clone(), b), (zero, a)]
        } else {
            [(a.clone(), zero.clone()), (b.clone(), zero.clone()), (b, one.clone()), (a.clone(), one), (a, zero)]
        };
        let piece = Part::new(format!("segment{}", v.number), body).through(&corners).fill(ink_of(at)).shown_above_nothing(&v.share);
        made.parts.push(piece);
        segments.push((from.clone(), to.clone()));
        from = to;
    }
    let inside = [letting.label == Side::Interior && labelled, letting.value == Side::Interior];
    for (at, (v, (from, to))) in values.iter().zip(&segments).enumerate() {
        let middle = (format!("(({})+({}))*0.5", from.0, to.0), (from.1 + to.1) * 0.5);
        // Two words on a part share it: the label first on a lying bar, and higher on a standing one.
        let (label_span, value_span) = match inside {
            [true, true] if upward => ((middle.clone(), to.clone()), (from.clone(), middle)),
            [true, true] => ((from.clone(), middle.clone()), (middle, to.clone())),
            _ => ((from.clone(), to.clone()), (from.clone(), to.clone())),
        };
        let on_part = |name: &'static str, (low, high): (Mark, Mark), points: f64| {
            let span = if upward {
                Span { left: mark(0.0), right: mark(1.0), foot: low, top: high, least: 0.0 }
            } else {
                Span { left: low, right: high, foot: mark(0.0), top: mark(1.0), least: WORDS_WIDE }
            };
            Part::new(name, body).rectangle().text_in(span, letters(points, 1))
        };
        // The box a word outside the bar has: its share of the room beside the bar, the first value first (at the foot of a standing bar).
        let share_of_room = |(x, y, w, h): (f64, f64, f64, f64), side: Side| {
            let n = f64::from(count);
            let at = f64::from(u8::try_from(at).unwrap_or(u8::MAX));
            if !upward && matches!(side, Side::Top | Side::Bottom) {
                (x + at * w / n, y, w / n, h)
            } else {
                let line = if upward { n - 1.0 - at } else { at };
                (x, y + line * h / n, w, h / n)
            }
        };
        if let Some(name) = named(LABEL_PARTS, v.number).filter(|_| !v.label.is_empty()) {
            if inside[0] {
                made.label(v, on_part(name, label_span, letting.label_points));
            } else if let Some((frame, align)) = cell.label {
                made.label(v, words(name, share_of_room(frame, letting.label), letting.label_points, align));
            }
        }
        if let Some(name) = named(TAG_PARTS, v.number) {
            if inside[1] {
                made.value(v, on_part(name, value_span, letting.value_points));
            } else if let Some((frame, align)) = cell.value {
                made.value(v, words(name, share_of_room(frame, letting.value), letting.value_points, align));
            }
        }
    }
}
