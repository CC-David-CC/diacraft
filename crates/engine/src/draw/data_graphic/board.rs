//! The box an item is drawn in when its style is not one of DiaCraft's designs: the Text callout (`callout`), the Progress bar (`progress`) and the other data bars (`bar_styles`) say which
//! parts it has and where, and this makes them the group a member is, as a design's recipe is made one (`build`).

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Shape, Text, TextPart, Value};

use super::build::{Graphic, Letters, Part, Share, Stand, UNITS_PER_INCH, group, member, put, user_formula, user_number};
use super::{Linked, MAX_ROW, MIN_ROW, SHARE_ROW, linked_rows, range_formula};
use crate::draw::decor::Ink;

/// A line of words of `points`, in units of 1/96 inch: the letters and a little room over and under them.
pub(super) fn line_of(points: f64) -> f64 {
    points * UNITS_PER_INCH / 72.0 * 1.25
}

/// The words of a part of an item: its size of `points`, in the ink of an item's words, standing `align` (0 left, 1 centre, 2 right).
pub(super) fn words(name: &'static str, frame: (f64, f64, f64, f64), points: f64, align: u8) -> Part {
    Part::new(name, frame).rectangle().text(letters(points, align))
}

/// The letters of the words of an item of `points`, standing `align`.
pub(super) fn letters(points: f64, align: u8) -> Letters {
    Letters { size: points * UNITS_PER_INCH / 72.0, ink: Ink::Black, align }
}

/// What an item says of itself by the field it reads: `Default` is the field's name. Empty when the item has no label.
pub(super) fn label_of<'a>(label: Option<&'a str>, name: &'a str) -> &'a str {
    match label {
        None => name,
        Some(text) if text.eq_ignore_ascii_case("Default") || text.eq_ignore_ascii_case("[Default]") => name,
        Some(text) => text,
    }
}

/// The `User` row of the group that holds the share of value `n` (counted from 1) of an item that draws several.
pub(super) fn share_row(n: usize) -> String {
    if n <= 1 { SHARE_ROW.to_owned() } else { format!("{SHARE_ROW}{n}") }
}

/// An item laid out: its parts and what they read.
pub(super) struct Board {
    /// Its width and height in units of 1/96 inch on paper.
    pub size: (f64, f64),
    /// What it draws, in drawing order.
    pub parts: Vec<Part>,
    /// The words of the parts that say them themselves, by the part's name.
    pub says: Vec<(&'static str, String)>,
    /// The part that is filled from the left to the share of the range.
    pub bar: Option<&'static str>,
    /// The parts that are filled white.
    pub white: Vec<&'static str>,
    /// What the group reads of its shape.
    pub linked: Linked,
    /// What it reads for the values after the first, in a style that draws several: each with its number, 2 to 5.
    pub more: Vec<(usize, Linked)>,
    /// The parts that show a field: the part's name, and the formula and picture it shows.
    pub tags: Vec<(&'static str, String, Option<String>)>,
    /// Which way it stands from its place, in steps of `settings::offset_amount`: 1 to the right, -1 to the left, 0 for none (its Callout Offset).
    pub way: f64,
    /// How many times as wide and as high as its drawing it stands: its Callout Width or Callout Height.
    pub stretch: (f64, f64),
}

/// The share of a value, 0 where it is not a number.
fn share_now(linked: &Linked) -> f64 {
    match linked {
        Linked::Number { share, .. } => *share,
        Linked::No | Linked::Text { .. } => 0.0,
    }
}

/// The `User` rows of the value `n` after the first: its ends and the share of them it is.
fn value_rows(n: usize, linked: &Linked) -> Vec<Arc<Row>> {
    let Linked::Number { source, min, max, share, .. } = linked else { return Vec::new() };
    let (low, high) = (format!("{MIN_ROW}{n}"), format!("{MAX_ROW}{n}"));
    vec![user_number(&low, *min), user_number(&high, *max), user_formula(&share_row(n), range_formula(source, &low, &high), *share)]
}

impl Board {
    /// How many ids its shapes take: the group's and one for each part.
    pub fn ids(&self) -> usize {
        self.parts.len() + 1
    }

    /// Its size in the drawing units of a page, `k` of them to a paper inch.
    pub fn size_on(&self, k: f64) -> (f64, f64) {
        (self.size.0 * self.stretch.0 / UNITS_PER_INCH * k, self.size.1 * self.stretch.1 / UNITS_PER_INCH * k)
    }

    /// The group `id` that draws it, its parts numbered after it. Its place is the caller's.
    pub fn shape(&self, id: u32, k: f64) -> Shape {
        let cell_of = |n: usize| format!("Sheet.{id}!User.{}", share_row(n));
        let cells: Vec<(usize, String)> = std::iter::once(1).chain(self.more.iter().map(|(n, _)| *n)).map(|n| (n, cell_of(n))).collect();
        let share = Share { reference: cell_of(1), value: share_now(&self.linked), words: false };
        let size = self.size_on(k);
        let graphic = Graphic { id, field: self.size, size };
        let members = self
            .parts
            .iter()
            .zip(1_u32..)
            .map(|(part, n)| {
                let name = part.name.as_str();
                let drawn = if self.bar == Some(name) { part.clone().bar_from_left(&share) } else { part.clone().bound(&cells) };
                let mut shape = member(id.saturating_add(n), &drawn, graphic);
                if let Some((_, said)) = self.says.iter().find(|(n, _)| *n == name) {
                    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(said.as_str()))], ..Text::default() }));
                }
                if self.white.contains(&name) {
                    let sheet = Arc::make_mut(&mut shape.sheet);
                    let white = Cell::with_formula("RGB(255,255,255)", Some(Value::from_text("#ffffff")));
                    put(sheet, "FillForegnd", white);
                }
                shape
            })
            .collect();
        let mut rows = linked_rows(&self.linked);
        for (n, linked) in &self.more {
            rows.extend(value_rows(*n, linked));
        }
        group(id, members, size, &Stand::At(0.0, 0.0), rows)
    }
}
