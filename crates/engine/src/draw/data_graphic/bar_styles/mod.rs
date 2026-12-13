//! The Data Bar styles of the reference: the thirteen names, the Details each lists, as a measurement read them
//! (2026-12-11), and DiaCraft's drawing of the twelve that are not the Progress bar (`progress`): the Data bars (`bars`), the dials and thermometers (`dials`), the ratings (`ratings`)
//! and the graphs of several values (`columns`). Where a label and a value stand round a drawing is `layout`'s.
//!
//! * Our rule. People rating, Thermometer, Multi-bar graph, Stacked bar 1 and Stacked bar 2 draw several values: the item's own field first, then the fields Field 2 to
//!   Field 5 name, each with its own label (Label 1 to Label 5, `Default` its field's name). A Field that is \[Not used\] or that a shape does not have draws nothing. The values of
//!   Multi-bar graph lie between its Minimum Value and Maximum Value; the other four have no such rows, so theirs lie between 0 and 100.
//! * Our rule. A Callout Width that is not 0 is how wide the item stands, in inches, or points with `pt`; on the Progress circle, the Thermometer, Multi-bar graph and
//!   Stacked bar 2 a Callout Height is how high. The bars that lie grow sideways only, Multi-bar graph and Stacked bar 2 upward only, and the dials, the ratings and the thermometers
//!   keep their proportions. 0 is the style's own size.
//! * Our rule: the reference's drawings are not described, and DiaCraft's looks are its own. One drawing for each name, inside the item's box, at the item's place.

mod bars;
mod columns;
mod dials;
mod layout;
mod ratings;

use self::layout::{Cell, Side, Word, arrange};
use super::board::{Board, label_of, words};
use super::build::{Part, Share, UNITS_PER_INCH, slot};
use super::definition::Item;
use super::settings;
use super::{FIELD_PART, Linked, TAG_PART};

/// What Field 2 to Field 5 say where they name no field.
pub const NOT_USED: &str = "[Not used]";

/// The Details that size an item.
const WIDTH: &str = "Callout Width";
const HEIGHT: &str = "Callout Height";
const FIELD_ROWS: [&str; 4] = ["Field 2", "Field 3", "Field 4", "Field 5"];
const LABEL_ROWS: [&str; 5] = ["Label 1", "Label 2", "Label 3", "Label 4", "Label 5"];
/// The parts that show the labels and the values, by the number of the value.
const LABEL_PARTS: [&str; 5] = ["label", "label2", "label3", "label4", "label5"];
const TAG_PARTS: [&str; 5] = [TAG_PART, "tag2", "tag3", "tag4", "tag5"];

/// The number of the value a Details row names the field of: `Field 3` is 3.
pub fn field_number(name: &str) -> Option<usize> {
    FIELD_ROWS.iter().position(|row| row.eq_ignore_ascii_case(name)).map(|n| n + 2)
}

/// Whether a style draws the fields that Field 2 to Field 5 name beside the item's own.
pub fn takes_fields(style: &str) -> bool {
    matches!(style, "People rating" | "Thermometer" | "Multi-bar graph" | "Stacked bar 1" | "Stacked bar 2")
}

/// The Details a new item of the data bar style `style` has: each one's caption and the value it starts with, in the order they are listed (`settings::bar_table`); `None` for a style that is
/// not one of the reference's thirteen.
pub fn details(style: &str) -> Option<Vec<(&'static str, &'static str)>> {
    settings::bar_table(style).map(|table| table.iter().map(|d| (d.caption, d.default)).collect())
}

/// The value the setting `name` of a new item of `style` has, empty where the style has no such setting.
fn default_of(style: &str, name: &str) -> &'static str {
    settings::bar_table(style).and_then(|table| table.iter().find(|d| d.caption == name)).map_or("", |d| d.default)
}

/// What the Details list of a data bar shows for the value of the setting `name`: `[Default]` for a label that takes its field's name, and else the value as it is.
pub fn shown_detail<'a>(name: &str, value: &'a str) -> &'a str {
    let label = name.eq_ignore_ascii_case("Label") || LABEL_ROWS.iter().any(|row| row.eq_ignore_ascii_case(name));
    if label && value.eq_ignore_ascii_case("Default") { "[Default]" } else { value }
}

/// How a drawing takes a width or a height of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grows {
    /// Wider or narrower, as high as it was.
    Wide,
    /// Higher or lower, as wide as it was.
    Tall,
    /// In proportion.
    Both,
}

/// How many times as wide and as high as its drawing, of `size` units, an item stands for the length its setting `name` says: `Callout Height` is a height and any other a width, in
/// inches, or points with `pt`. 0, and a setting that is no length, are the drawing's own size.
pub(super) fn stretch(item: &Item, name: &str, size: (f64, f64), grows: Grows) -> (f64, f64) {
    let asked = settings::inches(item, name, 0.0, (0.0, 20.0));
    if asked <= 0.0 {
        return (1.0, 1.0);
    }
    let along = if name == HEIGHT { size.1 } else { size.0 };
    let times = asked.max(0.25) * UNITS_PER_INCH / along;
    if !(times.is_finite() && times > 0.0) {
        return (1.0, 1.0);
    }
    match grows {
        Grows::Wide => (times, 1.0),
        Grows::Tall => (1.0, times),
        Grows::Both => (times, times),
    }
}

/// A value a data bar draws.
pub(super) struct Reading {
    /// Which value of the item it is: 1 for its own field, 2 to 5 for the fields Field 2 to Field 5 name.
    pub number: usize,
    /// What its field is called, which a label that says `Default` shows.
    pub name: String,
    /// The formula and the picture its words show it by.
    pub shows: (String, Option<String>),
    /// What it reads, between its ends.
    pub linked: Linked,
}

/// A value as a drawing takes it.
struct Shown<'a> {
    number: usize,
    /// The share of its range it is, which the geometry follows.
    share: Share,
    /// What its label says; empty where it has none.
    label: &'a str,
    shows: &'a (String, Option<String>),
}

/// What the drawing of an item made: its size, and its parts with the words some say and the fields others show.
#[derive(Default)]
struct Composed {
    size: (f64, f64),
    parts: Vec<Part>,
    says: Vec<(&'static str, String)>,
    tags: Vec<(&'static str, String, Option<String>)>,
}

/// The part name of a value's label or words, by its number.
fn named(names: [&'static str; 5], number: usize) -> Option<&'static str> {
    number.checked_sub(1).and_then(|n| names.get(n)).copied()
}

impl Composed {
    /// The label of the value `of` in the part `part`.
    fn label(&mut self, of: &Shown<'_>, part: Part) {
        let Some(name) = named(LABEL_PARTS, of.number) else { return };
        self.parts.push(part);
        self.says.push((name, of.label.to_owned()));
    }

    /// The words of the value `of` in the part `part`, which show its field.
    fn value(&mut self, of: &Shown<'_>, part: Part) {
        let Some(name) = named(TAG_PARTS, of.number) else { return };
        self.parts.push(part);
        self.tags.push((name, of.shows.0.clone(), of.shows.1.clone()));
    }
}

/// Where the labels and values go, and how big their letters are.
#[derive(Clone, Copy)]
struct Letting {
    label: Side,
    value: Side,
    label_points: f64,
    value_points: f64,
}

/// The size of one value's drawing, its words apart, and where words said to be Interior stand in it (left, top, width, height): the whole of it where none.
struct Body {
    size: (f64, f64),
    interior: Option<(f64, f64, f64, f64)>,
}

impl Body {
    /// A drawing whose words stand over it.
    fn whole(width: f64, height: f64) -> Body {
        Body { size: (width, height), interior: None }
    }
}

/// How the values of a style stand together.
#[derive(Clone, Copy, PartialEq)]
enum Together {
    /// One value.
    One,
    /// The values one under another.
    Rows,
    /// The values side by side, standing on one line.
    Columns,
}

/// What a drawing draws in the box `(left, top, width, height)` for the share of the value of that number.
type Draws = fn((f64, f64, f64, f64), &Share, usize) -> Vec<Part>;

/// The drawing of a value, one for each.
struct Pieces {
    together: Together,
    /// Its size, by whether words stand inside it.
    body: fn(bool) -> Body,
    /// Whether it gets higher to hold the words on it and beside it.
    taller: bool,
    /// What it draws.
    parts: Draws,
    /// The setting that sizes the item, and how.
    sized_by: &'static str,
    grows: Grows,
}

/// How a style is drawn.
enum Drawing {
    /// One drawing for each value.
    Each(Pieces),
    /// One bar of every value end to end, lying or standing.
    Stack { upward: bool },
}

/// How the style `style` is drawn here; `None` for the Progress bar and DiaCraft's own styles, drawn elsewhere.
fn drawing(style: &str) -> Option<Drawing> {
    Some(match style {
        "Data bar 1" => Drawing::Each(bars::ONE),
        "Data bar 2" => Drawing::Each(bars::TWO),
        "Data bar 3" => Drawing::Each(bars::THREE),
        "Data bar 4" => Drawing::Each(bars::FOUR),
        "Progress circle" => Drawing::Each(dials::CIRCLE),
        "Speedometer" => Drawing::Each(dials::SPEEDOMETER),
        "Thermometer" => Drawing::Each(dials::THERMOMETER),
        "People rating" => Drawing::Each(ratings::PEOPLE),
        "Star rating" => Drawing::Each(ratings::STARS),
        "Multi-bar graph" => Drawing::Each(columns::GRAPH),
        "Stacked bar 1" => Drawing::Stack { upward: false },
        "Stacked bar 2" => Drawing::Stack { upward: true },
        _ => return None,
    })
}

/// Whether the style `style` is drawn here.
pub(super) fn draws(style: &str) -> bool {
    drawing(style).is_some()
}

/// The room between the drawings of two values, sideways and up and down, in units.
const BESIDE: f64 = 4.0;
const UNDER: f64 = 3.0;

/// The values one drawing each, and where they stand together.
fn each(made: &mut Composed, pieces: &Pieces, values: &[Shown<'_>], letting: Letting) {
    let inside = letting.label == Side::Interior || letting.value == Side::Interior;
    let cells: Vec<Cell> = values
        .iter()
        .map(|v| {
            let body = (pieces.body)(inside);
            let label = (!v.label.is_empty()).then_some(Word { side: letting.label, points: letting.label_points, lines: 1 });
            let value = Some(Word { side: letting.value, points: letting.value_points, lines: 1 });
            arrange(body.size, body.interior, pieces.taller, label, value)
        })
        .collect();
    let widest = cells.iter().map(|c| c.size.0).fold(0.0, f64::max);
    let highest = cells.iter().map(|c| c.size.1).fold(0.0, f64::max);
    let (mut across, mut down) = (0.0, 0.0);
    for (v, cell) in values.iter().zip(&cells) {
        let (x, y) = if pieces.together == Together::Columns { (across, highest - cell.size.1) } else { (0.0, down) };
        let moved = |(left, top, width, height): (f64, f64, f64, f64)| (left + x, top + y, width, height);
        made.parts.extend((pieces.parts)(moved(cell.body), &v.share, v.number));
        if let (Some((frame, align)), Some(name)) = (cell.label, named(LABEL_PARTS, v.number)) {
            made.label(v, words(name, moved(frame), letting.label_points, align));
        }
        if let (Some((frame, align)), Some(name)) = (cell.value, named(TAG_PARTS, v.number)) {
            made.value(v, words(name, moved(frame), letting.value_points, align));
        }
        across += cell.size.0 + BESIDE;
        down += cell.size.1 + UNDER;
    }
    made.size = if pieces.together == Together::Columns { (across - BESIDE, highest) } else { (widest, down - UNDER) };
}

/// The data bar of `item` that shows `readings`, the first the item's own field; `None` for a style that is not drawn here and for no value.
pub(super) fn draw(item: &Item, readings: Vec<Reading>) -> Option<Board> {
    let style = item.style.as_str();
    let drawing = drawing(style)?;
    let side = |name: &str| settings::text(item, name).and_then(Side::named).or_else(|| Side::named(default_of(style, name))).unwrap_or(Side::Hidden);
    let size_of = |name: &str| {
        let own = default_of(style, name).strip_suffix(" pt").and_then(diacraft_calc::parse_decimal).unwrap_or(8.0);
        settings::points(item, name, own)
    };
    let letting = Letting {
        label: side("Label Position"),
        value: side("Value Position"),
        label_points: size_of("Label Font Size"),
        value_points: size_of("Value Font Size"),
    };
    let labels: Vec<String> = readings
        .iter()
        .map(|r| {
            let row = if takes_fields(style) { named(LABEL_ROWS, r.number).unwrap_or("Label") } else { "Label" };
            if letting.label == Side::Hidden { String::new() } else { label_of(settings::text(item, row), &r.name).to_owned() }
        })
        .collect();
    let values: Vec<Shown<'_>> = readings
        .iter()
        .zip(&labels)
        .map(|(r, label)| {
            let now = match &r.linked {
                Linked::Number { share, .. } => *share,
                Linked::No | Linked::Text { .. } => 0.0,
            };
            Shown { number: r.number, share: Share { reference: slot(r.number), value: now, words: false }, label, shows: &r.shows }
        })
        .collect();
    if values.is_empty() {
        return None;
    }
    let mut made = Composed::default();
    let (sized_by, grows) = match &drawing {
        Drawing::Each(pieces) => {
            each(&mut made, pieces, &values, letting);
            (pieces.sized_by, pieces.grows)
        }
        Drawing::Stack { upward } => {
            columns::stack(&mut made, *upward, &values, letting);
            if *upward { (HEIGHT, Grows::Tall) } else { (WIDTH, Grows::Wide) }
        }
    };
    let Composed { size, mut parts, says, tags } = made;
    drop(values);
    // The box of the whole, with nothing drawn, holds the group to its size in a format that takes a group's box from its members.
    parts.insert(0, Part::new(FIELD_PART, (0.0, 0.0, size.0, size.1)).rectangle());
    let stretch = stretch(item, sized_by, size, grows);
    let way = settings::callout_way(item);
    let mut linked = readings.into_iter().map(|r| (r.number, r.linked));
    let first = linked.next()?.1;
    let more = linked.collect();
    Some(Board { size, parts, says, bar: None, white: Vec::new(), linked: first, more, tags, way, stretch })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn every_style_of_the_reference_has_details_and_a_drawing_but_the_progress_bar() {
        let styles = crate::draw::data_graphic::definition::ItemType::DataBar.styles();
        let listed: Vec<&str> = styles.iter().copied().filter(|s| details(s).is_some()).collect();
        assert_eq!(listed.len(), 13);
        for style in listed {
            assert_eq!(draws(style), style != "Progress bar", "{style}");
            let rows = details(style).unwrap();
            assert_eq!(takes_fields(style), rows.iter().any(|(n, _)| field_number(n).is_some()), "{style}");
            assert!(rows.iter().enumerate().all(|(n, row)| rows.iter().skip(n + 1).all(|other| other.0 != row.0)), "{style}");
        }
    }

    #[test]
    fn a_field_row_names_the_value_it_gives() {
        assert_eq!(field_number("Field 2"), Some(2));
        assert_eq!(field_number("field 5"), Some(5));
        for other in ["Field 1", "Field 6", "Field", "Label 2", ""] {
            assert_eq!(field_number(other), None, "{other:?}");
        }
    }

    #[test]
    fn a_default_label_shows_in_brackets_and_a_callout_width_of_nothing_shows_0() {
        assert_eq!(shown_detail("Label", "Default"), "[Default]");
        assert_eq!(shown_detail("Label 3", "default"), "[Default]");
        assert_eq!(shown_detail("Label", "Cost"), "Cost");
        assert_eq!(shown_detail("Callout Width", "0"), "0");
        assert_eq!(shown_detail("Callout Height", "0"), "0");
        assert_eq!(shown_detail("Value Format", ""), "");
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the Data Bar styles:
    //!
    //! * `a_field_row_is_field_2_to_field_5_in_any_letter_case` ([`field_number`]): for every ASCII name of up to eight characters, the number is 2 to 5, and given
    //!   exactly for `Field 2` to `Field 5` in any letter case. A name with a character past ASCII is none of them by reading (`eq_ignore_ascii_case` compares bytes);
    //! * `an_item_stands_a_finite_positive_number_of_times_its_size` ([`stretch`]): for any length the setting gives, each size of the drawing at the edges of `f64`
    //!   (none, a negative zero, the least, 1e-300, 1, 13.3, 60, 1e300, the most and -1), any way it grows and either setting, both factors are finite and above 0.
    //!   With both sizes any `f64` it ran past 600 s. NaN and the infinities are left out (see [`SIZES`]): Kani's check of NaN on division reports both, the second
    //!   wrongly; by reading `stretch` gives 1 and 1 for each, as the quotient is NaN or 0, which its `is_finite` and `> 0.0` test turns away. `settings::inches` is
    //!   put out of the way by [`any_inches`], which gives any number
    //!   from the least to the most asked, as `inches` does (it clamps a finite number, and `parse_decimal` reads only finite numbers).
    //!
    //! Called: `field_number(&str) -> Option<usize>`, `stretch(&Item, &str, (f64, f64), Grows) -> (f64, f64)`, the fields of `Item`, `Grows`, `WIDTH` and `HEIGHT`.

    use super::super::definition::{ColoringMethod, Item, ItemType, Position};
    use super::{Grows, HEIGHT, WIDTH, field_number, stretch};

    #[kani::proof]
    #[kani::unwind(10)]
    fn a_field_row_is_field_2_to_field_5_in_any_letter_case() {
        let bytes: [u8; 8] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= 8);
        for byte in bytes {
            kani::assume(byte.is_ascii());
        }
        let read = core::str::from_utf8(&bytes[..len]);
        assert!(read.is_ok());
        let Ok(name) = read else { return };
        let lower = |at: usize| bytes[at].to_ascii_lowercase();
        let field = (len == 7)
            & (lower(0) == b'f')
            & (lower(1) == b'i')
            & (lower(2) == b'e')
            & (lower(3) == b'l')
            & (lower(4) == b'd')
            & (bytes[5] == b' ')
            & (b'2'..=b'5').contains(&bytes[6]);
        let got = field_number(name);
        assert_eq!(got, field.then(|| usize::from(bytes[6] - b'0')));
        if let Some(n) = got {
            assert!((2..=5).contains(&n));
        }
        kani::cover!((got == Some(5)) & (bytes[0] == b'F') & (bytes[1] == b'I'), "FIeld 5");
        kani::cover!((len == 7) & (got.is_none()) & (lower(0) == b'f') & (bytes[6] == b'1'), "Field 1");
    }

    /// In place of `settings::inches`: any number from the least to the most asked, whatever the item says.
    fn any_inches(_item: &Item, _name: &str, _otherwise: f64, (least, most): (f64, f64)) -> f64 {
        let n: f64 = kani::any();
        kani::assume((n >= least) & (n <= most));
        n
    }

    /// Sizes of a drawing at the edges of `f64`: none, a negative zero, the least, a small one, sizes a style gives, the most and a negative. Not NaN: a length
    /// divided by NaN is NaN, which Kani's check of NaN on division reports, though `stretch` then gives 1 and 1, as NaN is not finite. Not an infinity: Kani 0.68
    /// reports NaN on division for a finite number divided by an infinity, though it proves the quotient 0 in the same run (a fault of Kani's; `stretch` gives 1
    /// and 1 for it, as 0 is not above 0).
    const SIZES: [f64; 10] = [0.0, -0.0, 5e-324, 1e-300, 1.0, 13.3, 60.0, 1e300, f64::MAX, -1.0];

    /// The one smaller retry of the first form, which ran past 600 s with both sizes any `f64`: each size of [`SIZES`] in turn, as a constant, both ways.
    /// The unwind covers the compare of a name with `Callout Height`, fourteen bytes.
    #[kani::proof]
    #[kani::unwind(16)]
    #[kani::stub(crate::draw::data_graphic::settings::inches, any_inches)]
    fn an_item_stands_a_finite_positive_number_of_times_its_size() {
        let item = Item {
            kind: ItemType::DataBar,
            field: String::new(),
            style: String::new(),
            details: Vec::new(),
            rules: Vec::new(),
            coloring: ColoringMethod::Unique,
            assignments: Vec::new(),
            other_assignments: Vec::new(),
            use_default_position: true,
            position: Position::default(),
            tag: String::new(),
            number: 0,
        };
        let name = if kani::any() { HEIGHT } else { WIDTH };
        let pick: u8 = kani::any();
        kani::assume(pick < 3);
        let grows = [Grows::Wide, Grows::Tall, Grows::Both][usize::from(pick)];
        let mut at = 0;
        while at < SIZES.len() {
            let size = (SIZES[at], SIZES[SIZES.len() - 1 - at]);
            let (across, up) = stretch(&item, name, size, grows);
            assert!(across.is_finite() & (across > 0.0) & up.is_finite() & (up > 0.0));
            kani::cover!((across > 1.0) & (grows == Grows::Wide) & (at == 6), "wider");
            kani::cover!((up < 1.0) & (grows == Grows::Tall), "lower");
            at += 1;
        }
        std::mem::forget(item);
    }
}
