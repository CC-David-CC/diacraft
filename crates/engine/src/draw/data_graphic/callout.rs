//! The Text callout, the style a Text item has unless another is named: the value of a field as text, its label beside it, a border and a fill.
//!
//! * Our rule: the reference's drawing is not described, and DiaCraft's look is its own. A callout is as wide as its Callout Width says, 1.25 inches where it says 0 (the
//!   default). Left of Value gives the label the left half, against the value, and the value the right half; Right of Value the other way round; Above Value and Below Value give each a line of
//!   its own. The value is not drawn where Show Value is No, and the label not where Label Position is Not Shown or the label is empty.
//! * Border Type Bottom is a thin line under the callout, Outline a rectangle round it; Fill Type Filled fills it white.
//! * Census step 2a. Where the style is Text callout and Callout Width is 0, the callout is as wide as the shape it stands against
//!   where both its places are inside the shape (Left, Center or Right across; Bottom, Middle or Top up), and else the larger of that and 1.25 inches: its member's `Width` is a formula over the
//!   shape's `Width`, so it follows the shape when it is sized. The parts are drawn as shares of the member, so they are laid out to that width. Read: Left with Above Shape (1.25 inches on a
//!   shape 1 inch wide). Below Shape, Top Edge and Bottom Edge are DiaCraft's rule until read, and so is a shape wider than 1.25 inches (census step 2b and 2c).

use super::board::{Board, label_of, line_of, words};
use super::build::{Part, UNITS_PER_INCH};
use super::definition::{Item, ItemType};
use super::settings;
use super::{FIELD_PART, Linked, TAG_PART};
use crate::draw::decor::Ink;

/// The width of a callout, in inches, where Callout Width says none or 0.
pub(super) const WIDTH: f64 = 1.25;
/// The narrowest and widest a Callout Width makes one.
const WIDTHS: (f64, f64) = (0.25, 20.0);
/// The room beside and above and below the words, in units.
const SIDE: f64 = 3.0;
const FOOT: f64 = 2.0;
/// The room between a label and the value it stands left of, in units.
const BETWEEN: f64 = 4.0;

/// How wide `item` is, in units: what its Callout Width says, 1.25 inches where that is 0.
pub(super) fn width_of(item: &Item) -> f64 {
    let said = settings::inches(item, "Callout Width", 0.0, (0.0, WIDTHS.1));
    if said > 0.0 { said.max(WIDTHS.0) * UNITS_PER_INCH } else { WIDTH * UNITS_PER_INCH }
}

/// Whether the width of `item` is the shape's it stands against: a Text callout whose Callout Width says 0. Its member's `Width` is then a formula over the shape's (`place::callout_width`),
/// and the parts of the callout, which are shares of the member's width, follow it. Every other style, and a callout whose Callout Width says a number, is as wide as [`width_of`] says.
pub(super) fn follows_shape(item: &Item) -> bool {
    item.kind == ItemType::Text
        && item.style.eq_ignore_ascii_case("Text callout")
        && settings::inches(item, "Callout Width", 0.0, (0.0, WIDTHS.1)) <= 0.0
}

/// The callout of `item`: `name` is what its field is called, `tag` the formula and picture its value is shown by, `linked` what it reads.
pub(super) fn draw(item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let width = width_of(item);
    let label_points = settings::points(item, "Label Font Size", 8.0);
    let value_points = settings::points(item, "Value Font Size", 8.0);
    let position = settings::choice(item, "Label Position", &["Left of Value", "Right of Value", "Above Value", "Below Value", "Not Shown"]);
    let said = label_of(settings::text(item, "Label"), name);
    let label = (position != "Not Shown" && !said.is_empty()).then(|| said.to_owned());
    let shows = !settings::is(item, "Show Value", "No");
    let (label_high, value_high) = (line_of(label_points), line_of(value_points));
    let inner = (width - SIDE * 2.0).max(1.0);
    // The height, and where the label and the value stand: left, top, width, height, and how the words stand.
    let (height, label_at, value_at) = match (label.is_some(), shows, position) {
        (true, true, "Above Value") => (
            label_high + value_high + FOOT * 2.0,
            Some(((SIDE, FOOT, inner, label_high), 0)),
            Some(((SIDE, FOOT + label_high, inner, value_high), 0)),
        ),
        (true, true, "Below Value") => (
            label_high + value_high + FOOT * 2.0,
            Some(((SIDE, FOOT + value_high, inner, label_high), 0)),
            Some(((SIDE, FOOT, inner, value_high), 0)),
        ),
        (true, true, _) => {
            let height = label_high.max(value_high) + FOOT * 2.0;
            let half = ((inner - BETWEEN) * 0.5).max(1.0);
            // The two stand against each other: the one on the left ends at the middle and the one on the right begins there.
            let (left, right) = (SIDE, SIDE + half + BETWEEN);
            let (label_left, label_align, value_left, value_align) =
                if position == "Right of Value" { (right, 0, left, 2) } else { (left, 2, right, 0) };
            (
                height,
                Some(((label_left, (height - label_high) * 0.5, half, label_high), label_align)),
                Some(((value_left, (height - value_high) * 0.5, half, value_high), value_align)),
            )
        }
        (true, false, _) => (label_high + FOOT * 2.0, Some(((SIDE, FOOT, inner, label_high), 0)), None),
        (false, shows, _) => (value_high + FOOT * 2.0, None, shows.then_some(((SIDE, FOOT, inner, value_high), 0))),
    };
    let all = (0.0, 0.0, width, height);
    let mut parts = vec![Part::new(FIELD_PART, all).rectangle()];
    let mut white = Vec::new();
    if settings::is(item, "Fill Type", "Filled") {
        parts.push(Part::new("fill", all).rectangle().fill(Ink::Paper));
        white.push("fill");
    }
    match settings::choice(item, "Border Type", &["Bottom", "Outline", "None"]) {
        "Bottom" => parts.push(Part::new("border", all).line((0.0, height), (width, height)).stroke(Ink::Black, 1.0)),
        "Outline" => parts.push(Part::new("border", all).rectangle().stroke(Ink::Black, 1.0)),
        _ => {}
    }
    let mut says = Vec::new();
    if let (Some(text), Some((frame, align))) = (label, label_at) {
        parts.push(words("label", frame, label_points, align));
        says.push(("label", text));
    }
    let tags = value_at
        .map(|(frame, align)| {
            parts.push(words(TAG_PART, frame, value_points, align));
            (TAG_PART, tag.0, tag.1)
        })
        .into_iter()
        .collect();
    let way = settings::callout_way(item);
    Board { size: (width, height), parts, says, bar: None, white, linked, more: Vec::new(), tags, way, stretch: (1.0, 1.0) }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harness of the width of a Text callout: [`width_of`], through `settings::inches`, for every number its Callout Width can be read as.
    //!
    //! The number a text is read as is `diacraft_calc::parse_decimal`'s. The harness puts in its place [`any_number`], which gives any number, NaN and the infinities
    //! included, or none, whatever the text: what it proves then holds for every answer the real reader can give.

    use super::width_of;
    use crate::draw::data_graphic::definition::{ColoringMethod, Item, ItemType, Position};
    use crate::draw::data_graphic::settings;

    /// Any reading of a text as a number, or none.
    fn any_number(_text: &str) -> Option<f64> {
        kani::any()
    }

    /// What a Callout Width may say: in inches, in points in any letter case, a bare number with blanks before it, and a word.
    const SAID: [&str; 5] = ["2 in", "144 PT", "  3.5", "7pt", "wide"];

    /// A Text callout whose Callout Width says `said`, or which has no Callout Width.
    fn callout(said: Option<&str>) -> Item {
        Item {
            kind: ItemType::Text,
            field: String::new(),
            style: String::from("Text callout"),
            details: said.map(|s| vec![(String::from("Callout Width"), s.to_owned())]).unwrap_or_default(),
            rules: Vec::new(),
            coloring: ColoringMethod::Unique,
            assignments: Vec::new(),
            other_assignments: Vec::new(),
            use_default_position: true,
            position: Position::default(),
            tag: String::new(),
            number: 0,
        }
    }

    /// Whatever number the Callout Width `$said` is read as, NaN and the infinities included, a callout's width read in inches is held to 0 to 20, and the callout is 24
    /// to 1,920 units wide: a quarter of an inch to 20 inches.
    macro_rules! a_callout_width {
        ($($harness:ident: $said:expr;)*) => {$(
            #[kani::proof]
            #[kani::stub(diacraft_calc::parse_decimal, any_number)]
            #[kani::unwind(16)]
            fn $harness() {
                let item = callout($said);
                let inches = settings::inches(&item, "Callout Width", 0.0, (0.0, 20.0));
                assert!((0.0..=20.0).contains(&inches));
                let width = width_of(&item);
                assert!((24.0..=1920.0).contains(&width));
                kani::cover!(width == 120.0, "the width where it says nothing usable");
            }
        )*};
    }

    a_callout_width! {
        a_callout_width_in_inches_is_a_quarter_inch_to_twenty_inches: Some(SAID[0]);
        a_callout_width_in_points_is_a_quarter_inch_to_twenty_inches: Some(SAID[1]);
        a_bare_callout_width_is_a_quarter_inch_to_twenty_inches: Some(SAID[2]);
        a_callout_width_in_small_points_is_a_quarter_inch_to_twenty_inches: Some(SAID[3]);
        a_callout_width_in_words_is_a_quarter_inch_to_twenty_inches: Some(SAID[4]);
        a_callout_with_no_width_is_a_quarter_inch_to_twenty_inches: None;
    }
}
