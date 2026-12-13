//! Where the label and the value of a data bar stand round its drawing: above or under it on lines of their own, beside it in columns, or inside it. On one side the label stands
//! outermost; two words inside share the place, the label at its left.

use super::super::board::line_of;

/// The room between a column of words and the drawing, in units.
const BETWEEN: f64 = 3.0;
/// The width of a column of a label and of a value for each point of its letters, in units: 48 and 32 units for 8 point letters.
const LABEL_PER_POINT: f64 = 6.0;
const VALUE_PER_POINT: f64 = 4.0;

/// Where a label or a value stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Hidden,
    Left,
    Right,
    Top,
    Bottom,
    Interior,
}

impl Side {
    /// The place a choice of Label Position or Value Position names, in any letter case.
    pub fn named(text: &str) -> Option<Side> {
        [
            ("Not Shown", Side::Hidden),
            ("Left", Side::Left),
            ("Right", Side::Right),
            ("Top", Side::Top),
            ("Bottom", Side::Bottom),
            ("Interior", Side::Interior),
        ]
        .into_iter()
        .find(|(word, _)| word.eq_ignore_ascii_case(text.trim()))
        .map(|(_, side)| side)
    }
}

/// A word to place: where, the size of its letters, and how many lines it takes there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Word {
    pub side: Side,
    pub points: f64,
    pub lines: u8,
}

/// A box of words (left, top, width, height) and how its letters stand there: 0 left, 1 centre, 2 right.
pub(super) type Place = ((f64, f64, f64, f64), u8);

/// A drawing with its words round it, from the left and top of the whole.
#[derive(Debug)]
pub(super) struct Cell {
    pub size: (f64, f64),
    /// The box of the drawing: left, top, width, height.
    pub body: (f64, f64, f64, f64),
    pub label: Option<Place>,
    pub value: Option<Place>,
}

#[derive(Clone, Copy, PartialEq)]
enum Which {
    Label,
    Value,
}

fn high(word: Word) -> f64 {
    line_of(word.points) * f64::from(word.lines.max(1))
}

fn wide(which: Which, word: Word) -> f64 {
    word.points * if which == Which::Label { LABEL_PER_POINT } else { VALUE_PER_POINT }
}

/// A drawing of `(width, height)` units with the label and the value round it. `interior` is where words inside it stand, from its left and top (the whole of it where none), and a
/// drawing that is `taller` grows to hold the words on it and beside it.
pub(super) fn arrange(
    (width, height): (f64, f64),
    interior: Option<(f64, f64, f64, f64)>,
    taller: bool,
    label: Option<Word>,
    value: Option<Word>,
) -> Cell {
    // The words of a side, the label first where `label_first` says: first is leftmost or highest.
    let on = |side: Side, label_first: bool| -> Vec<(Which, Word)> {
        let mut found: Vec<(Which, Word)> = [(Which::Label, label), (Which::Value, value)]
            .into_iter()
            .filter_map(|(which, w)| w.filter(|w| w.side == side).map(|w| (which, w)))
            .collect();
        if !label_first {
            found.reverse();
        }
        found
    };
    let (left, right) = (on(Side::Left, true), on(Side::Right, false));
    let (top, foot) = (on(Side::Top, true), on(Side::Bottom, false));
    let inside = on(Side::Interior, true);
    let beside = left.iter().chain(&right).map(|(_, w)| high(*w)).fold(0.0, f64::max);
    let height = if taller { inside.iter().map(|(_, w)| high(*w)).fold(height.max(beside), f64::max) } else { height };
    let row = height.max(beside);
    let inner = top.iter().chain(&foot).map(|(which, w)| wide(*which, *w)).fold(width, f64::max);
    let columns = |words: &[(Which, Word)]| words.iter().map(|(which, w)| wide(*which, *w) + BETWEEN).sum::<f64>();
    let lines = |words: &[(Which, Word)]| words.iter().map(|(_, w)| high(*w)).sum::<f64>();
    let (left_wide, top_high) = (columns(&left), lines(&top));
    let body = (left_wide + (inner - width) * 0.5, top_high + (row - height) * 0.5, width, height);
    let mut places: Vec<(Which, Place)> = Vec::new();
    let mut y = 0.0;
    for (which, w) in &top {
        places.push((*which, ((left_wide, y, inner, high(*w)), 1)));
        y += high(*w);
    }
    let mut x = 0.0;
    for (which, w) in &left {
        places.push((*which, ((x, top_high, wide(*which, *w), row), 2)));
        x += wide(*which, *w) + BETWEEN;
    }
    let (ix, iy, iw, ih) = interior.map_or(body, |(l, t, w, h)| (body.0 + l, body.1 + t, w, h));
    match inside.as_slice() {
        [(which, _)] => places.push((*which, ((ix, iy, iw, ih), 1))),
        [(first, _), (second, _)] => {
            places.push((*first, ((ix, iy, iw * 0.5, ih), 0)));
            places.push((*second, ((ix + iw * 0.5, iy, iw * 0.5, ih), 2)));
        }
        _ => {}
    }
    let mut x = left_wide + inner;
    for (which, w) in &right {
        places.push((*which, ((x + BETWEEN, top_high, wide(*which, *w), row), 0)));
        x += BETWEEN + wide(*which, *w);
    }
    let mut y = top_high + row;
    for (which, w) in &foot {
        places.push((*which, ((left_wide, y, inner, high(*w)), 1)));
        y += high(*w);
    }
    let find = |which: Which| places.iter().find(|p| p.0 == which).map(|p| p.1);
    Cell { size: (x, y), body, label: find(Which::Label), value: find(Which::Value) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn word(side: Side) -> Option<Word> {
        Some(Word { side, points: 8.0, lines: 1 })
    }

    #[test]
    fn every_place_of_two_words_lies_inside_the_cell_and_apart() {
        let sides = [Side::Hidden, Side::Left, Side::Right, Side::Top, Side::Bottom, Side::Interior];
        for label in sides {
            for value in sides {
                for taller in [false, true] {
                    let cell = arrange((60.0, 20.0), None, taller, word(label), word(value));
                    let boxes: Vec<(f64, f64, f64, f64)> =
                        [Some(cell.body), cell.label.map(|p| p.0), cell.value.map(|p| p.0)].into_iter().flatten().collect();
                    for (l, t, w, h) in boxes {
                        assert!(l >= -1e-9 && t >= -1e-9 && l + w <= cell.size.0 + 1e-9 && t + h <= cell.size.1 + 1e-9, "{label:?} {value:?}");
                    }
                    assert_eq!(cell.label.is_some(), label != Side::Hidden);
                    assert_eq!(cell.value.is_some(), value != Side::Hidden);
                    if let (Some((a, _)), Some((b, _))) = (cell.label, cell.value) {
                        let apart = a.0 + a.2 <= b.0 + 1e-9 || b.0 + b.2 <= a.0 + 1e-9 || a.1 + a.3 <= b.1 + 1e-9 || b.1 + b.3 <= a.1 + 1e-9;
                        assert!(apart, "{label:?} {value:?}: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_place_is_named_in_any_letter_case() {
        assert_eq!(Side::named("not shown"), Some(Side::Hidden));
        assert_eq!(Side::named(" Interior "), Some(Side::Interior));
        assert_eq!(Side::named("under"), None);
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harness of where a data bar's value stands round its drawing ([`arrange`]), `a_hidden_label_leaves_the_value_inside_the_cell`: the
    //! label hidden, and the six places of the value walked one by one: a drawing that grows or not, its width 60 or 0 and height 20, alone or with 26 units at its right for
    //! words inside (as the ratings give it), letters of 8 or 36 points on one or two lines. Then the label and the value are placed exactly when not hidden, the
    //! drawing, the label and the value lie inside the cell, exactly, with no allowance, and the label and the value do not overlap. An exact binary64 model over
    //! more picks (widths 60, 13.3 and 0, heights 20 and 7.7, 8, 10.5 and 36 points: 31,104 cases) finds no case short by any rounding.
    //!
    //! This is the one smaller retry of the first form, which picked the value's place as well (any of six) and took more sizes: CBMC ran out of memory (20 GB) for a
    //! hidden label and for a label at the left, as the lists of words on each side then have a symbolic length.
    //!
    //! **Proved, then taken out:** the same law with the label at the left, right, top, bottom or inside (one harness each, the value at each of the six places):
    //! 304 s, 307 s, 255 s, 319 s and 329 s alone, over the 200 s a harness is kept at (`cargo xtask kani` gives each 300 s at `-j 4`). Their macro lines were:
    //! `the_words_stand_round_the_drawing!(a_label_at_the_left_and_the_value_lie_inside_the_cell_apart, Side::Left)`, and likewise for `right`, `top`, `bottom`
    //! and `a_label_inside_and_the_value_lie_inside_the_cell_apart` with `Side::Interior`. The unit test `every_place_of_two_words_lies_inside_the_cell_and_apart`
    //! checks every pair of places at one size.
    //!
    //! Called: `arrange((f64, f64), Option<(f64, f64, f64, f64)>, bool, Option<Word>, Option<Word>) -> Cell`, `Side`, `Word` and `Cell`'s fields.

    use super::{Side, Word, arrange};

    const SIDES: [Side; 6] = [Side::Hidden, Side::Left, Side::Right, Side::Top, Side::Bottom, Side::Interior];

    /// One of `list`.
    fn pick<T: Copy, const N: usize>(list: [T; N]) -> T {
        let at: usize = kani::any();
        kani::assume(at < N);
        list[at]
    }

    /// Whether the box `(left, top, width, height)` lies inside a cell of `size`.
    fn inside(size: (f64, f64), (left, top, width, height): (f64, f64, f64, f64)) -> bool {
        (left >= 0.0) & (top >= 0.0) & (left + width <= size.0) & (top + height <= size.1)
    }

    macro_rules! the_words_stand_round_the_drawing {
        ($name:ident, $label:expr) => {
            #[kani::proof]
            #[kani::unwind(8)]
            fn $name() {
                let (drawn, high) = (pick([60.0, 0.0]), 20.0);
                let within: bool = kani::any();
                let (wide, interior) = if within { (drawn + 26.0, Some((drawn, 0.0, 26.0, high))) } else { (drawn, None) };
                let label = Word { side: $label, points: pick([8.0, 36.0]), lines: pick([1, 2]) };
                let (points, lines) = (pick([8.0, 36.0]), pick([1, 2]));
                let taller: bool = kani::any();
                for side in SIDES {
                    let value = Word { side, points, lines };
                    let cell = arrange((wide, high), interior, taller, Some(label), Some(value));
                    assert_eq!(cell.label.is_some(), label.side != Side::Hidden);
                    assert_eq!(cell.value.is_some(), side != Side::Hidden);
                    assert!(inside(cell.size, cell.body));
                    if let Some((frame, align)) = cell.label {
                        assert!(inside(cell.size, frame) & (align <= 2));
                    }
                    if let Some((frame, align)) = cell.value {
                        assert!(inside(cell.size, frame) & (align <= 2));
                    }
                    if let (Some((a, _)), Some((b, _))) = (cell.label, cell.value) {
                        let apart = (a.0 + a.2 <= b.0) | (b.0 + b.2 <= a.0) | (a.1 + a.3 <= b.1) | (b.1 + b.3 <= a.1);
                        assert!(apart);
                    }
                    kani::cover!(taller & within & (side == Side::Interior), "words inside a drawing that grows");
                }
            }
        };
    }

    the_words_stand_round_the_drawing!(a_hidden_label_leaves_the_value_inside_the_cell, Side::Hidden);
}
