//! The text of a `visDGColorItem` row, read and written.
//!
//! * The text is the item's number in decimal digits, the field between single quotes, one character, `A` or `0`, and two tables, `D0` (the unique-value rows) and
//!   `R0` (the range rows), each tag once, **the table of the method in use first**. A unique-value row is `('value',fill,text)` and a range row `('lo','hi',fill,text)`, the parts
//!   separated by a comma. A colour is `u` (none), `'Theme(RGB(r, g, b))'` or `'RGB(r,g,b)'`.
//! * The reader takes both table orders and optional spaces after commas. A text in another form (another character, a tag missing or given twice, a bound that
//!   is not a number, an unknown colour form, an open bracket or quote, trailing text, a value that holds a quote) is not read whole. At most [`MAX_ASSIGNMENTS`] rows in a table.
//! * The writer writes a colour as the reference does: none as `u`, the THEME of an RGB colour as it is held, and a `#rrggbb` (a colour picked in the palette, a
//!   theme colour picked, a colour given to a command) as the RGB colour of its value. A value or a bound that holds a quote, a bound that is no number, or a colour that is none of these (a
//!   `theme:` word of the commands, which follows the theme as an RGB colour would not) has no such text, and DiaCraft's own rows hold the item.

use diacraft_doc::MAX_NAME_CHARS;

use super::colour::theme_of_rgb;
use super::definition::{Assignment, ColoringMethod, Item, MAX_ASSIGNMENTS, MAX_FIELD_CHARS, MAX_VALUE_CHARS, Matches};
use crate::formatting::Rgb;

/// The two characters that follow the field.
pub(super) const TEXT_FIELD: char = 'A';
pub(super) const NUMBER_FIELD: char = '0';

/// A `visDGColorItem` text read whole: the item's number and field, the character that follows the field, the method of the table that comes first, and the rows of both tables.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Read {
    pub number: u32,
    pub field: String,
    pub character: char,
    pub method: ColoringMethod,
    pub rows: Vec<Assignment>,
    pub other: Vec<Assignment>,
}

/// What is left of a text still to be read.
struct Cursor<'t>(&'t str);

impl<'t> Cursor<'t> {
    fn eat(&mut self, text: &str) -> bool {
        match self.0.strip_prefix(text) {
            Some(rest) => {
                self.0 = rest;
                true
            }
            None => false,
        }
    }

    fn spaces(&mut self) {
        self.0 = self.0.trim_start_matches(' ');
    }

    /// A text between single quotes, with no quote in it.
    fn quoted(&mut self) -> Option<&'t str> {
        let inner = self.0.strip_prefix('\'')?;
        let (text, rest) = super::saved::up_to(inner, "'")?;
        self.0 = rest;
        Some(text)
    }

    /// A comma and the spaces after it.
    fn comma(&mut self) -> bool {
        let found = self.eat(",");
        self.spaces();
        found
    }
}

fn three(inner: &str) -> Option<(u8, u8, u8)> {
    let mut parts = inner.split(',').map(|part| part.trim().parse::<u8>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some((r, g, b))
}

/// The numbers of `RGB(r, g, b)`, with or without spaces and in any letter case.
fn rgb_of(text: &str) -> Option<(u8, u8, u8)> {
    let lower = text.trim().to_ascii_lowercase();
    three(lower.strip_prefix("rgb(")?.strip_suffix(')')?)
}

/// A colour of the text, as the model holds it: `u` is none (the empty text), the THEME of an RGB colour is kept as the file's form with a comma and a space, and an RGB colour is `#rrggbb`.
fn colour(cursor: &mut Cursor<'_>) -> Option<String> {
    if cursor.eat("u") {
        return Some(String::new());
    }
    let inner = cursor.quoted()?;
    if inner.chars().count() > MAX_NAME_CHARS {
        return None;
    }
    if let Some((r, g, b)) = theme_of_rgb(inner) {
        return Some(format!("Theme(RGB({r}, {g}, {b}))"));
    }
    let (r, g, b) = rgb_of(inner)?;
    Some(Rgb(r, g, b).hex())
}

fn number(text: &str) -> bool {
    diacraft_calc::parse_decimal(text.trim()).is_some_and(f64::is_finite)
}

/// The rows of one table, from after its tag: each a bracket of `parts` parts.
fn table_rows(cursor: &mut Cursor<'_>, ranges: bool) -> Option<Vec<Assignment>> {
    let mut out = Vec::new();
    while cursor.eat("(") {
        if out.len() >= MAX_ASSIGNMENTS {
            return None;
        }
        cursor.spaces();
        let first = cursor.quoted()?;
        let matches = if ranges {
            if !cursor.comma() {
                return None;
            }
            let second = cursor.quoted()?;
            if !number(first) || !number(second) || first.chars().count() > MAX_VALUE_CHARS || second.chars().count() > MAX_VALUE_CHARS {
                return None;
            }
            Matches::Range { from: first.to_owned(), to: second.to_owned() }
        } else {
            if first.chars().count() > MAX_VALUE_CHARS {
                return None;
            }
            Matches::Value(first.to_owned())
        };
        if !cursor.comma() {
            return None;
        }
        let fill = colour(cursor)?;
        if !cursor.comma() {
            return None;
        }
        let text = colour(cursor)?;
        cursor.spaces();
        if !cursor.eat(")") {
            return None;
        }
        out.push(Assignment { matches, fill, text_color: (!text.is_empty()).then_some(text) });
    }
    Some(out)
}

/// The text of a `visDGColorItem` row, read whole; `None` where it is not in the form.
pub(super) fn parse(text: &str) -> Option<Read> {
    let digits = text.find(|c: char| !c.is_ascii_digit()).filter(|n| (1..=10).contains(n))?;
    let number = super::saved::item_number(text.get(..digits)?)?;
    let mut cursor = Cursor(text.get(digits..)?);
    let field = cursor.quoted()?;
    if !super::saved::is_braced(field) || field.chars().count() > MAX_FIELD_CHARS {
        return None;
    }
    let character = if cursor.eat("A") {
        TEXT_FIELD
    } else if cursor.eat("0") {
        NUMBER_FIELD
    } else {
        return None;
    };
    let mut tables: Vec<(ColoringMethod, Vec<Assignment>)> = Vec::new();
    while !cursor.0.is_empty() {
        let method = if cursor.eat("D0") {
            ColoringMethod::Unique
        } else if cursor.eat("R0") {
            ColoringMethod::Range
        } else {
            return None;
        };
        if tables.iter().any(|(m, _)| *m == method) || tables.len() == 2 {
            return None;
        }
        let found = table_rows(&mut cursor, method == ColoringMethod::Range)?;
        tables.push((method, found));
    }
    let mut tables = tables.into_iter();
    let (method, rows) = tables.next()?;
    let (_, other) = tables.next()?;
    Some(Read { number, field: field.to_owned(), character, method, rows, other })
}

// ---- writing -------------------------------------------------------------------------------------------------------------------

/// The text of a colour: `u` for none, the THEME of an RGB colour as it is held, else the RGB colour of a `#rrggbb`; `None` for any other word.
fn colour_text(word: &str) -> Option<String> {
    let word = word.trim();
    if word.is_empty() {
        return Some("u".to_owned());
    }
    if let Some((r, g, b)) = theme_of_rgb(word) {
        return Some(format!("'Theme(RGB({r}, {g}, {b}))'"));
    }
    let Rgb(r, g, b) = Rgb::parse(word)?;
    Some(format!("'RGB({r},{g},{b})'"))
}

/// A table: its tag and its rows. `None` where a row has no such text.
fn table(rows: &[Assignment], ranges: bool) -> Option<String> {
    let mut out = String::from(if ranges { "R0" } else { "D0" });
    for row in rows.iter().take(MAX_ASSIGNMENTS) {
        let fill = colour_text(&row.fill)?;
        let text = colour_text(row.text_color.as_deref().filter(|c| !c.eq_ignore_ascii_case("default")).unwrap_or_default())?;
        match (&row.matches, ranges) {
            (Matches::Value(v), false) if !v.contains('\'') => out.push_str(&format!("('{v}',{fill},{text})")),
            (Matches::Range { from, to }, true) if !from.contains('\'') && !to.contains('\'') && number(from) && number(to) => {
                out.push_str(&format!("('{from}','{to}',{fill},{text})"));
            }
            _ => return None,
        }
    }
    Some(out)
}

/// The text of the `visDGColorItem` row of a Color by Value item, with `character` after its field: its table first by the method it uses and the other table after it.
/// `None` for an item the text cannot hold, which DiaCraft's own rows hold.
pub(super) fn write(item: &Item, character: char) -> Option<String> {
    let simple = item.tag.is_empty()
        && super::saved::is_braced(&item.field)
        && !item.field.contains('\'')
        && !item.assignments.is_empty()
        && item.assignments.len() <= MAX_ASSIGNMENTS
        && item.other_assignments.len() <= MAX_ASSIGNMENTS
        && (1..=super::saved::MAX_NUMBER).contains(&item.number);
    if !simple {
        return None;
    }
    let ranges = item.coloring == ColoringMethod::Range;
    let (first, second) = (table(&item.assignments, ranges)?, table(&item.other_assignments, !ranges)?);
    Some(format!("{}'{}'{character}{first}{second}", item.number, item.field))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::super::definition::ItemType;
    use super::*;

    const OFF: &str = "Theme(RGB(191, 64, 64))";
    const ON: &str = "Theme(RGB(191, 159, 64))";

    fn unique(value: &str, fill: &str) -> Assignment {
        Assignment { matches: Matches::Value(value.to_owned()), fill: fill.to_owned(), text_color: None }
    }

    fn range(from: &str, to: &str, fill: &str) -> Assignment {
        Assignment { matches: Matches::Range { from: from.to_owned(), to: to.to_owned() }, fill: fill.to_owned(), text_color: None }
    }

    fn colours() -> String {
        format!("2'{{Status}}'AD0('Off','{OFF}',u)('On','{ON}',u)R0")
    }

    fn ranges_text() -> String {
        format!("1'{{Progress}}'0R0('52.5','70',u,u)('35','52.5',u,u)('0','35','RGB(255,128,0)','RGB(0,112,192)')D0('21','{OFF}',u)")
    }

    #[test]
    fn the_text_of_unique_values_is_read_part_by_part_and_written_back_the_same() {
        let read = parse(&colours()).expect("read whole");
        assert_eq!((read.number, read.field.as_str(), read.character, read.method), (2, "{Status}", TEXT_FIELD, ColoringMethod::Unique));
        assert_eq!(read.rows, [unique("Off", OFF), unique("On", ON)]);
        assert!(read.other.is_empty());
        let mut item = Item::new(ItemType::ColorByValue, "{Status}");
        item.number = 2;
        item.assignments = read.rows;
        assert_eq!(write(&item, TEXT_FIELD), Some(colours()));
    }

    #[test]
    fn the_text_of_ranges_has_its_table_first_and_the_other_table_after_it() {
        let read = parse(&ranges_text()).expect("read whole");
        assert_eq!((read.character, read.method), (NUMBER_FIELD, ColoringMethod::Range));
        let mut orange = range("0", "35", "#ff8000");
        orange.text_color = Some("#0070c0".to_owned());
        assert_eq!(read.rows, [range("52.5", "70", ""), range("35", "52.5", ""), orange]);
        assert_eq!(read.other, [unique("21", OFF)]);
        let mut item = Item::new(ItemType::ColorByValue, "{Progress}");
        item.number = 1;
        item.coloring = ColoringMethod::Range;
        item.assignments = read.rows;
        item.other_assignments = read.other;
        assert_eq!(write(&item, NUMBER_FIELD), Some(ranges_text()));
    }

    #[test]
    fn both_table_orders_and_spaces_after_commas_are_read() {
        let spaced = "1'{Progress}'0D0('21', 'Theme(RGB(191, 64, 64))', u)R0('0', '70', 'RGB(1, 2, 3)', u)";
        let read = parse(spaced).expect("read whole");
        assert_eq!(read.method, ColoringMethod::Unique);
        assert_eq!(read.rows, [unique("21", OFF)]);
        assert_eq!(read.other, [range("0", "70", "#010203")]);
    }

    #[test]
    fn a_picked_colour_is_written_as_the_rgb_colour_of_its_value_and_a_word_of_the_commands_has_no_such_text() {
        let mut item = Item::new(ItemType::ColorByValue, "{Status}");
        item.number = 1;
        item.assignments = vec![unique("On", "#0a141e"), unique("Off", ON), unique("Away", "")];
        item.assignments[0].text_color = Some("#00b050".to_owned());
        item.assignments[1].text_color = Some("default".to_owned());
        assert_eq!(write(&item, TEXT_FIELD), Some(format!("1'{{Status}}'AD0('On','RGB(10,20,30)','RGB(0,176,80)')('Off','{ON}',u)('Away',u,u)R0")));
        item.assignments[1].fill = "theme:accent1".to_owned();
        assert_eq!(write(&item, TEXT_FIELD), None, "a colour of the theme follows the theme: DiaCraft's own rows hold it");
    }

    #[test]
    fn a_text_that_is_not_in_the_form_is_not_read_whole() {
        let text = colours();
        for broken in [
            String::new(),
            "R0".to_owned(),
            text.replace("AD0", "BD0"),
            text.replace("AD0", "AD1"),
            text.replacen('2', "", 1),
            text.replace("',u)", "',s)"),
            format!("{text}x"),
            text.trim_end_matches("R0").to_owned(),
            format!("{text}D0"),
            format!("{}D0", text.trim_end_matches("R0")),
            format!("99999999999{}", text.trim_start_matches('2')),
            text.replace("('On'", "('On"),
            text.replace("R0", "R0('x','2',u,u)"),
            text.replace("(RGB(191, 64, 64))", "(HSL(1, 2, 3))"),
            text.replace("'Theme(RGB(191, 64, 64))'", "'HSL(1,2,3)'"),
            text.replace("'Theme(RGB(191, 64, 64))'", "'RGB(256,2,3)'"),
            text.replace("('Off'", "('O'ff'"),
        ] {
            assert!(parse(&broken).is_none(), "{broken:?}");
        }
    }

    #[test]
    fn an_item_the_text_cannot_hold_has_no_text() {
        let mut item = Item::new(ItemType::ColorByValue, "{Status}");
        item.number = 1;
        item.assignments = vec![unique("On", ON)];
        assert!(write(&item, TEXT_FIELD).is_some());
        let mut changed = item.clone();
        changed.assignments[0].matches = Matches::Value("O'Brien".to_owned());
        assert_eq!(write(&changed, TEXT_FIELD), None, "a quote in a value has no read form");
        changed = item.clone();
        changed.tag = "note".to_owned();
        assert_eq!(write(&changed, TEXT_FIELD), None);
        changed = item.clone();
        changed.assignments.clear();
        assert_eq!(write(&changed, TEXT_FIELD), None);
        changed = item.clone();
        changed.coloring = ColoringMethod::Range;
        changed.assignments = vec![range("x", "5", "")];
        assert_eq!(write(&changed, NUMBER_FIELD), None, "a bound that is no number");
        changed.assignments = vec![range("0", "5", "")];
        changed.other_assignments = vec![unique("it's", ON)];
        assert_eq!(write(&changed, NUMBER_FIELD), None, "a quote in a value of the other table");
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the reading of a `visDGColorItem` text:
    //!
    //! * `a_quoted_text_is_what_lies_between_its_first_two_quotes` (`Cursor::quoted`): for any part of a concrete text of quotes, letters and a comma, a quoted text
    //!   is read exactly when the part starts with a quote and holds another; it is what lies between the two, holds no quote, and the reading goes on right after the
    //!   second (its length, the two quotes and what is left are the part); else nothing is read;
    //! * `a_bound_read_as_a_finite_number_is_a_number`, `a_bound_read_as_nan_or_an_infinity_is_no_number` and `a_bound_read_as_no_number_is_no_number` ([`number`]):
    //!   with `diacraft_calc::parse_decimal` put out of the way by any finite `f64`, by NaN or an infinity, or by none, a bound is a number exactly in the first case.
    //!   (One harness with a stub that kept what it gave in `static` atomics failed inside std's `atomic_load` under Kani, on no line of DiaCraft's: three stubs
    //!   need no record).
    //!
    //! By reading, `rgb_of` and `three` read a leading `+` too (`RGB(+1,2,3)`), as `u8::from_str` does: harmless, noted for 0.2.9.
    //!
    //! Called: `Cursor::quoted(&mut self) -> Option<&str>` and the cursor's field, and `number(&str) -> bool`.
    //!
    //! **Not proved here:** that [`rgb_of`] reads `RGB(d,e,f)` back as its numbers: ` RGB(d,e,f) ` with each letter in either case and three digits
    //! any ran CBMC out of memory, and with the letters as written past 600 s. That a number of three digits is read only up to 255 (`RGB(abc,7,0)`
    //! with all three digits any ran CBMC out of memory, and `RGB(2bc,7,0)` with two any ran past 600 s): by reading, `parse::<u8>` refuses a number
    //! above 255, and a unit test refuses a text holding `RGB(256,2,3)`. And that any text up to 24 bytes is read without a panic and only in the
    //! form (`rgb_of`, `three`, `colour_text`), and the parse of a whole text ([`parse`]): symbolic text through `to_ascii_lowercase`, `split` and
    //! `parse::<u8>` is the shape earlier groups found past 600 s at four bytes; `parse` builds `Vec`s of `String`s. Every step is total (`get`,
    //! `strip_prefix`, `split`, `?`), so none panics by reading.

    use super::{Cursor, number};

    /// A text of quotes round a letter, an empty text, a comma and a letter after: `'x'`, `''` and `','` are quoted texts of it.
    const QUOTES: &str = "'x'','y";

    #[kani::proof]
    #[kani::unwind(10)]
    fn a_quoted_text_is_what_lies_between_its_first_two_quotes() {
        let (from, to): (usize, usize) = (kani::any(), kani::any());
        kani::assume((from <= to) & (to <= QUOTES.len()));
        let Some(part) = QUOTES.get(from..to) else { return };
        let opens = part.starts_with('\'');
        let closes = part.get(1..).is_some_and(|inner| inner.contains('\''));
        let mut cursor = Cursor(part);
        match cursor.quoted() {
            Some(text) => {
                assert!(opens & closes);
                assert!(!text.contains('\''));
                assert!(part.get(1..1 + text.len()).is_some_and(|between| core::ptr::eq(between, text)));
                assert_eq!(part.as_bytes().get(1 + text.len()), Some(&b'\''));
                assert!(part.get(text.len() + 2..).is_some_and(|rest| core::ptr::eq(rest, cursor.0)));
                assert_eq!(text.len() + 2 + cursor.0.len(), part.len());
                kani::cover!(text.is_empty() & !cursor.0.is_empty(), "an empty text and more after it");
                kani::cover!(text == ",", "a comma between quotes");
            }
            None => {
                assert!(!(opens & closes));
                assert!(core::ptr::eq(cursor.0, part));
                kani::cover!(opens & !part.is_empty() & (part.len() > 1), "a quote never closed");
            }
        }
    }

    /// In place of `diacraft_calc::parse_decimal`: any finite number, whatever the text.
    fn any_finite(_text: &str) -> Option<f64> {
        let n: f64 = kani::any();
        kani::assume(n.is_finite());
        Some(n)
    }

    /// In place of `diacraft_calc::parse_decimal`: NaN or an infinity, whatever the text.
    fn not_finite(_text: &str) -> Option<f64> {
        let n: f64 = kani::any();
        kani::assume(!n.is_finite());
        Some(n)
    }

    /// In place of `diacraft_calc::parse_decimal`: no number.
    fn no_number(_text: &str) -> Option<f64> {
        None
    }

    macro_rules! a_bound_is_a_number {
        ($name:ident, $read:ident, $number:literal) => {
            #[kani::proof]
            #[kani::stub(diacraft_calc::parse_decimal, $read)]
            fn $name() {
                assert_eq!(number(" 2.5 "), $number);
            }
        };
    }

    a_bound_is_a_number!(a_bound_read_as_a_finite_number_is_a_number, any_finite, true);
    a_bound_is_a_number!(a_bound_read_as_nan_or_an_infinity_is_no_number, not_finite, false);
    a_bound_is_a_number!(a_bound_read_as_no_number_is_no_number, no_number, false);
}
