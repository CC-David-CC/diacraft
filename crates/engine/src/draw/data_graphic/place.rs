//! Where an item of a data graphic stands against its shape: the formulas of the pins of the member that draws it, which read the shape's
//! size, so that the item follows the shape when it is sized (a move and a turn are the group's).
//!
//! Our rule: the specification says nothing of two items at one place. Items at the same place stand one under another in their order, the first on top, and the whole stack takes
//! the place as one box: a stack of one item is exactly.
//!
//! A Callout Offset of Left or Right moves its item 1/8 in that way from the place on a drawing in US units, and 3 mm on a metric one (`settings::offset_amount`), on
//! whichever side of the shape the place is. A Heading's Horizontal Offset does the same, and its Vertical Offset moves it that far up or down.

use std::collections::BTreeSet;

use super::definition::{Horizontal, Position, Vertical};
use super::saved::GAP_ROW;
use crate::stencil::number_text;

/// The room between a shape and an item that stands outside it: the length of `User.msvDGCalloutGap` of the page, in drawing units, and how many drawing units go to a paper inch,
/// which a formula multiplies the row by (1 where the drawing's units are the paper's).
#[derive(Clone, Copy, Debug)]
pub(super) struct Gap {
    pub length: f64,
    pub per_inch: f64,
}

impl Gap {
    /// No room, as the page of a drawing at one to one reads it where the row says 0.
    #[cfg(any(test, kani))]
    pub(super) const NONE: Gap = Gap { length: 0.0, per_inch: 1.0 };
}

/// Which way an outside place stands past the edge of its shape: -1 left or below, 1 right or above, 0 for the other five.
fn way_across(h: Horizontal) -> f64 {
    match h {
        Horizontal::FarLeft => -1.0,
        Horizontal::FarRight => 1.0,
        _ => 0.0,
    }
}

fn way_up(v: Vertical) -> f64 {
    match v {
        Vertical::Below => -1.0,
        Vertical::Above => 1.0,
        _ => 0.0,
    }
}

/// The end of a formula that adds the page's gap, or takes it away, for a place that stands `way` past the shape's edge: nothing for 0.
fn gap_term(way: f64, gap: &Gap) -> String {
    if way == 0.0 {
        return String::new();
    }
    let sign = if way < 0.0 { '-' } else { '+' };
    let scale = if gap.per_inch == 1.0 { String::new() } else { format!("*{}", number_text(gap.per_inch)) };
    format!("{sign}ThePage!User.{GAP_ROW}{scale}")
}

/// The shares `(a, b)` of a pin across: `shape width * a + item width * b`.
pub(super) fn across(h: Horizontal) -> (f64, f64) {
    match h {
        Horizontal::FarLeft => (0.0, -0.5),
        Horizontal::LeftEdge => (0.0, 0.0),
        Horizontal::Left => (0.0, 0.5),
        Horizontal::Center => (0.5, 0.0),
        Horizontal::Right => (1.0, -0.5),
        Horizontal::RightEdge => (1.0, 0.0),
        Horizontal::FarRight => (1.0, 0.5),
    }
}

/// The shares `(a, c)` of the top of a stack: `shape height * a + stack height * c`.
pub(super) fn up(v: Vertical) -> (f64, f64) {
    match v {
        Vertical::Below => (0.0, 0.0),
        Vertical::BottomEdge => (0.0, 0.5),
        Vertical::Bottom => (0.0, 1.0),
        Vertical::Middle => (0.5, 0.5),
        Vertical::Top => (1.0, 0.0),
        Vertical::TopEdge => (1.0, 0.5),
        Vertical::Above => (1.0, 1.0),
    }
}

/// A member of a stack: its shape `ID`, its width and height, and how far it stands to the right of its place (to the left where below 0), all in drawing units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Boxed {
    pub id: u32,
    pub width: f64,
    pub height: f64,
    pub offset: f64,
}

/// A formula and the number it gives now.
pub(super) type Written = (String, f64);

/// A share as a formula holds it: a negative one in parentheses.
fn share(n: f64) -> String {
    if n < 0.0 { format!("({})", number_text(n)) } else { number_text(n) }
}

/// The end of a formula that adds `length` drawing units: nothing for none.
fn plus(length: f64) -> String {
    if length == 0.0 {
        String::new()
    } else if length < 0.0 {
        format!("-{} in", number_text(-length))
    } else {
        format!("+{} in", number_text(length))
    }
}

/// The formula of the pin across of an item of shape `host` at `h`, moved `offset` to the right, and what it gives for a shape `shape` wide and an item `item` wide. At an outside place the page's
/// gap stands between them.
fn pin_x(host: u32, h: Horizontal, shape: f64, item: f64, offset: f64, gap: &Gap) -> Written {
    let (a, b) = across(h);
    let way = way_across(h);
    (
        format!("Sheet.{host}!Width*{}+Width*{}{}{}", share(a), share(b), gap_term(way, gap), plus(offset)),
        shape * a + item * b + way * gap.length + offset,
    )
}

/// How a member's pin up begins: the part that reads the shape's height. A pin that does not begin so was written by someone else.
pub(super) fn pin_y_head(host: u32, v: Vertical) -> String {
    format!("Sheet.{host}!Height*{}+", number_text(up(v).0))
}

/// A sum of heights as a formula reads them: the member's own height is `Height`.
fn heights(stack: &[Boxed], own: u32) -> String {
    if stack.is_empty() {
        return "0".to_owned();
    }
    let terms: Vec<String> = stack.iter().map(|m| if m.id == own { "Height".to_owned() } else { format!("Sheet.{}!Height", m.id) }).collect();
    terms.join("+")
}

/// The pins of the member `stack[index]` of a stack at `position` against shape `host`, which is `(width, height)` drawing units; `gap` stands between them at an outside place. `None` where there
/// is no such member.
pub(super) fn pins(host: u32, shape: (f64, f64), position: Position, stack: &[Boxed], index: usize, gap: &Gap) -> Option<(Written, Written)> {
    let own = *stack.get(index)?;
    let before = stack.get(..index)?;
    let (a, c) = up(position.vertical);
    let way = way_up(position.vertical);
    let total: f64 = stack.iter().map(|m| m.height).sum();
    let above: f64 = before.iter().map(|m| m.height).sum();
    let y = format!(
        "{}({})*{}-({}){}{OWN_HALF}",
        pin_y_head(host, position.vertical),
        heights(stack, own.id),
        number_text(c),
        heights(before, own.id),
        gap_term(way, gap)
    );
    let x = pin_x(host, position.horizontal, shape.0, own.width, own.offset, gap);
    Some((x, (y, shape.1 * a + total * c - above - own.height * 0.5 + way * gap.length)))
}

// ---- an own position in the reference's form --------------------------------------------------------------------------

/// The pin across of an item at its own place `h`, in the reference's form: it refers only to the cells its place needs, so that the formula tells Left, Center and Right
/// apart. `shape` names the shape's width (`Sheet.4!Width`), `now` is `(that width, the item's width)`, `offset` how far the item stands to the right of its place, and `gap` the room at an
/// outside place. A formula of no text is a number: Left Edge, where the item stands on the edge itself.
pub(super) fn own_across(shape: &str, now: (f64, f64), h: Horizontal, offset: f64, gap: &Gap) -> Written {
    let (wide, own) = now;
    let (text, value) = match h {
        Horizontal::FarLeft => ("Width*(-0.5)".to_owned(), -own * 0.5),
        Horizontal::LeftEdge => (String::new(), 0.0),
        Horizontal::Left => ("Width*0.5".to_owned(), own * 0.5),
        Horizontal::Center => (format!("{shape}*0.5"), wide * 0.5),
        Horizontal::Right => (format!("{shape}-Width*0.5"), wide - own * 0.5),
        Horizontal::RightEdge => (shape.to_owned(), wide),
        Horizontal::FarRight => (format!("{shape}+Width*0.5"), wide + own * 0.5),
    };
    let way = way_across(h);
    let text = if text.is_empty() { text } else { format!("{text}{}{}", gap_term(way, gap), plus(offset)) };
    (text, value + way * gap.length + offset)
}

/// The pin up of an item alone at its own place `v`, in the reference's form, `lift` above its place: it refers only to the cells its place needs. `shape` names the shape's
/// height (`Sheet.4!Height`) and `now` is `(that height, the item's height)`. A formula of no text is a number: Bottom Edge.
pub(super) fn own_up(shape: &str, now: (f64, f64), v: Vertical, lift: f64, gap: &Gap) -> Written {
    let (high, own) = now;
    let (text, value) = match v {
        Vertical::Below => ("Height*(-0.5)".to_owned(), -own * 0.5),
        Vertical::BottomEdge => (String::new(), 0.0),
        Vertical::Bottom => ("Height*0.5".to_owned(), own * 0.5),
        Vertical::Middle => (format!("{shape}*0.5"), high * 0.5),
        Vertical::Top => (format!("{shape}-Height*0.5"), high - own * 0.5),
        Vertical::TopEdge => (shape.to_owned(), high),
        Vertical::Above => (format!("{shape}+Height*0.5"), high + own * 0.5),
    };
    let way = way_up(v);
    let text = if text.is_empty() { text } else { format!("{text}{}{}", gap_term(way, gap), plus(lift)) };
    (text, value + way * gap.length + lift)
}

/// What a cell of a pin's formula is, as far as the list of an own place goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Refers {
    /// The width (across) or height (up) of the shape the item is placed against.
    Shape,
    /// The item's own width or height.
    Own,
    /// The page's `User.msvDGCalloutGap`.
    Gap,
    /// Any other cell, of this shape or another.
    Other,
}

/// Which way a pin runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Across,
    Up,
}

impl Axis {
    fn cell(self) -> &'static str {
        match self {
            Axis::Across => "width",
            Axis::Up => "height",
        }
    }
}

/// The cells the `formula` of a pin refers to: the shape `shape`'s width or height, the item's own, the page's gap row, and any other. Numbers, functions and the unit `in` are no cells.
pub(super) fn refers_of(formula: &str, shape: u32, axis: Axis) -> BTreeSet<Refers> {
    let mut found = BTreeSet::new();
    let text: Vec<char> = formula.chars().collect();
    let mut at = 0_usize;
    while at < text.len() {
        let mut end = at;
        while text.get(end).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '!')) {
            end += 1;
        }
        if end == at {
            at += 1;
            continue;
        }
        let word: String = text.get(at..end).unwrap_or_default().iter().collect::<String>().to_lowercase();
        let call = text.get(end..).is_some_and(|rest| rest.iter().find(|c| !c.is_whitespace()) == Some(&'('));
        at = end;
        if word.starts_with(|c: char| c.is_ascii_digit() || c == '.') || call || word == "in" {
            continue;
        }
        let cell = axis.cell();
        let shape_cell = format!("sheet.{shape}!{cell}");
        found.insert(if word == cell {
            Refers::Own
        } else if word == shape_cell {
            Refers::Shape
        } else if word == format!("thepage!user.{}", GAP_ROW.to_lowercase()) {
            Refers::Gap
        } else {
            Refers::Other
        });
    }
    found
}

/// The cells a pin across of an item at the own place `h` refers to.
pub(super) fn across_refers(h: Horizontal) -> BTreeSet<Refers> {
    match h {
        Horizontal::FarLeft => BTreeSet::from([Refers::Own, Refers::Gap]),
        Horizontal::LeftEdge => BTreeSet::new(),
        Horizontal::Left => BTreeSet::from([Refers::Own]),
        Horizontal::Center | Horizontal::RightEdge => BTreeSet::from([Refers::Shape]),
        Horizontal::Right => BTreeSet::from([Refers::Shape, Refers::Own]),
        Horizontal::FarRight => BTreeSet::from([Refers::Shape, Refers::Own, Refers::Gap]),
    }
}

/// The cells a pin up of an item at the own place `v` refers to.
pub(super) fn up_refers(v: Vertical) -> BTreeSet<Refers> {
    match v {
        Vertical::Below => BTreeSet::from([Refers::Own, Refers::Gap]),
        Vertical::BottomEdge => BTreeSet::new(),
        Vertical::Bottom => BTreeSet::from([Refers::Own]),
        Vertical::Middle | Vertical::TopEdge => BTreeSet::from([Refers::Shape]),
        Vertical::Top => BTreeSet::from([Refers::Shape, Refers::Own]),
        Vertical::Above => BTreeSet::from([Refers::Shape, Refers::Own, Refers::Gap]),
    }
}

/// A formula as DiaCraft compares formulas: in capitals and without spaces.
pub(super) fn squeezed(source: &str) -> String {
    source.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase()
}

/// Whether a pin across (`squeezed`) is DiaCraft's own form, which refers to both sizes at every place: `Sheet.<shape>!Width*…+Width*…`. The reference's form of an own place is read by the
/// cells it refers to, and this form, which says none of them, by the values.
pub(super) fn in_diacraft_form_across(squeezed: &str, shape: u32) -> bool {
    squeezed.starts_with(&format!("SHEET.{shape}!WIDTH*")) && squeezed.contains("+WIDTH*")
}

/// Whether a pin up (`squeezed`) is DiaCraft's own form: `Sheet.<shape>!Height*…`, ending where every one of ours ends.
pub(super) fn in_diacraft_form_up(squeezed: &str, shape: u32) -> bool {
    squeezed.starts_with(&format!("SHEET.{shape}!HEIGHT*")) && squeezed.ends_with("-HEIGHT*0.5")
}

/// Whether a pin across is one DiaCraft writes for an item at `h` standing against the shape `shape`: its own form, the form of the reference's own place, or a number at Left Edge (0, or moved by
/// a Callout Offset of `step` drawing units either way). A pin that is none was set by a person or a file.
pub(super) fn ours_across(formula: Option<&str>, value: f64, shape: u32, h: Horizontal, step: f64) -> bool {
    match formula {
        Some(text) => {
            in_diacraft_form_across(&squeezed(text), shape)
                || (!across_refers(h).is_empty() && refers_of(text, shape, Axis::Across) == across_refers(h))
        }
        None => h == Horizontal::LeftEdge && [0.0, step, -step].iter().any(|n| (value - n).abs() < 1.0e-6),
    }
}

/// [`ours_across`] for a pin up; `step` is a Heading's Vertical Offset.
pub(super) fn ours_up(formula: Option<&str>, value: f64, shape: u32, v: Vertical, step: f64) -> bool {
    match formula {
        Some(text) => in_diacraft_form_up(&squeezed(text), shape) || (!up_refers(v).is_empty() && refers_of(text, shape, Axis::Up) == up_refers(v)),
        None => v == Vertical::BottomEdge && [0.0, step, -step].iter().any(|n| (value - n).abs() < 1.0e-6),
    }
}

/// The place across a pin says, from the cells its formula refers to: `formula` is the pin's formula, `None` for a number, `value` what the pin gives now, `shape` the `ID` of the
/// shape the item stands against and `wide` its width. Center and Right Edge refer to the same cell and are told by the value, within `near`. `None` where the pin is no form of the list.
pub(super) fn read_across(formula: Option<&str>, value: f64, shape: u32, wide: f64, near: f64) -> Option<Horizontal> {
    let refers = match formula {
        Some(text) => refers_of(text, shape, Axis::Across),
        None if value.abs() <= near => return Some(Horizontal::LeftEdge),
        None => return None,
    };
    let by_value = |first: Horizontal, second: Horizontal| {
        if (value - wide * 0.5).abs() <= near {
            Some(first)
        } else if (value - wide).abs() <= near {
            Some(second)
        } else {
            None
        }
    };
    Horizontal::ALL.into_iter().filter(|h| across_refers(*h) == refers).find_map(|h| match h {
        Horizontal::Center => by_value(Horizontal::Center, Horizontal::RightEdge),
        Horizontal::RightEdge => None,
        Horizontal::LeftEdge => (value.abs() <= near).then_some(h),
        other => Some(other),
    })
}

/// The place up a pin says, as [`read_across`] says the one across (Middle and Top Edge are told by the value).
pub(super) fn read_up(formula: Option<&str>, value: f64, shape: u32, high: f64, near: f64) -> Option<Vertical> {
    let refers = match formula {
        Some(text) => refers_of(text, shape, Axis::Up),
        None if value.abs() <= near => return Some(Vertical::BottomEdge),
        None => return None,
    };
    let by_value = |first: Vertical, second: Vertical| {
        if (value - high * 0.5).abs() <= near {
            Some(first)
        } else if (value - high).abs() <= near {
            Some(second)
        } else {
            None
        }
    };
    Vertical::ALL.into_iter().filter(|v| up_refers(*v) == refers).find_map(|v| match v {
        Vertical::Middle => by_value(Vertical::Middle, Vertical::TopEdge),
        Vertical::TopEdge => None,
        Vertical::BottomEdge => (value.abs() <= near).then_some(v),
        other => Some(other),
    })
}

/// The width of a Text callout whose Callout Width is 0, as a formula over the width of the shape it stands against, which `shape` names (`Sheet.4!Width`) and `now` is: that width where
/// both places are inside the shape (Left, Center or Right across, and Bottom, Middle or Top up), and else the larger of that and `least` (drawing units). What it gives now comes with it. The
/// census read Left with Above Shape (census step 2a); Below Shape, Top Edge and Bottom Edge are DiaCraft's by the far and edge places across.
pub(super) fn callout_width(shape: &str, now: f64, at: Position, least: f64) -> Written {
    let across = matches!(at.horizontal, Horizontal::Left | Horizontal::Center | Horizontal::Right);
    let up = matches!(at.vertical, Vertical::Bottom | Vertical::Middle | Vertical::Top);
    if across && up { (shape.to_owned(), now) } else { (format!("MAX({shape},{} in)", number_text(least)), now.max(least)) }
}

/// How every pin up of an item ends: half the item's own height under its top.
const OWN_HALF: &str = "-Height*0.5";

/// The pin up `y` of an item moved `lift` drawing units up (down where below 0). The move stands before the end every pin up of ours has, which tells it from one a person set.
pub(super) fn raised((formula, value): Written, lift: f64) -> Written {
    let moved = formula.strip_suffix(OWN_HALF).filter(|_| lift != 0.0).map(|head| format!("{head}{}{OWN_HALF}", plus(lift)));
    match moved {
        Some(moved) => (moved, value + lift),
        None => (formula, value),
    }
}

/// The box of the border round a stack at `position` against shape `host`: its pins and its size, `pad` drawing units wider on every side than the items, and the page's `outside` gap between the
/// stack and the shape at an outside place.
pub(super) fn border(host: u32, shape: (f64, f64), position: Position, stack: &[Boxed], pad: f64, outside: &Gap) -> Option<[Written; 4]> {
    if stack.is_empty() {
        return None;
    }
    let widest = stack.iter().map(|m| m.width).fold(0.0_f64, f64::max);
    let total: f64 = stack.iter().map(|m| m.height).sum();
    let widths = stack.iter().map(|m| format!("Sheet.{}!Width", m.id)).collect::<Vec<_>>().join(",");
    let sum = stack.iter().map(|m| format!("Sheet.{}!Height", m.id)).collect::<Vec<_>>().join("+");
    let (a, b) = across(position.horizontal);
    let (d, c) = up(position.vertical);
    let (way_x, way_y) = (way_across(position.horizontal), way_up(position.vertical));
    let room = number_text(pad * 2.0);
    // Items moved by different offsets: the border reaches from the one moved least to the one moved most.
    let least = stack.iter().map(|m| m.offset).fold(f64::INFINITY, f64::min);
    let most = stack.iter().map(|m| m.offset).fold(f64::NEG_INFINITY, f64::max);
    let (middle, spread) = ((least + most) * 0.5, most - least);
    Some([
        (
            format!("Sheet.{host}!Width*{}+MAX({widths})*{}{}{}", share(a), share(b), gap_term(way_x, outside), plus(middle)),
            shape.0 * a + widest * b + way_x * outside.length + middle,
        ),
        (
            format!("Sheet.{host}!Height*{}+({sum})*{}-({sum})*0.5{}", number_text(d), number_text(c), gap_term(way_y, outside)),
            shape.1 * d + total * c - total * 0.5 + way_y * outside.length,
        ),
        (format!("MAX({widths}){}+{room} in", plus(spread)), widest + spread + pad * 2.0),
        (format!("{sum}+{room} in"), total + pad * 2.0),
    ])
}

#[cfg(kani)]
mod kani_proofs {
    //! Where the items of a data graphic stand: the heights `pins` gives the members of a
    //! stack, the order of the seven places across, and the term `plus` adds to a formula for an offset.
    //!
    //! The laws of `pins` compare its numbers, so the lengths are ones whose sums and halves a double holds exactly (whole steps of a power of two, far from its 53 bits): with
    //! any lengths the code's sums are rounded, and an equality of rounded sums says nothing. The formulas are text the proofs do not read: `format!` makes an empty one (the
    //! engine's precedent, `draw/find/replace/kani_proofs.rs`), since the formatter of numbers runs past 300 s; every number a pin gives is still worked out by the code.
    use super::*;

    fn no_text(_: std::fmt::Arguments<'_>) -> String {
        String::new()
    }

    /// What `format!` makes of a template with words of its own, as each of `plus`'s has (`+`, `-` and ` in`): a text that is not empty.
    fn some_text(_: std::fmt::Arguments<'_>) -> String {
        String::from("x")
    }

    /// A number as a formula writes it: some digits. The law of `plus` does not read them.
    fn some_digits(_: f64) -> String {
        String::from("1")
    }

    /// `plus` for **every** length, NaN, the infinities and both zeros included: it adds no term exactly for a length of 0 (a negative zero too), and a term for every
    /// other, NaN included. The number's digits and the template's text are left to `number_text` and `format!` (stubbed by texts that are not empty).
    #[kani::proof]
    #[kani::stub(std::fmt::format, some_text)]
    #[kani::stub(crate::stencil::number_text, some_digits)]
    fn a_length_adds_no_term_exactly_when_it_is_0() {
        let length: f64 = kani::any();
        assert_eq!(plus(length).is_empty(), length == 0.0);
        kani::cover!((length == 0.0) & length.is_sign_negative(), "a negative zero");
        kani::cover!(length.is_nan(), "no number");
        kani::cover!(length < 0.0, "to the left");
        kani::cover!(length > 0.0, "to the right");
    }

    /// `pins` of a stack of one item at each of the seven places across, the item no wider than its shape, both widths **any** whole number of eighths of an inch up to
    /// almost 32 inches: the centres run left to right in the order of the places, far left first. An item wider than its shape is not so (its Left centre stands right of
    /// the Center one), which the cover shows: the order holds only for an item no wider than the shape.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_text)]
    #[kani::unwind(8)]
    fn the_places_across_run_left_to_right_for_an_item_no_wider_than_its_shape() {
        let (width, item) = (on_grid(0.125), on_grid(0.125));
        let stack = [Boxed { id: 2, width: item, height: 1.0, offset: 0.0 }];
        let mut xs = [0.0; 7];
        for (x, horizontal) in xs.iter_mut().zip(Horizontal::ALL) {
            let position = Position { horizontal, vertical: Vertical::Middle };
            let Some(((_, at), _)) = pins(1, (width, 1.0), position, &stack, 0, &Gap::NONE) else { panic!("a stack of one has its member") };
            *x = at;
        }
        if item <= width {
            for n in 1..xs.len() {
                assert!(xs[n - 1] <= xs[n]);
            }
        }
        kani::cover!((item > width) & (xs[2] > xs[3]), "an item wider than its shape: its Left centre right of the Center");
        kani::cover!((item == width) & (item > 0.0), "an item as wide as its shape");
    }

    /// A place up and down, picked by a symbolic index.
    fn vertical() -> Vertical {
        let pick: usize = kani::any();
        kani::assume(pick < Vertical::ALL.len());
        Vertical::ALL[pick]
    }

    /// Any whole number of steps from 0 to 255 of `step`, a power of two.
    fn on_grid(step: f64) -> f64 {
        f64::from(kani::any::<u8>()) * step
    }

    /// One of a few lengths, picked by a symbolic index: none, small, odd sixty-fourths and large.
    fn picked(lengths: &[f64]) -> f64 {
        let pick: usize = kani::any();
        kani::assume(pick < lengths.len());
        lengths[pick]
    }

    /// The heights of an item of a stack, for the smaller form.
    const ITEM_HEIGHTS: [f64; 6] = [0.0, 0.25, 0.375, 1.0, 2.75, 63.984375];

    /// The heights of a shape, for the smaller form.
    const SHAPE_HEIGHTS: [f64; 3] = [0.0, 1.0, 1000.5];

    /// The pins up of every member of `stack` at `vertical` on a shape `height` high, checked: the first member's top is the top of the stack where `up` puts it, each member
    /// stands under the one before and touches it (the bottom of one is the top of the next), and there is no member past the last.
    fn stands_as_one_box<const N: usize>(height: f64, vertical: Vertical, stack: &[Boxed; N]) {
        let position = Position { horizontal: Horizontal::FarRight, vertical };
        let mut ys = [0.0; N];
        for (index, y) in ys.iter_mut().enumerate() {
            let Some((_, (_, at))) = pins(1, (1.0, height), position, stack, index, &Gap::NONE) else { panic!("every member has its pins") };
            *y = at;
        }
        assert!(pins(1, (1.0, height), position, stack, N, &Gap::NONE).is_none());
        let (a, c) = up(vertical);
        let total: f64 = stack.iter().map(|m| m.height).sum();
        assert!(ys[0] + stack[0].height * 0.5 == height * a + total * c);
        for n in 1..N {
            assert!(ys[n - 1] - stack[n - 1].height * 0.5 == ys[n] + stack[n].height * 0.5);
        }
    }

    macro_rules! stack_of {
        ($name:ident, $members:literal, $shape:expr, $item:expr) => {
            /// `pins` for a stack of members of any heights of their set, at every place up and down a shape of any height of its set: the first member is on top of the stack
            /// where the place puts it, and each next member stands under the one before and touches it.
            #[kani::proof]
            #[kani::stub(std::fmt::format, no_text)]
            #[kani::unwind(8)]
            fn $name() {
                let vertical = vertical();
                let height: f64 = $shape;
                let stack: [Boxed; $members] = core::array::from_fn(|n| Boxed { id: 2 + n as u32, width: 1.0, height: $item, offset: 0.0 });
                stands_as_one_box(height, vertical, &stack);
                kani::cover!(vertical == Vertical::Below, "below the shape");
                kani::cover!(vertical == Vertical::Middle, "the middle");
                kani::cover!(vertical == Vertical::Above, "above the shape");
                kani::cover!(stack[1].height > stack[0].height, "a taller member under a shorter one");
                kani::cover!(stack[0].height == 0.0, "a member of no height");
            }
        };
    }

    // Lengths on a grid: shapes up to almost 32 inches in eighths, items up to almost 8 inches in thirty-seconds.
    stack_of!(a_stack_of_two_on_a_grid_stands_one_under_the_other, 2, on_grid(0.125), on_grid(0.03125));
    // The smaller form, for three members, whose grid ran past 600 s, and for heights past the grid: lengths picked from short lists.
    stack_of!(a_stack_of_two_of_picked_heights_stands_one_under_the_other, 2, picked(&SHAPE_HEIGHTS), picked(&ITEM_HEIGHTS));
    stack_of!(a_stack_of_three_of_picked_heights_stands_one_under_the_other, 3, picked(&SHAPE_HEIGHTS), picked(&ITEM_HEIGHTS));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// The vector: a 1 by 1 inch shape centred at (4, 4), so with its corner at (3.5, 3.5), and an item of 0.5 by 0.25 inch.
    #[test]
    fn the_fourteen_places_give_the_centres_of_the_vector() {
        let stack = [Boxed { id: 7, width: 0.5, height: 0.25, offset: 0.0 }];
        let at = |h: Horizontal, v: Vertical| {
            let ((_, x), (_, y)) = pins(1, (1.0, 1.0), Position { horizontal: h, vertical: v }, &stack, 0, &Gap::NONE).unwrap();
            (3.5 + x, 3.5 + y)
        };
        let across: Vec<f64> = Horizontal::ALL.iter().map(|h| at(*h, Vertical::Middle).0).collect();
        assert_eq!(across, [3.25, 3.5, 3.75, 4.0, 4.25, 4.5, 4.75]);
        let up: Vec<f64> = Vertical::ALL.iter().map(|v| at(Horizontal::Center, *v).1).collect();
        assert_eq!(up, [3.375, 3.5, 3.625, 4.0, 4.375, 4.5, 4.625]);
    }

    #[test]
    fn a_stack_stands_one_under_the_other_and_takes_the_place_as_one_box() {
        let stack = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.0 }, Boxed { id: 3, width: 1.0, height: 0.25, offset: 0.0 }];
        let middle = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
        let y = |n: usize| pins(1, (2.0, 1.0), middle, &stack, n, &Gap::NONE).unwrap().1.1;
        // The stack is 0.75 high about the middle, 0.5: its top is 0.875.
        assert_eq!(y(0), 0.625);
        assert_eq!(y(1), 0.25);
        assert!(pins(1, (2.0, 1.0), middle, &stack, 2, &Gap::NONE).is_none());
        assert!(border(1, (2.0, 1.0), middle, &[], 0.1, &Gap::NONE).is_none());
    }

    /// The formula of a pin, none for a number.
    fn formula_of(w: &Written) -> Option<&str> {
        (!w.0.is_empty()).then_some(w.0.as_str())
    }

    #[test]
    fn the_pins_of_an_own_place_refer_only_to_the_cells_its_place_needs_and_are_read_back_from_them() {
        let (gap, wide, own) = (Gap { length: 0.0625, per_inch: 1.0 }, (2.0, 0.5), (1.0, 0.25));
        for (h, v) in Horizontal::ALL.into_iter().zip(Vertical::ALL) {
            let (across, up) = (own_across("Sheet.4!Width", wide, h, 0.0, &gap), own_up("Sheet.4!Height", own, v, 0.0, &gap));
            assert_eq!(refers_of(&across.0, 4, Axis::Across), across_refers(h), "{h:?}: {}", across.0);
            assert_eq!(refers_of(&up.0, 4, Axis::Up), up_refers(v), "{v:?}: {}", up.0);
            assert_eq!(read_across(formula_of(&across), across.1, 4, 2.0, 0.001), Some(h), "{h:?}: {}", across.0);
            assert_eq!(read_up(formula_of(&up), up.1, 4, 1.0, 0.001), Some(v), "{v:?}: {}", up.0);
            assert!(ours_across(formula_of(&across), across.1, 4, h, 0.0) && ours_up(formula_of(&up), up.1, 4, v, 0.0), "{h:?} {v:?}");
        }
        // The values: the room stands between the shape and an item outside it, and Left Edge and Bottom Edge are numbers.
        assert_eq!(own_across("S", wide, Horizontal::FarLeft, 0.0, &gap).1, -0.25 - 0.0625);
        assert_eq!(own_across("S", wide, Horizontal::FarRight, 0.0, &gap).1, 2.0 + 0.25 + 0.0625);
        assert_eq!(own_up("S", own, Vertical::Above, 0.0, &gap).1, 1.0 + 0.125 + 0.0625);
        assert_eq!(own_across("S", wide, Horizontal::LeftEdge, 0.25, &gap), (String::new(), 0.25));
        assert_eq!(own_up("S", own, Vertical::BottomEdge, 0.0, &gap), (String::new(), 0.0));
        // A place of a number that is not 0 is none of the edges.
        assert_eq!(read_across(None, 0.5, 4, 2.0, 0.001), None);
        assert!(!ours_across(None, 0.5, 4, Horizontal::LeftEdge, 0.1181) && ours_across(None, -0.1181, 4, Horizontal::LeftEdge, 0.1181));
    }

    #[test]
    fn a_pin_is_told_ours_from_a_pin_a_person_wrote_by_the_cells_it_refers_to() {
        assert!(in_diacraft_form_across(&squeezed("Sheet.4!Width*1+Width*0.5+ThePage!User.msvDGCalloutGap"), 4));
        assert!(!in_diacraft_form_across(&squeezed("Sheet.4!Width*1.5"), 4));
        assert!(in_diacraft_form_up(&squeezed("Sheet.4!Height*0.5+(Height)*0.5-(0)-Height*0.5"), 4));
        // The reference's form of Far Right, with a gap scaled to the drawing, and one over another shape's width.
        assert_eq!(refers_of("Sheet.4!Width+Width*0.5+ThePage!User.msvDGCalloutGap*2", 4, Axis::Across), across_refers(Horizontal::FarRight));
        assert_eq!(refers_of("Sheet.9!Width", 4, Axis::Across), BTreeSet::from([Refers::Other]));
        assert!(
            !ours_across(Some("Sheet.4!Width*1.5"), 3.0, 4, Horizontal::FarRight, 0.0),
            "a person's formula over the shape alone is not Far Right's"
        );
    }

    #[test]
    fn a_lift_moves_an_item_up_and_its_pin_still_ends_as_ours_do() {
        let stack = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.0 }];
        let middle = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
        let (_, y) = pins(1, (2.0, 1.0), middle, &stack, 0, &Gap::NONE).unwrap();
        assert_eq!(raised(y.clone(), 0.0), y);
        let (formula, value) = raised(y.clone(), 0.25);
        assert!(formula.ends_with("+0.25 in-Height*0.5") && formula.starts_with(&pin_y_head(1, Vertical::Middle)), "{formula}");
        assert_eq!(value, y.1 + 0.25);
        assert!(raised(y.clone(), -0.25).0.ends_with("-0.25 in-Height*0.5"));
        // A formula that does not end so is not one of ours, and stays.
        assert_eq!(raised(("GUARD(1 in)".to_owned(), 1.0), 0.25), ("GUARD(1 in)".to_owned(), 1.0));
    }

    #[test]
    fn an_offset_moves_an_item_sideways_and_the_border_takes_it_in() {
        let moved = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.25 }, Boxed { id: 3, width: 1.0, height: 0.25, offset: 0.0 }];
        let right = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
        let ((formula, x), _) = pins(1, (2.0, 1.0), right, &moved, 0, &Gap::NONE).unwrap();
        assert!(formula.ends_with("+0.25 in"), "{formula}");
        assert_eq!(x, 2.75);
        assert!(!pins(1, (2.0, 1.0), right, &moved, 1, &Gap::NONE).unwrap().0.0.contains(" in"), "no offset, no term");
        // The items run from 2 to 3.25 across; the border is 0.1 wider on each side.
        let [(_, centre), _, (_, wide), _] = border(1, (2.0, 1.0), right, &moved, 0.1, &Gap::NONE).unwrap();
        assert!((centre - 2.625).abs() < 1e-12 && (wide - 1.45).abs() < 1e-12, "{centre} {wide}");
    }
}
