//! The Text styles of the reference besides the Text callout: the Details each lists, as a measurement read them
//! (2026-12-11), and DiaCraft's drawing of each. The Text callout is `callout`'s, and a style's label and value are laid out as its are.
//!
//! * Our rule: the reference's drawings are not described, and DiaCraft's looks are its own. One drawing for each name, inside the item's box, at the item's place. Mobile, Email,
//!   Phone, Location, Dollar, Euro, Date, Currency and Time callout and Icon callout 1 to 4 have a picture of their own left of the words (`icons`). Text callout 2 has a bar at its left,
//!   Text callout 3 a tinted box and Value label a tinted pill. Bubble callout and Oval callout stand their words on a bubble or an oval. Circle callout and Triangle callout show the value
//!   alone, in a circle or a triangle. Heading 1 is a solid band with pale letters, Heading 2 stands on a thick line and Heading 3 is a tinted band with a mark at its left.
//! * Our rule. A setting does what its name says on every style that lists it. Border Type Bottom is a line under the item and Outline a line round it, round the shape itself on
//!   a bubble, an oval, a circle and a triangle. Fill Type Filled fills the item: white, or the style's own colour where white would not show. Callout Width is the width of the whole item,
//!   1.25 inches where it is 0.
//! * Our rule: the rows are read, what they do is not. Value Length of Circle callout and Triangle callout is how many times as wide as it starts the shape is made, so that a
//!   long value fits: 1 to 10. Horizontal Offset (Left, None, Right) and Vertical Offset (Up, None, Down) of a Heading move it that way from its place by the amount Callout Offset moves
//!   the others by: 1/8 in on a drawing in US units and 3 mm on a metric one ([`settings::offset_amount`]).

mod icons;
mod shapes;

use self::icons::Icon;
use super::board::{Board, line_of};
use super::build::{Part, UNITS_PER_INCH};
use super::definition::Item;
use super::settings::{self, Detail, TEXT_CALLOUT, Takes};
use super::{FIELD_PART, Linked, TAG_PART, callout};
use crate::draw::decor::Ink;
use crate::stencil::number_text;

// ---- the Details ----------------------------------------------------------------------------------------------------------------

// The rows of the Text callout, by their places in its table.
const SHOW: Detail = TEXT_CALLOUT[0];
const FORMAT: Detail = TEXT_CALLOUT[1];
const SIZE: Detail = TEXT_CALLOUT[2];
const POSITION: Detail = TEXT_CALLOUT[3];
const LABEL: Detail = TEXT_CALLOUT[4];
const LABEL_SIZE: Detail = TEXT_CALLOUT[5];
const BORDER: Detail = TEXT_CALLOUT[6];
const FILL: Detail = TEXT_CALLOUT[7];
const OFFSET: Detail = TEXT_CALLOUT[8];
const WIDTH: Detail = TEXT_CALLOUT[9];

/// A row that starts with another value.
const fn starting(detail: Detail, default: &'static str) -> Detail {
    Detail { default, ..detail }
}

const LENGTH: Detail =
    Detail { row: "msvCalloutPropValueLength", caption: "Value Length", takes: Takes::Number, editor: "Number", choices: &[], default: "1" };
const ACROSS: Detail = Detail {
    row: "msvCalloutPropHorizontalOffset",
    caption: "Horizontal Offset",
    takes: Takes::List,
    editor: "List",
    choices: &["Left", "None", "Right"],
    default: "None",
};
const UP: Detail = Detail {
    row: "msvCalloutPropVerticalOffset",
    caption: "Vertical Offset",
    takes: Takes::List,
    editor: "List",
    choices: &["Up", "None", "Down"],
    default: "None",
};

/// The rows of the Text styles that the Text callout does not have.
pub(super) const OWN_ROWS: [Detail; 3] = [LENGTH, ACROSS, UP];

/// Mobile, Email, Phone, Location, Dollar, Euro, Date and Currency callout and Icon callout 1 to 4.
const PICTURE: [Detail; 10] = [SHOW, FORMAT, SIZE, LABEL, starting(LABEL_SIZE, "6 pt"), BORDER, FILL, OFFSET, WIDTH, starting(POSITION, "Not Shown")];
/// Time callout: as the other pictures, with a value size that is read without its unit.
const TIME: [Detail; 10] =
    [SHOW, FORMAT, starting(SIZE, "6"), LABEL, starting(LABEL_SIZE, "6 pt"), BORDER, FILL, OFFSET, WIDTH, starting(POSITION, "Not Shown")];
/// Text callout 2.
const MARKED: [Detail; 8] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, POSITION];
/// Text callout 3.
const TINTED: [Detail; 10] = [SHOW, FORMAT, SIZE, POSITION, LABEL, LABEL_SIZE, starting(BORDER, "None"), starting(FILL, "Filled"), OFFSET, WIDTH];
/// Value label.
const PILL: [Detail; 8] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, starting(POSITION, "Not Shown")];
/// Bubble callout.
const BUBBLE: [Detail; 10] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, POSITION, starting(BORDER, "None"), starting(FILL, "Filled")];
/// Oval callout.
const OVAL: [Detail; 10] = [FORMAT, SIZE, OFFSET, starting(BORDER, "None"), starting(FILL, "Filled"), SHOW, POSITION, LABEL, LABEL_SIZE, WIDTH];
/// Circle callout and Triangle callout.
const ROUND: [Detail; 6] = [FORMAT, SIZE, OFFSET, starting(BORDER, "None"), starting(FILL, "Filled"), LENGTH];
const HEADING_1: [Detail; 7] =
    [FORMAT, SIZE, starting(ACROSS, "Left"), starting(BORDER, "None"), starting(FILL, "Filled"), WIDTH, starting(UP, "Up")];
const HEADING_2: [Detail; 7] = [FORMAT, SIZE, ACROSS, BORDER, FILL, WIDTH, UP];
const HEADING_3: [Detail; 7] = [FORMAT, SIZE, ACROSS, starting(BORDER, "None"), starting(FILL, "Filled"), WIDTH, UP];

// ---- the styles -----------------------------------------------------------------------------------------------------------------

/// What a style draws with its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// A picture left of the words.
    Picture(Icon),
    /// Text callout 2: a bar at the left.
    Marked,
    /// Text callout 3: a tinted box.
    Tinted,
    /// Value label.
    Pill,
    Bubble,
    Oval,
    Circle,
    Triangle,
    /// Heading 1, 2 and 3.
    Heading(u8),
}

impl Style {
    /// The style called `name`; `None` for the Text callout, for Sail Tag and for any other.
    fn of(name: &str) -> Option<Style> {
        Some(match name {
            "Bubble callout" => Style::Bubble,
            "Circle callout" => Style::Circle,
            "Currency callout" => Style::Picture(Icon::Currency),
            "Date callout" => Style::Picture(Icon::Date),
            "Dollar callout" => Style::Picture(Icon::Dollar),
            "Email callout" => Style::Picture(Icon::Email),
            "Euro callout" => Style::Picture(Icon::Euro),
            "Heading 1" => Style::Heading(1),
            "Heading 2" => Style::Heading(2),
            "Heading 3" => Style::Heading(3),
            "Icon callout 1" => Style::Picture(Icon::Dot),
            "Icon callout 2" => Style::Picture(Icon::Square),
            "Icon callout 3" => Style::Picture(Icon::Diamond),
            "Icon callout 4" => Style::Picture(Icon::Star),
            "Location callout" => Style::Picture(Icon::Pin),
            "Mobile callout" => Style::Picture(Icon::Mobile),
            "Oval callout" => Style::Oval,
            "Phone callout" => Style::Picture(Icon::Phone),
            "Text callout 2" => Style::Marked,
            "Text callout 3" => Style::Tinted,
            "Time callout" => Style::Picture(Icon::Clock),
            "Triangle callout" => Style::Triangle,
            "Value label" => Style::Pill,
            _ => return None,
        })
    }

    fn details(self) -> &'static [Detail] {
        match self {
            Style::Picture(Icon::Clock) => &TIME,
            Style::Picture(_) => &PICTURE,
            Style::Marked => &MARKED,
            Style::Tinted => &TINTED,
            Style::Pill => &PILL,
            Style::Bubble => &BUBBLE,
            Style::Oval => &OVAL,
            Style::Circle | Style::Triangle => &ROUND,
            Style::Heading(1) => &HEADING_1,
            Style::Heading(2) => &HEADING_2,
            Style::Heading(_) => &HEADING_3,
        }
    }

    /// Whether the style lists a label: a style that does not draws the value alone.
    fn has_label(self) -> bool {
        !matches!(self, Style::Circle | Style::Triangle | Style::Heading(_))
    }
}

/// Whether the Text style `style` is drawn here, or by the Text callout.
pub(super) fn draws(style: &str) -> bool {
    style == "Text callout" || Style::of(style).is_some()
}

/// The Details a new item of the style `style` has; none for a style that is not one of these.
pub(super) fn table(style: &str) -> &'static [Detail] {
    Style::of(style).map_or(&[], Style::details)
}

/// What the Details list shows for the value of the setting `name` of a Text item: `[Default]` for a label that takes its field's name, as the measurement read it.
pub fn shown_detail<'a>(name: &str, value: &'a str) -> &'a str {
    if name.eq_ignore_ascii_case(LABEL.caption) && value.eq_ignore_ascii_case(LABEL.default) { "[Default]" } else { value }
}

/// Which way a setting that is one of `[nothing, plus, minus]` moves its item, in steps of [`settings::offset_amount`]: 1 for `plus`, -1 for `minus`, else 0.
fn step(item: &Item, name: &str, [plus, minus]: [&str; 2]) -> f64 {
    let said = settings::choice(item, name, &["None", plus, minus]);
    if said == plus {
        1.0
    } else if said == minus {
        -1.0
    } else {
        0.0
    }
}

/// Which way the item stands from its place up and down, in steps of [`settings::offset_amount`] (1 above it, -1 under it): a Heading's Vertical Offset.
pub(super) fn lift(item: &Item) -> f64 {
    match Style::of(&item.style) {
        Some(Style::Heading(_)) => step(item, UP.caption, ["Up", "Down"]),
        _ => 0.0,
    }
}

// ---- drawing --------------------------------------------------------------------------------------------------------------------

/// The narrowest the words of a style are, in units.
const LEAST_WORDS: f64 = 24.0;
/// The units of a bubble's height that are its tail.
const TAIL: f64 = 5.0;

/// The room a style keeps round its words, in units.
#[derive(Clone, Copy)]
struct Room {
    left: f64,
    top: f64,
    right: f64,
    foot: f64,
}

impl Room {
    const fn new(left: f64, top: f64, right: f64, foot: f64) -> Room {
        Room { left, top, right, foot }
    }
}

/// The side of the square a picture is drawn in, for a value of `points`.
fn picture_side(points: f64) -> f64 {
    (line_of(points) + 3.0).max(14.0)
}

/// The room of a style `width` units wide whose picture, if it has one, is `side` across.
fn room(style: Style, width: f64, side: f64) -> Room {
    match style {
        Style::Picture(_) => Room::new(side + 4.0, 1.0, 0.0, 1.0),
        Style::Marked => Room::new(6.0, 0.0, 0.0, 0.0),
        Style::Tinted => Room::new(3.0, 1.0, 3.0, 1.0),
        Style::Pill => Room::new(7.0, 1.0, 7.0, 1.0),
        Style::Bubble => Room::new(4.0, 2.0, 4.0, 2.0 + TAIL),
        Style::Oval => Room::new(width * 0.12, 5.0, width * 0.12, 5.0),
        Style::Circle | Style::Triangle => Room::new(0.0, 0.0, 0.0, 0.0),
        Style::Heading(_) => Room::new(5.0, 2.0, 4.0, 3.0),
    }
}

/// The item whose Text callout is the words of `item` in a style: its label and value, `width` units wide, with no line and no fill.
fn words_of(style: Style, item: &Item, width: f64) -> Item {
    let mut details = vec![
        (WIDTH.caption.to_owned(), format!("{} in", number_text(width / UNITS_PER_INCH))),
        (BORDER.caption.to_owned(), "None".to_owned()),
        (FILL.caption.to_owned(), "None".to_owned()),
    ];
    let mut kept = vec![SIZE.caption, FORMAT.caption];
    if style.has_label() {
        kept.extend([SHOW.caption, POSITION.caption, LABEL.caption, LABEL_SIZE.caption]);
    } else {
        details.push((POSITION.caption.to_owned(), "Not Shown".to_owned()));
    }
    details.extend(kept.iter().filter_map(|name| settings::text(item, name).map(|v| ((*name).to_owned(), v.to_owned()))));
    Item { details, ..item.clone() }
}

/// The Text item `item`: `name` is what its field is called, `tag` the formula and picture its value is shown by, `linked` what it reads.
pub(super) fn draw(item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    match Style::of(&item.style) {
        None => callout::draw(item, name, tag, linked),
        Some(style @ (Style::Circle | Style::Triangle)) => badge(style, item, name, tag, linked),
        Some(style) => beside(style, item, name, tag, linked),
    }
}

/// What the settings of an item ask of its fill and line.
#[derive(Clone, Copy)]
struct Paint {
    filled: bool,
    outlined: bool,
    underlined: bool,
}

impl Paint {
    fn of(item: &Item) -> Paint {
        Paint {
            filled: settings::is(item, FILL.caption, "Filled"),
            outlined: settings::is(item, BORDER.caption, "Outline"),
            underlined: settings::is(item, BORDER.caption, "Bottom"),
        }
    }
}

/// A rectangle of the whole item filled with `ink`.
fn ground((width, height): (f64, f64), ink: Ink) -> Part {
    Part::new("fill", (0.0, 0.0, width, height)).rectangle().fill(ink)
}

/// The bar at the left of an item `height` high.
fn mark(height: f64, ink: Ink) -> Part {
    Part::new("mark", (0.0, 0.0, 3.0, height)).rectangle().fill(ink)
}

/// What a style draws under its words, in an item of `size`. A picture stands at `picture`: its top left corner and its side.
fn under(style: Style, size: (f64, f64), paint: Paint, picture: ((f64, f64), f64)) -> Vec<Part> {
    let tinted = |ink: Ink| paint.filled.then(|| ground(size, ink));
    match style {
        Style::Picture(icon) => tinted(Ink::Paper).into_iter().chain(icons::parts(icon, picture.0, picture.1)).collect(),
        Style::Marked => vec![mark(size.1, Ink::Teal)],
        Style::Tinted => tinted(Ink::Mist).into_iter().collect(),
        Style::Pill => vec![shapes::pill(size).fill(Ink::Mist)],
        Style::Bubble => vec![shapes::painted(shapes::bubble(size, TAIL), paint.filled, paint.outlined)],
        Style::Oval => vec![shapes::painted(shapes::oval(size), paint.filled, paint.outlined)],
        Style::Heading(1) => tinted(Ink::Teal).into_iter().collect(),
        Style::Heading(2) => tinted(Ink::Paper).into_iter().collect(),
        Style::Heading(_) => tinted(Ink::Mist).into_iter().chain([mark(size.1, Ink::Rust)]).collect(),
        Style::Circle | Style::Triangle => Vec::new(),
    }
}

/// The line under an item, or round it, that its Border Type asks for. A bubble and an oval take the line round them on their own shape.
fn border(style: Style, (width, height): (f64, f64), paint: Paint) -> Option<Part> {
    let all = Part::new("border", (0.0, 0.0, width, height));
    let heading = matches!(style, Style::Heading(_));
    if paint.underlined {
        let (ink, weight) = if heading { (Ink::Teal, 2.5) } else { (Ink::Black, 1.0) };
        return Some(all.line((0.0, height), (width, height)).stroke(ink, weight));
    }
    let shaped = matches!(style, Style::Bubble | Style::Oval | Style::Circle | Style::Triangle);
    (paint.outlined && !shaped).then(|| all.rectangle().stroke(if heading { Ink::Teal } else { Ink::Black }, 1.0))
}

/// The label and the value `words` moved by `shift`, as the style writes them.
fn written(style: Style, paint: Paint, words: Vec<Part>, shift: (f64, f64)) -> impl Iterator<Item = Part> {
    // Pale letters on the solid band of the first heading.
    let pale = style == Style::Heading(1) && paint.filled;
    // A value that stands alone in a pill, a bubble or an oval stands in its middle.
    let alone = matches!(style, Style::Pill | Style::Bubble | Style::Oval) && !words.iter().any(|p| p.name == "label");
    words.into_iter().filter(|p| p.name != FIELD_PART).map(move |mut part| {
        part.frame.0 += shift.0;
        part.frame.1 += shift.1;
        let part = if pale { part.inked(Ink::Paper) } else { part };
        if alone { part.aligned(1) } else { part }
    })
}

/// A style whose words are a Text callout's, with the style's shapes round them.
fn beside(style: Style, item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let asked = callout::width_of(item);
    let side = picture_side(settings::points(item, SIZE.caption, 8.0));
    let room = room(style, asked, side);
    let words_wide = (asked - room.left - room.right).max(LEAST_WORDS);
    let width = words_wide + room.left + room.right;
    let mut board = callout::draw(&words_of(style, item, words_wide), name, tag, linked);
    let words_high = board.size.1;
    let inner = if matches!(style, Style::Picture(_)) { words_high.max(side) } else { words_high };
    let size = (width, inner + room.top + room.foot);
    let paint = Paint::of(item);

    let mut parts = vec![Part::new(FIELD_PART, (0.0, 0.0, size.0, size.1)).rectangle()];
    parts.extend(under(style, size, paint, ((1.0, room.top + (inner - side) * 0.5), side)));
    // The paper of a data graphic is white, not the pale ink of the designs.
    if parts.iter().any(|p| p.name == "fill" && p.fill == Some(Ink::Paper)) {
        board.white.push("fill");
    }
    let words = std::mem::take(&mut board.parts);
    parts.extend(written(style, paint, words, (room.left, room.top + (inner - words_high) * 0.5)));
    parts.extend(border(style, size, paint));

    board.size = size;
    board.parts = parts;
    board.way = match style {
        Style::Heading(_) => step(item, ACROSS.caption, ["Right", "Left"]),
        _ => settings::callout_way(item),
    };
    board
}

/// Circle callout and Triangle callout: the value alone, in the middle of a shape.
fn badge(style: Style, item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let line = line_of(settings::points(item, SIZE.caption, 8.0));
    let length =
        settings::text(item, LENGTH.caption).and_then(diacraft_calc::parse_decimal).filter(|n| n.is_finite()).map_or(1.0, |n| n.clamp(1.0, 10.0));
    let side = line + 14.0;
    let triangle = style == Style::Triangle;
    let (width, height) = if triangle { ((side + 10.0) * length, side + 4.0) } else { (side * length, side) };
    let mut board = callout::draw(&words_of(style, item, LEAST_WORDS), name, tag, linked);
    let all = (0.0, 0.0, width, height);
    let shape = if triangle { shapes::triangle((width, height)) } else { shapes::oval((width, height)) };
    let paint = Paint::of(item);
    let mut parts = vec![Part::new(FIELD_PART, all).rectangle(), shapes::painted(shape, paint.filled, paint.outlined)];
    // The value: in the middle of a circle, low in a triangle, where it is widest.
    let frame =
        if triangle { (width * 0.2, height - line - 3.0, width * 0.6, line) } else { (width * 0.1, (height - line) * 0.5, width * 0.8, line) };
    if let Some(mut value) = std::mem::take(&mut board.parts).into_iter().find(|p| p.name == TAG_PART) {
        value.frame = frame;
        // The geometry of the part is the shares of its frame, so a new frame moves and sizes it whole.
        parts.push(value.aligned(1));
    }
    parts.extend(border(style, (width, height), paint));
    board.size = (width, height);
    board.parts = parts;
    board.way = settings::callout_way(item);
    board
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the sizes of the Text styles: the square a picture is drawn in ([`picture_side`]), the room a style keeps round its words
    //! ([`room`]), and that no style but a Heading stands above or below its place ([`lift`]).
    //!
    //! **Not proved here:** that [`picture_side`] is finite for every finite number of points. It is not: from about 1.87e306 points the product in `line_of` is infinite.
    //! Its one caller holds the points to 1 to 200 (`settings::points`), and below 1e300 it is proved finite here; the harness that finds the infinity is kept apart, as a
    //! finding.
    //!
    //! **Out of reach:** the move of a Heading itself, what its Vertical Offset says (`step`, through `settings::choice`). One harness with the style's name and the word
    //! both picked from lists ran past 600 s. Its smaller form, one harness per name with the word still picked from [`WORDS`], verifies every other name in 8 to 17 s,
    //! but for Heading 1 it ran past 600 s alone, and for Heading 2 and 3 it ran CBMC out of memory. A harness per Heading and word is the next form to try.

    use super::icons::Icon;
    use super::{Style, UP, lift, picture_side, room};
    use crate::draw::data_graphic::definition::{ColoringMethod, Item, ItemType, Position};

    /// Every style but the Headings, whose number [`any_style`] leaves free.
    const STYLES: [Style; 20] = [
        Style::Picture(Icon::Mobile),
        Style::Picture(Icon::Email),
        Style::Picture(Icon::Phone),
        Style::Picture(Icon::Pin),
        Style::Picture(Icon::Dollar),
        Style::Picture(Icon::Euro),
        Style::Picture(Icon::Date),
        Style::Picture(Icon::Currency),
        Style::Picture(Icon::Clock),
        Style::Picture(Icon::Dot),
        Style::Picture(Icon::Square),
        Style::Picture(Icon::Diamond),
        Style::Picture(Icon::Star),
        Style::Marked,
        Style::Tinted,
        Style::Pill,
        Style::Bubble,
        Style::Oval,
        Style::Circle,
        Style::Triangle,
    ];

    /// Any style: one of [`STYLES`], or a Heading of any number.
    fn any_style() -> Style {
        let pick: usize = kani::any();
        kani::assume(pick <= STYLES.len());
        STYLES.get(pick).copied().unwrap_or(Style::Heading(kani::any()))
    }

    /// Whether a length of room is one a drawing can use: a number, not infinite, and not below 0.
    fn usable(length: f64) -> bool {
        length.is_finite() & (length >= 0.0)
    }

    /// The square of a picture is at least 14 units across for **every** number of points, NaN and the infinities included: it is never NaN.
    #[kani::proof]
    fn a_picture_is_never_less_than_fourteen_units_across() {
        let points: f64 = kani::any();
        let side = picture_side(points);
        assert!(side >= 14.0);
        kani::cover!(points.is_nan(), "no number of points");
        kani::cover!(side > 14.0, "a picture larger than the least");
    }

    /// The square of a picture is finite for every number of points up to 1e300 either way, and for the 1 to 200 points its setting can say it is at most 337 units across.
    #[kani::proof]
    fn a_picture_of_every_size_a_setting_gives_is_finite() {
        let points: f64 = kani::any();
        kani::assume(points.abs() <= 1.0e300);
        let side = picture_side(points);
        assert!(side.is_finite());
        if (1.0..=200.0).contains(&points) {
            assert!(side <= 337.0);
        }
        kani::cover!(points == 200.0, "the largest size a setting gives");
        kani::cover!(points > 1.0e299, "a size far past any setting");
    }

    /// The room every style keeps round its words is finite and not below 0 on every side, for every finite width and picture side that are not below 0.
    #[kani::proof]
    fn the_room_round_the_words_is_finite_and_never_below_zero() {
        let style = any_style();
        let width: f64 = kani::any();
        let side: f64 = kani::any();
        kani::assume(usable(width) & usable(side));
        let kept = room(style, width, side);
        assert!(usable(kept.left));
        assert!(usable(kept.top));
        assert!(usable(kept.right));
        assert!(usable(kept.foot));
        kani::cover!(matches!(style, Style::Picture(_)) & (side == f64::MAX), "a picture as wide as a number can be");
        kani::cover!((style == Style::Oval) & (width > 1.0e300), "a very wide oval");
        kani::cover!(matches!(style, Style::Heading(4..)), "a Heading numbered past 3");
    }

    /// What a Vertical Offset may say, with how many steps it moves a Heading: the three choices in any letter case and with blanks round them, a word that is none of them, and
    /// nothing.
    const WORDS: [(&str, f64); 7] = [("Up", 1.0), ("up", 1.0), (" DOWN ", -1.0), ("Down", -1.0), ("None", 0.0), ("Sideways", 0.0), ("", 0.0)];

    /// A Text item of the style `style`, whose Vertical Offset says `word`, or which has no Vertical Offset.
    fn item(style: &str, word: Option<&str>) -> Item {
        Item {
            kind: ItemType::Text,
            field: String::new(),
            style: style.to_owned(),
            details: word.map(|w| vec![(UP.caption.to_owned(), w.to_owned())]).unwrap_or_default(),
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

    /// The move of an item of the style `$name` for every Vertical Offset word of [`WORDS`] and for none: what the word says when `$heading`, else none. So the move is always
    /// 0 or one step either way, and only a Heading moves.
    macro_rules! only_a_heading_moves {
        ($($harness:ident: $name:literal, $heading:literal;)*) => {$(
            #[kani::proof]
            #[kani::unwind(20)]
            fn $harness() {
                let w: usize = kani::any();
                kani::assume(w <= WORDS.len());
                let (word, said) = WORDS.get(w).map_or((None, 0.0), |(text, by)| (Some(*text), *by));
                let lifted = lift(&item($name, word));
                assert!(lifted == if $heading { said } else { 0.0 });
                assert!((lifted == 0.0) | (lifted == 1.0) | (lifted == -1.0));
                kani::cover!(word.is_none(), "no Vertical Offset");
                kani::cover!(said != 0.0, "a word that says Up or Down");
            }
        )*};
    }

    only_a_heading_moves! {
        a_bubble_callout_never_moves_up_or_down: "Bubble callout", false;
        a_circle_callout_never_moves_up_or_down: "Circle callout", false;
        a_currency_callout_never_moves_up_or_down: "Currency callout", false;
        a_date_callout_never_moves_up_or_down: "Date callout", false;
        a_dollar_callout_never_moves_up_or_down: "Dollar callout", false;
        an_email_callout_never_moves_up_or_down: "Email callout", false;
        a_euro_callout_never_moves_up_or_down: "Euro callout", false;
        icon_callout_1_never_moves_up_or_down: "Icon callout 1", false;
        icon_callout_2_never_moves_up_or_down: "Icon callout 2", false;
        icon_callout_3_never_moves_up_or_down: "Icon callout 3", false;
        icon_callout_4_never_moves_up_or_down: "Icon callout 4", false;
        a_location_callout_never_moves_up_or_down: "Location callout", false;
        a_mobile_callout_never_moves_up_or_down: "Mobile callout", false;
        an_oval_callout_never_moves_up_or_down: "Oval callout", false;
        a_phone_callout_never_moves_up_or_down: "Phone callout", false;
        text_callout_2_never_moves_up_or_down: "Text callout 2", false;
        text_callout_3_never_moves_up_or_down: "Text callout 3", false;
        a_time_callout_never_moves_up_or_down: "Time callout", false;
        a_triangle_callout_never_moves_up_or_down: "Triangle callout", false;
        a_value_label_never_moves_up_or_down: "Value label", false;
        the_text_callout_never_moves_up_or_down: "Text callout", false;
        a_heading_4_is_no_heading_and_never_moves: "Heading 4", false;
        a_heading_in_small_letters_is_no_heading_and_never_moves: "heading 1", false;
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::draw::data_graphic::definition::ItemType;

    #[test]
    fn every_text_style_is_drawn_and_has_its_rows_once() {
        for name in ItemType::Text.styles().iter().copied().filter(|s| *s != "Sail Tag") {
            assert!(draws(name), "{name}");
            if name == "Text callout" {
                continue;
            }
            let rows = table(name);
            assert!(!rows.is_empty(), "{name}");
            for (n, detail) in rows.iter().enumerate() {
                assert!(rows.iter().skip(n + 1).all(|d| d.row != detail.row && d.caption != detail.caption), "{name} {}", detail.caption);
                assert!(detail.choices.is_empty() || detail.choices.contains(&detail.default), "{name} {}", detail.caption);
                assert!(settings::of_caption(ItemType::Text, detail.caption).is_some_and(|d| d.row == detail.row), "{name} {}", detail.caption);
            }
        }
        assert!(!draws("Sail Tag") && !draws("Progress bar") && table("Sail Tag").is_empty());
    }

    #[test]
    fn a_label_that_takes_its_fields_name_is_shown_in_brackets() {
        assert_eq!(shown_detail("Label", "Default"), "[Default]");
        assert_eq!(shown_detail("label", "default"), "[Default]");
        assert_eq!(shown_detail("Label", "Cost"), "Cost");
        assert_eq!(shown_detail("Fill Type", "Default"), "Default");
    }
}
