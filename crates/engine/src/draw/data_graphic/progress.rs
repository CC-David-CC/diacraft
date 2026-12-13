//! The Progress bar, the style a Data Bar item has unless another is named: a bar that is empty at the minimum and full at the maximum
//! With a label and the value where the details say.
//!
//! * Our rule: the reference's drawing is not described, and DiaCraft's look is its own. The bar is an inch long, white with a teal outline and filled with a light teal
//!   from the left to the value's share of the range. Label Position Top or Bottom gives the label a line of its own, Left or Right a column beside the bar. Value Position Interior draws the
//!   value on the bar, the others as the label's do; a label and a value on one side stand with the label outermost. A label and a value both Interior share the bar, the label on the left.
//!   The label is not drawn where it is empty. A Callout Width that is not 0 is how wide the whole item is.

use super::bar_styles::{self, Grows};
use super::board::{Board, label_of, line_of, words};
use super::build::Part;
use super::definition::Item;
use super::settings;
use super::{FIELD_PART, Linked, TAG_PART};
use crate::draw::decor::Ink;

/// The length of the bar and its height where no words make it higher, in units.
const LENGTH: f64 = 96.0;
const HIGH: f64 = 14.0;
/// The width of a column of words beside the bar for each point of their size, in units: 48 units for 8 point letters.
const PER_POINT: f64 = 6.0;
/// The room between a column of words and the bar, in units.
const BETWEEN: f64 = 3.0;

/// What may stand beside the bar.
#[derive(Clone, Copy, PartialEq)]
enum Word {
    Label,
    Value,
}

/// A word's place: which it is, its left, top, width and height, and how its letters stand there.
type Place = (Word, (f64, f64, f64, f64), u8);

/// The progress bar of `item`: `name` is what its field is called, `tag` the formula and picture its value is shown by, `linked` what it reads.
pub(super) fn draw(item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let label_points = settings::points(item, "Label Font Size", 8.0);
    let value_points = settings::points(item, "Value Font Size", 8.0);
    let label_side = settings::choice(item, "Label Position", &["Top", "Bottom", "Left", "Right", "Interior", "Not Shown"]);
    let value_side = settings::choice(item, "Value Position", &["Interior", "Top", "Bottom", "Left", "Right", "Not Shown"]);
    let said = label_of(settings::text(item, "Label"), name);
    let label = label_side != "Not Shown" && !said.is_empty();
    let value = value_side != "Not Shown";
    let points = |word: Word| match word {
        Word::Label => label_points,
        Word::Value => value_points,
    };
    // The words on a side, the ones given first outermost on the left and the top, and the other way round on the right and the foot.
    let at = |side: &str, first: Word, second: Word| -> Vec<Word> {
        let here = |word: Word| match word {
            Word::Label => label && label_side == side,
            Word::Value => value && value_side == side,
        };
        [first, second].into_iter().filter(|w| here(*w)).collect()
    };
    let (left, right) = (at("Left", Word::Label, Word::Value), at("Right", Word::Value, Word::Label));
    let (top, foot) = (at("Top", Word::Label, Word::Value), at("Bottom", Word::Value, Word::Label));
    let inside: Vec<Word> = at("Interior", Word::Label, Word::Value);
    // The bar is high enough for the words on it and beside it.
    let on_it = left.iter().chain(&right).chain(&inside).map(|w| line_of(points(*w)));
    let high = on_it.fold(HIGH, f64::max);
    let column = |word: Word| points(word) * PER_POINT;
    let bar_left: f64 = left.iter().map(|w| column(*w) + BETWEEN).sum();
    let bar_top: f64 = top.iter().map(|w| line_of(points(*w))).sum();
    let mut places: Vec<Place> = Vec::new();
    let mut y = 0.0;
    for word in &top {
        let line = line_of(points(*word));
        places.push((*word, (bar_left, y, LENGTH, line), 1));
        y += line;
    }
    let mut x = 0.0;
    for word in &left {
        places.push((*word, (x, bar_top, column(*word), high), 2));
        x += column(*word) + BETWEEN;
    }
    // One word on the bar stands in the middle of it; two share it, the first at its left end and the second at its right.
    match inside.as_slice() {
        [word] => places.push((*word, (bar_left, bar_top, LENGTH, high), 1)),
        [first, second] => {
            places.push((*first, (bar_left, bar_top, LENGTH * 0.5, high), 0));
            places.push((*second, (bar_left + LENGTH * 0.5, bar_top, LENGTH * 0.5, high), 2));
        }
        _ => {}
    }
    let mut x = bar_left + LENGTH;
    for word in &right {
        places.push((*word, (x + BETWEEN, bar_top, column(*word), high), 0));
        x += BETWEEN + column(*word);
    }
    let mut y = bar_top + high;
    for word in &foot {
        let line = line_of(points(*word));
        places.push((*word, (bar_left, y, LENGTH, line), 1));
        y += line;
    }
    let size = (x, y);
    let bar = (bar_left, bar_top, LENGTH, high);
    let mut parts = vec![
        Part::new(FIELD_PART, (0.0, 0.0, size.0, size.1)).rectangle(),
        Part::new("track", bar).rectangle().fill(Ink::Paper).stroke(Ink::Teal, 1.0),
        Part::new("bar", bar).fill(Ink::Mist),
    ];
    // The label first, then the value, whatever their places.
    let mut says = Vec::new();
    if let Some((_, frame, align)) = places.iter().find(|p| p.0 == Word::Label) {
        parts.push(words("label", *frame, label_points, *align));
        says.push(("label", said.to_owned()));
    }
    let tags = places
        .iter()
        .find(|p| p.0 == Word::Value)
        .map(|(_, frame, align)| {
            parts.push(words(TAG_PART, *frame, value_points, *align));
            (TAG_PART, tag.0, tag.1)
        })
        .into_iter()
        .collect();
    let way = settings::callout_way(item);
    let stretch = bar_styles::stretch(item, "Callout Width", size, Grows::Wide);
    Board { size, parts, says, bar: Some("bar"), white: vec!["track"], linked, more: Vec::new(), tags, way, stretch }
}
