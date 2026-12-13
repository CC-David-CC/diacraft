//! Color by Value and the cells a data graphic writes on its shape and gives back when it goes.
//!
//! * Our rule where the specification names no rule. A value meets a unique assignment when it is the same number, or the same text (what the field holds or what it
//!   shows; `TRUE` and `FALSE` in any letter case). It meets a range from its bottom to its top, both ends included, when both ends and the value are numbers: so a reversed range meets
//!   nothing and a text meets no range. The first assignment met in table order wins (75 belongs to the first of two ranges that share it), and of several Color by Value
//!   items the first that meets an assignment colours the shape.
//! * Our rule. Before the first write of a cell of the shape, what the cell held is kept in a `User` row of the shape, `DiaCraftDgOld` and the cell's name:
//!   nothing, a constant or a formula. Taking the data graphic off puts each back as it was, so a cell the shape inherited is inherited again.
//! * The shape holds `User.visDGCBVFill`, the colour of the assignment its value meets, by a formula over its Shape Data row of the field (an IF for
//!   each assignment in table order, STRSAME for a text, a comparison for a number, AND of two for a range; where none is met the fill the shape had), and `User.visDGOldColors`, 0. Its
//!   `FillForegnd` is a formula that refers to `visDGCBVFill` and its `FillBkgnd` a lighter tint of it. A change of Shape Data colours the shape by the calculation alone. The colour of an
//!   assignment held as the THEME of an RGB colour (the reference's form) is written as the colour the reference showed for it ([`shown`]).
//! * A range row with no fill gives, in `visDGCBVFill`, `BLEND` of `THEMEVAL("FillColor")` and white by its place in its table (0, one third, two thirds,
//!   then wholly), so that a change of the drawing's theme recolours the shape by calculation. A unique-value row with no fill colours nothing.
//! * A text colour an assignment sets is no `User` row: every `Character` row of the shape gets, as its `Color`, an IF for each assignment that sets one, in table
//!   order, tested as the fill is, and otherwise the colour that row had (kept in `DiaCraftDgOld`, put back with the graphic). With no text colour set no `Character` cell is written.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Resolver, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value};

use super::definition::{Assignment, ColoringMethod, Item, ItemType, MAX_ASSIGNMENTS, Matches};
use super::icon_rule::{self, Side};
use super::icon_set;
use super::{Problem, user_value, value_row};
use crate::draw::read::Reader;
use crate::draw::shape_mut;
use crate::draw::shapedata::Field;
use crate::formatting::{Paint, Rgb, parse_paint};
use crate::theme::pick_colour;

/// The start of the name of a `User` row that keeps what a cell held.
pub(super) const KEPT: &str = "DiaCraftDgOld";
/// The `User` row of a shape that Color by Value colours: the colour of the assignment its value meets, and the one that says which fill cell takes it.
pub(super) const FILL_ROW: &str = "visDGCBVFill";
pub(super) const OLD_COLOURS_ROW: &str = "visDGOldColors";
/// The most `Character` rows of a shape whose colour a data graphic writes.
const MAX_TEXT_ROWS: usize = 64;

/// What a colour cell holds for `paint` on `page`.
fn colour_cell(doc: &Document, page: u32, paint: Paint) -> Option<Cell> {
    match paint {
        Paint::Colour(rgb) => Some(Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())))),
        Paint::Theme(pick) => {
            let now = pick_colour(doc, page, pick).map_or_else(|| "#000000".to_owned(), |rgb| rgb.hex());
            Some(Cell::with_formula(&pick.formula(), Some(Value::from_text(&now))))
        }
        Paint::Default => Some(Cell::with_formula("THEMEVAL()", None)),
        Paint::None => None,
    }
}

/// What a colour cell holds for the colour `fill` of an assignment on `page` (`#rrggbb` or a colour of the theme): `None` for a text that is no colour. The swatch of a legend entry holds it.
pub(super) fn paint_cell(doc: &Document, page: u32, fill: &str) -> Option<Cell> {
    if let Some(place) = fill.strip_prefix(OPEN_WORD).and_then(|place| place.parse().ok()) {
        return Some(Cell::with_formula(&open_range_formula(place), None));
    }
    if let Some((r, g, b)) = theme_of_rgb(fill) {
        return colour_cell(doc, page, Paint::Colour(shown(r, g, b)));
    }
    parse_paint(fill, "fill", true).ok().and_then(|paint| colour_cell(doc, page, paint))
}

/// The start of the word a swatch holds for a range row with no fill: `open:` and the row's place in its table.
const OPEN_WORD: &str = "open:";

/// The word a swatch holds for the fill of row `place` (from 0) of a table of ranges: the row's own colour, or for a row with no fill the theme's fill mixed with white by its place.
pub(super) fn swatch_word(assignment: &Assignment, place: usize) -> String {
    if assignment.fill.is_empty() && matches!(assignment.matches, Matches::Range { .. }) {
        format!("{OPEN_WORD}{place}")
    } else {
        assignment.fill.clone()
    }
}

/// The colours the rows of a table of ranges with no fill show on `page`: the drawing theme's fill colour mixed with white by 0, one third, two thirds and wholly, for the first, second, third and
/// any later row, as the shape works them out; `None` where the calculation cannot say. The swatches of Edit Item show them.
pub fn open_fills(doc: &Document, page: u32) -> [Option<Rgb>; 4] {
    let formulas: Vec<String> = (0..4).map(open_range_formula).collect();
    let found = crate::theme::evaluate_colour_formulas(doc, page, &formulas).unwrap_or_default();
    let at = |n: usize| found.get(n).copied().flatten();
    [at(0), at(1), at(2), at(3)]
}

/// The formula of the colour of a range row with no fill, the `place`th of its table, counted from 0: the drawing theme's fill colour mixed with white by 0, one third, two
/// thirds, and wholly for the fourth row and any later.
pub(super) fn open_range_formula(place: usize) -> String {
    let white = match place {
        0 => "0",
        1 => "1/3",
        2 => "2/3",
        _ => "1",
    };
    format!("BLEND(THEMEVAL(\"FillColor\"),RGB(255,255,255),{white})")
}

fn whole(n: u8) -> Cell {
    Cell::constant(Value::from_text(&n.to_string()))
}

/// The `IX` of the `Character` rows of the shape's own sheet, and 0.
fn text_rows(doc: &Document, at: &ShapeRef) -> Vec<u32> {
    let mut rows = vec![0];
    if let Some(section) = doc.shape(at).and_then(|s| s.sheet.section(&SectionKey::new("Character", None))) {
        rows.extend(section.rows.iter().filter(|r| !r.del).filter_map(|r| r.ix).filter(|ix| *ix != 0).take(MAX_TEXT_ROWS));
    }
    rows
}

/// The numbers of a colour held as the reference holds one of Color by Value's: `Theme(RGB(191, 64, 64))`.
pub(crate) fn theme_of_rgb(text: &str) -> Option<(u8, u8, u8)> {
    let lower = text.trim().to_ascii_lowercase();
    let inner = lower.strip_prefix("theme(rgb(")?.strip_suffix("))")?;
    let mut parts = inner.split(',').map(|part| part.trim().parse::<u8>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some((r, g, b))
}

/// The hue, in degrees, of row `n` (counted from 1) of the colours a new Color by Value item of unique values offers (the owner's ruling of 12-11): rows 1 to 8 step 45 degrees
/// from 0; each round after that has as many rows as all the rounds before it and takes the middle of every gap the hues so far leave (rows 9 to 16: 22.5, 67.5 …; rows 17 to 32: 11.25, 33.75 …).
/// From row 2^53 on, the place in a round rounds up to the round's end in an `f64`, and some hues to 360: those are 0, the same hue.
fn offered_hue(n: usize) -> f64 {
    let at = n.saturating_sub(1);
    if at < 8 {
        return 45.0 * at as f64;
    }
    let (mut start, mut gap) = (8_usize, 45.0_f64);
    while let Some(end) = start.checked_mul(2) {
        if at < end {
            let hue = gap * (at - start) as f64 + gap / 2.0;
            return if hue < 360.0 { hue } else { 0.0 };
        }
        (start, gap) = (end, gap / 2.0);
    }
    0.0
}

/// The channels of the colour of hue `hue` (degrees, 0 up to 360) whose largest channel is `chroma` above its smallest, each lifted by `add`; in the unit `chroma` and `add` are in.
fn hue_channels(hue: f64, chroma: f64, add: f64) -> (f64, f64, f64) {
    let sixths = hue / 60.0;
    let middle = chroma * (1.0 - ((sixths % 2.0) - 1.0).abs());
    let (r, g, b) = match sixths.floor() as u8 {
        0 => (chroma, middle, 0.0),
        1 => (middle, chroma, 0.0),
        2 => (0.0, chroma, middle),
        3 => (0.0, middle, chroma),
        4 => (middle, 0.0, chroma),
        _ => (chroma, 0.0, middle),
    };
    (r + add, g + add, b + add)
}

/// A channel as a byte, a half going to the even byte (so that the 126.5 the census read as 126 is 126).
fn channel_byte(x: f64) -> u8 {
    x.round_ties_even().clamp(0.0, 255.0) as u8
}

/// The base and the colour shown of row `n` (from 1) of the unique-value colours a new item offers: the colour shown is the row's hue at full saturation and a value of 253 of 255 (the census read
/// 253, 0, 0; 253, 190, 0 and the seven after them, except that rows 4 and 6 read 64 where this gives 63, which the owner accepted), and the base the file holds inside `THEME(RGB(..))` is the same hue
/// at 50 % saturation and lightness (191, 64, 64 and 191, 159, 64 for the first two as read; the others are the pattern's and provisional until census part 56 reads them).
pub fn offered(n: usize) -> (Rgb, Rgb) {
    let hue = offered_hue(n);
    let (r, g, b) = hue_channels(hue, 127.5, 63.75);
    let (sr, sg, sb) = hue_channels(hue, 253.0, 0.0);
    (Rgb(channel_byte(r), channel_byte(g), channel_byte(b)), Rgb(channel_byte(sr), channel_byte(sg), channel_byte(sb)))
}

/// The fill of row `n` (from 1) of the unique-value colours a new item offers, as the reference's file holds it: `Theme(RGB(191, 64, 64))` for row 1.
pub fn offered_fill(n: usize) -> String {
    let (Rgb(r, g, b), _) = offered(n);
    format!("Theme(RGB({r}, {g}, {b}))")
}

/// The colour the reference showed for the THEME of an RGB colour: for a base the unique-value colours of a new item offer ([`offered`]) the colour that row shows, 253, 0, 0 for
/// 191, 64, 64 and 253, 190, 0 for 191, 159, 64 as read; for any other the generator's rule, **its hue at full saturation, the largest channel 253 and the smallest 0**; a grey, which has no hue,
/// shows as itself.
pub(super) fn shown(r: u8, g: u8, b: u8) -> Rgb {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    // A base the generator makes stands at 50 % saturation and lightness, within a byte or two: only those are looked up.
    let at_half = i16::from(most).abs_diff(i16::from(least) + 127) <= 2 && (i16::from(most) + i16::from(least)).abs_diff(255) <= 2;
    if at_half && let Some((_, shown)) = (1..=MAX_ASSIGNMENTS).map(offered).find(|(base, _)| *base == Rgb(r, g, b)) {
        return shown;
    }
    if r == g && g == b {
        return Rgb(r, g, b);
    }
    let (hue, _, _) = diacraft_color::Rgba { r, g, b, a: 255 }.to_hsl();
    let (sr, sg, sb) = hue_channels(hue.rem_euclid(360.0), 253.0, 0.0);
    Rgb(channel_byte(sr), channel_byte(sg), channel_byte(sb))
}

/// The colour a fill of the reference's form (`Theme(RGB(191, 64, 64))`) shows, for the dialog's swatch; `None` for any other text.
pub fn shown_fill(text: &str) -> Option<Rgb> {
    let (r, g, b) = theme_of_rgb(text)?;
    Some(shown(r, g, b))
}

/// The paint the colour text of an assignment's fill names: a colour of the reference's form shows as [`shown`] says, any other is a command's colour.
fn paint_of(text: &str) -> Option<Paint> {
    match theme_of_rgb(text) {
        Some((r, g, b)) => Some(Paint::Colour(shown(r, g, b))),
        None => parse_paint(text, "fill", true).ok(),
    }
}

/// The formula that gives the colour of an assignment's fill; `None` for a text that is no colour, which is passed over.
fn fill_colour(text: &str) -> Option<String> {
    match paint_of(text)? {
        Paint::Colour(rgb) => Some(rgb.formula()),
        Paint::Theme(pick) => Some(pick.formula()),
        Paint::Default | Paint::None => None,
    }
}

/// What the value of item `n` (counted from 1) is read by on the shape: the formula that gives it, and what it is.
fn item_source(item: &Item, n: usize, fields: &[Field]) -> Option<(String, icon_set::Basis)> {
    match super::host::braced(&item.field) {
        Some(label) => {
            let field = super::host::field_named(fields, label)?;
            Some((format!("Prop.{}", field.row), icon_set::basis(Some(field))))
        }
        None => Some((format!("User.{}", value_row(n)), icon_set::basis(None))),
    }
}

/// The test that the value `f` meets an assignment (as a formula); `None` for one that can meet nothing.
fn assignment_test(f: &str, basis: &icon_set::Basis, matches: &Matches) -> Option<String> {
    let value = if basis.percent { format!("{f}*100") } else { f.to_owned() };
    match matches {
        Matches::Value(wanted) => {
            let text = format!("STRSAME({f},{})", icon_rule::words(wanted));
            let number = wanted.trim();
            Some(match (icon_rule::literal(number), basis.side) {
                (Some(_), Side::Number | Side::Date) => format!("{value}={number}"),
                (Some(_), Side::Dynamic) => format!("IF({},{value}={number},{text})", icon_rule::is_number(f)),
                _ => text,
            })
        }
        Matches::Range { from, to } => {
            let (from, to) = (from.trim(), to.trim());
            icon_rule::literal(from)?;
            icon_rule::literal(to)?;
            let ends = format!("AND({value}>={from},{value}<={to})");
            match basis.side {
                Side::Text => None,
                Side::Dynamic => Some(format!("AND({},{ends})", icon_rule::is_number(f))),
                Side::Number | Side::Date => Some(ends),
            }
        }
    }
}

/// The colour formula of an assignment's fill: its own colour, or for a range row with no fill the theme's fill mixed with white by its place; `None` for a unique-value row
/// with no fill and for a text that is no colour, which colour nothing.
fn fill_formula(assignment: &Assignment, place: usize) -> Option<String> {
    if assignment.fill.is_empty() {
        return matches!(assignment.matches, Matches::Range { .. }).then(|| open_range_formula(place));
    }
    fill_colour(&assignment.fill)
}

/// The colour formula of an assignment's text colour; `None` for Use Default and for a text that is no colour.
fn text_formula(assignment: &Assignment, _place: usize) -> Option<String> {
    fill_colour(assignment.text_color.as_deref()?)
}

/// An IF for each assignment of each Color by Value item in table order, the first that is met giving `colour_of`'s colour, and `old` where none is. `None` where no assignment can be met on
/// the shape.
fn chain(items: &[Item], fields: &[Field], old: &str, colour_of: fn(&Assignment, usize) -> Option<String>) -> Option<String> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for (n, item) in items.iter().enumerate().filter(|(_, item)| item.kind == ItemType::ColorByValue) {
        let Some((f, basis)) = item_source(item, n + 1, fields) else { continue };
        for (place, assignment) in item.assignments.iter().enumerate() {
            let method_fits = matches!(
                (&assignment.matches, item.coloring),
                (Matches::Value(_), ColoringMethod::Unique) | (Matches::Range { .. }, ColoringMethod::Range)
            );
            let test = if method_fits { assignment_test(&f, &basis, &assignment.matches) } else { None };
            if let (Some(test), Some(colour)) = (test, colour_of(assignment, place)) {
                parts.push((test, colour));
            }
        }
    }
    if parts.is_empty() {
        return None;
    }
    let mut text = old.to_owned();
    for (test, colour) in parts.into_iter().rev() {
        text = format!("IF({test},{colour},{text})");
    }
    Some(text)
}

/// The formula of `visDGCBVFill`: the fill of the assignment the value meets, and `old` where none is.
fn fill_chain(items: &[Item], fields: &[Field], old: &str) -> Option<String> {
    chain(items, fields, old, fill_formula)
}

/// The formula of the text colour of a `Character` row: the text colour of the assignment the value meets among those that set one, and `old` where none is. `None` where no
/// assignment sets a text colour.
fn text_chain(items: &[Item], fields: &[Field], old: &str) -> Option<String> {
    chain(items, fields, old, text_formula)
}

/// The text a cell of a shape holds now, as the calculation gives it.
fn resolved_text(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> String {
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at.clone()), addr)
        .and_then(|r| r.value.cell.and_then(|c| c.value.clone()))
        .map_or_else(String::new, |v| v.text().to_owned())
}

/// The fill the shape had before Color by Value, frozen as an RGB call: what its `FillForegnd` kept for the data graphic held, or holds now.
fn old_fill(doc: &Document, at: &ShapeRef) -> String {
    let kept = doc.shape(at).and_then(|s| user_value(s, &format!("{KEPT}FillForegnd")));
    let text = match kept {
        Some(encoded) => encoded.splitn(3, '|').nth(2).unwrap_or_default().to_owned(),
        None => resolved_text(doc, at, &CellAddr::direct("FillForegnd")),
    };
    Rgb::parse(&text).unwrap_or(Rgb(255, 255, 255)).formula()
}

/// What the `User` row `name` of `shape` holds in its `Value` and its `Prompt` cells.
fn user_texts(shape: &diacraft_doc::Shape, name: &str) -> Option<(String, String)> {
    let row = shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(name))?;
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map_or_else(String::new, |v| v.text().to_owned());
    Some((text("Value"), text("Prompt")))
}

/// What the `Character` row `ix` of the shape had for its text colour before Color by Value, as the formula of the last else of its chain: the formula the cell had of its own,
/// which goes on following the theme where it did, else its colour frozen as an RGB call. What the row's `Color` kept for the data graphic held counts, else what it holds now.
fn old_text(doc: &Document, at: &ShapeRef, ix: u32) -> String {
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color");
    let kept = doc.shape(at).and_then(|s| user_texts(s, &format!("{KEPT}Char{ix}Color")));
    let (own, text) = match kept {
        Some((encoded, formula)) => {
            let own = encoded.starts_with('F').then_some(formula);
            (own, encoded.splitn(3, '|').nth(2).unwrap_or_default().to_owned())
        }
        None => {
            let own = doc.shape(at).and_then(|s| match s.sheet.lookup(&addr) {
                Lookup::Found(cell) => match &cell.formula {
                    FormulaSlot::Local(f) => Some(f.source.to_string()),
                    _ => None,
                },
                _ => None,
            });
            (own, resolved_text(doc, at, &addr))
        }
    };
    if let Some(formula) = own.filter(|f| !f.trim().is_empty()) {
        return formula;
    }
    // A colour as `#rrggbb`, or as the number of a colour of the drawing's table.
    let table = || {
        let index = text.trim().parse::<f64>().ok().filter(|n| n.is_finite() && (0.0..1.0e9).contains(n))?;
        doc.color(index.round() as i64).map(|c| Rgb(c.r, c.g, c.b))
    };
    Rgb::parse(&text).or_else(table).unwrap_or(Rgb(0, 0, 0)).formula()
}

fn user_addr(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

/// Colours the shape at `at` of `page` as its Color by Value items say, keeping what it held. → the cells written.
pub(super) fn colour(doc: &mut Document, page: u32, at: &ShapeRef, items: &[Item]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    if !items.iter().any(|i| i.kind == ItemType::ColorByValue) {
        return Ok(Vec::new());
    }
    let fields = crate::draw::shapedata::read_at(doc, at)?.fields;
    let Some(chain) = fill_chain(items, &fields, &old_fill(doc, at)) else { return Ok(Vec::new()) };
    let sheet = SheetRef::Shape(at.clone());
    let mut writes: Vec<(CellAddr, Cell)> = Vec::new();
    {
        let reader = Reader::new(doc);
        if !(1.0..=40.0).contains(&reader.number(&sheet, "FillPattern")) {
            writes.push((CellAddr::direct("FillPattern"), whole(1)));
        }
        if reader.number(&sheet, "FillGradientEnabled") != 0.0 {
            writes.push((CellAddr::direct("FillGradientEnabled"), whole(0)));
        }
    }
    writes.push((user_addr(FILL_ROW), Cell::with_formula(&chain, None)));
    writes.push((user_addr(OLD_COLOURS_ROW), whole(0)));
    writes.push((CellAddr::direct("FillForegnd"), Cell::with_formula(&format!("User.{FILL_ROW}"), None)));
    writes.push((CellAddr::direct("FillBkgnd"), Cell::with_formula(&format!("TINT(BLEND(User.{FILL_ROW},FillForegnd,0.5),20)"), None)));
    // A text colour an assignment sets is a formula over the field's row on every `Character` row; with none set no cell is written.
    for ix in text_rows(doc, at) {
        if let Some(formula) = text_chain(items, &fields, &old_text(doc, at, ix)) {
            writes.push((CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color"), Cell::with_formula(&formula, None)));
        }
    }
    let cells = writes.iter().map(|(addr, _)| (sheet.clone(), addr.clone())).collect();
    keep_and_write(doc, page, at, writes)?;
    Ok(cells)
}

// ---- the cells kept ----------------------------------------------------------------------------------------------------------------

/// Which kept cells a restore puts back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kept {
    /// The colours Color by Value wrote.
    Colours,
    /// Every cell the data graphic wrote on its shape.
    All,
}

/// The name of the row that keeps what the cell at `addr` held. `None` for a cell no data graphic writes.
fn kept_name(addr: &CellAddr) -> Option<String> {
    let cell = addr.cell.as_str();
    match (&addr.section, &addr.row) {
        (None, _) => Some(format!("{KEPT}{cell}")),
        (Some(key), Some(RowKey::Ix(ix))) if key.name.as_str() == "Character" => Some(format!("{KEPT}Char{ix}{cell}")),
        _ => None,
    }
}

/// The cell the row `name` keeps.
fn kept_addr(name: &str) -> Option<CellAddr> {
    let rest = name.strip_prefix(KEPT)?;
    match rest.strip_prefix("Char").and_then(|r| r.strip_suffix("Color")) {
        Some(ix) => Some(CellAddr::in_row("Character", None, RowKey::Ix(ix.parse().ok()?), "Color")),
        None => Some(CellAddr::direct(rest)),
    }
}

fn is_colour(addr: &CellAddr) -> bool {
    matches!(addr.cell.as_str(), "FillForegnd" | "FillBkgnd" | "FillPattern" | "FillGradientEnabled" | "Color")
}

/// What was at `addr`, as the two cells of a row: the `Value` says which kind of thing it was, whether it had a value, its unit and its value; the `Prompt` holds its formula.
fn encode(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> (String, String) {
    let Some(sheet) = doc.shape(at).map(|s| &s.sheet) else { return ("S0||".to_owned(), String::new()) };
    match sheet.lookup(addr) {
        Lookup::Found(cell) => {
            let (kind, formula) = match &cell.formula {
                FormulaSlot::Local(f) => ('F', f.source.to_string()),
                FormulaSlot::Inherit => ('I', String::new()),
                FormulaSlot::NoFormula => ('N', String::new()),
                FormulaSlot::Absent => ('C', String::new()),
            };
            let held = u8::from(cell.value.is_some());
            let unit = cell.unit.as_deref().unwrap_or("");
            let value = cell.value.as_ref().map_or("", |v| v.text());
            (format!("{kind}{held}|{unit}|{value}"), formula)
        }
        _ => {
            // Nothing there: what was missing, the cell, its row or its section.
            let absent = match (&addr.section, &addr.row) {
                (Some(key), Some(RowKey::Ix(ix))) => match sheet.section(key) {
                    None => 'S',
                    Some(section) if !section.rows.iter().any(|r| r.ix == Some(*ix)) => 'R',
                    Some(_) => 'A',
                },
                _ => 'A',
            };
            (format!("{absent}0||"), String::new())
        }
    }
}

/// The cell a kept row holds, or `None` where there was none.
fn decode(value: &str, formula: &str) -> Option<Cell> {
    let mut parts = value.splitn(3, '|');
    let head = parts.next()?;
    let unit = parts.next()?;
    let text = parts.next()?;
    let mut chars = head.chars();
    let (kind, held) = (chars.next()?, chars.next()? == '1');
    let value = held.then(|| Value::from_text(text));
    let mut cell = match kind {
        'F' => Cell::with_formula(formula, value),
        'I' => Cell { formula: FormulaSlot::Inherit, value, ..Cell::new() },
        'N' => Cell { formula: FormulaSlot::NoFormula, value, ..Cell::new() },
        'C' => Cell { value, ..Cell::new() },
        _ => return None,
    };
    if !unit.is_empty() {
        cell.unit = Some(Arc::from(unit));
    }
    Some(cell)
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// Writes `writes` on the shape at `at`, keeping first what each cell held where nothing is kept for it yet.
pub(super) fn keep_and_write(doc: &mut Document, page: u32, at: &ShapeRef, writes: Vec<(CellAddr, Cell)>) -> Result<(), Problem> {
    let mut kept: Vec<(String, String, String)> = Vec::new();
    for (addr, _) in &writes {
        let Some(name) = kept_name(addr) else { continue };
        if doc.shape(at).is_some_and(|s| user_value(s, &name).is_some()) || kept.iter().any(|(n, ..)| *n == name) {
            continue;
        }
        let (value, formula) = encode(doc, at, addr);
        kept.push((name, value, formula));
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut sheet = shape.counted_sheet();
    for (name, value, formula) in kept {
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(&name), "Value"), string(&value))?;
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(&name), "Prompt"), string(&formula))?;
    }
    for (addr, cell) in writes {
        sheet.set_cell(&addr, cell)?;
    }
    Ok(())
}

/// Puts back what the cells held that the data graphic wrote, and forgets them. → whether anything was kept.
pub(super) fn restore(doc: &mut Document, page: u32, at: &ShapeRef, which: Kept) -> Result<bool, Problem> {
    let found: Vec<(String, CellAddr, String, String)> = {
        let Some(shape) = doc.shape(at) else { return Ok(false) };
        let Some(users) = shape.sheet.section(&SectionKey::new("User", None)) else { return Ok(false) };
        users
            .rows
            .iter()
            .filter_map(|row| {
                let name = row.name.as_deref()?;
                let addr = kept_addr(name)?;
                if which == Kept::Colours && !is_colour(&addr) {
                    return None;
                }
                let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map_or(String::new(), |v| v.text().to_owned());
                Some((name.to_owned(), addr, text("Value"), text("Prompt")))
            })
            .collect()
    };
    if found.is_empty() {
        return Ok(false);
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut sheet = shape.counted_sheet();
    for (_, addr, value, formula) in &found {
        match decode(value, formula) {
            Some(cell) => {
                sheet.set_cell(addr, cell)?;
            }
            None => {
                sheet.remove_cell(addr);
                remove_emptied(&mut sheet, addr, value)?;
            }
        }
    }
    let gone: HashSet<&str> = found.iter().map(|(name, ..)| name.as_str()).collect();
    remove_user_rows(&mut sheet, |name| gone.contains(name))?;
    Ok(true)
}

/// Takes out the row, and the section, that held only the cell the data graphic made in them.
fn remove_emptied(sheet: &mut diacraft_doc::Counted<'_>, addr: &CellAddr, kept: &str) -> Result<(), Problem> {
    let (Some(key), Some(RowKey::Ix(ix))) = (&addr.section, &addr.row) else { return Ok(()) };
    if kept.starts_with('A') {
        return Ok(());
    }
    let empty = |row: &Row| row.ix == Some(*ix) && row.cells.is_empty();
    if sheet.sheet.section(key).is_some_and(|s| s.rows.iter().any(|r| empty(r))) {
        sheet.section_mut(key)?.retain_rows(|r| !empty(r));
    }
    if kept.starts_with('S') {
        sheet.remove_sections(|s| s.name.as_str() == key.name.as_str() && s.rows.is_empty() && s.cells.is_empty());
    }
    Ok(())
}

/// Takes out the `User` rows whose names `gone` says.
pub(super) fn remove_user_rows(sheet: &mut diacraft_doc::Counted<'_>, gone: impl Fn(&str) -> bool) -> Result<(), Problem> {
    let key = SectionKey::new("User", None);
    let any = sheet.sheet.section(&key).is_some_and(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(&gone)));
    if any {
        sheet.section_mut(&key)?.retain_rows(|r| !r.name.as_deref().is_some_and(&gone));
        sheet.remove_sections(|s| s.name.as_str() == key.name.as_str() && s.rows.is_empty() && s.cells.is_empty());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_theme_of_an_rgb_colour_is_read_and_shown_as_the_reference_showed_it() {
        assert_eq!(theme_of_rgb("Theme(RGB(191, 64, 64))"), Some((191, 64, 64)));
        assert_eq!(theme_of_rgb(" THEME(rgb(1,2,3)) "), Some((1, 2, 3)));
        for text in [
            "",
            "#ff0000",
            "Theme(RGB(1, 2))",
            "Theme(RGB(1, 2, 3, 4))",
            "Theme(RGB(256, 2, 3))",
            "Theme(RGB(a, 2, 3))",
            "Theme(RGB(1, 2, 3)",
            "Theme(1, 2, 3)",
        ] {
            assert_eq!(theme_of_rgb(text), None, "{text:?}");
        }
        assert_eq!(shown(191, 64, 64), Rgb(253, 0, 0));
        assert_eq!(shown(191, 159, 64), Rgb(253, 190, 0));
        // The first sixteen rows of the generator, as the owner checked them: each base, and the colour it shows (rows 4 and 6 give 63 where the census read 64).
        let rows = [
            ((191, 64, 64), (253, 0, 0)),
            ((191, 159, 64), (253, 190, 0)),
            ((128, 191, 64), (126, 253, 0)),
            ((64, 191, 96), (0, 253, 63)),
            ((64, 191, 191), (0, 253, 253)),
            ((64, 96, 191), (0, 63, 253)),
            ((128, 64, 191), (126, 0, 253)),
            ((191, 64, 159), (253, 0, 190)),
            ((191, 112, 64), (253, 95, 0)),
            ((175, 191, 64), (221, 253, 0)),
            ((80, 191, 64), (32, 253, 0)),
            ((64, 191, 143), (0, 253, 158)),
            ((64, 143, 191), (0, 158, 253)),
            ((80, 64, 191), (32, 0, 253)),
            ((175, 64, 191), (221, 0, 253)),
            ((191, 64, 112), (253, 0, 95)),
        ];
        for (n, (base, want)) in rows.into_iter().enumerate() {
            assert_eq!(offered(n + 1), (Rgb(base.0, base.1, base.2), Rgb(want.0, want.1, want.2)), "row {}", n + 1);
            assert_eq!(shown(base.0, base.1, base.2), Rgb(want.0, want.1, want.2), "row {}", n + 1);
            assert_eq!(offered_fill(n + 1), format!("Theme(RGB({}, {}, {}))", base.0, base.1, base.2));
        }
        // The hue of every row is in 0 up to 360 and no two rows share one, up to the most rows a table holds.
        let hues: Vec<f64> = (1..=MAX_ASSIGNMENTS).map(offered_hue).collect();
        assert!(hues.iter().all(|h| (0.0..360.0).contains(h)));
        assert!(hues.iter().enumerate().all(|(i, a)| hues.iter().skip(i + 1).all(|b| a != b)));
        // A round fills the middle of the gaps: row 17 is 11.25 degrees and row 33 is 5.625.
        assert_eq!((offered_hue(9), offered_hue(17), offered_hue(33)), (22.5, 11.25, 5.625));
        assert_eq!(shown_fill("Theme(RGB(191, 64, 64))"), Some(Rgb(253, 0, 0)));
        assert_eq!(shown_fill("#fd0000"), None);
        // Any other base shows its hue at full saturation, the largest channel 253 and the smallest 0, whatever its lightness (B3); a grey shows as itself.
        assert_eq!(shown(64, 64, 191), Rgb(0, 0, 253));
        assert_eq!(shown(10, 10, 200), Rgb(0, 0, 253));
        assert_eq!(shown(255, 128, 0), Rgb(253, 127, 0));
        assert_eq!(shown(128, 128, 128), Rgb(128, 128, 128));
        // The base of row 17 (hue 11.25 degrees) is looked up, and shows what the generator says.
        let (base, wanted) = offered(17);
        assert_eq!(shown(base.0, base.1, base.2), wanted);
        assert_eq!((wanted.0, wanted.2), (253, 0));
    }

    #[test]
    fn row_17_and_every_row_of_the_generator_hold_the_rule_of_the_shown_colour() {
        assert_eq!(offered(17), (Rgb(191, 88, 64), Rgb(253, 47, 0)));
        assert_eq!(offered_fill(17), "Theme(RGB(191, 88, 64))");
        for n in 1..=MAX_ASSIGNMENTS {
            let (base, shown_here) = offered(n);
            let (most, least) = (shown_here.0.max(shown_here.1).max(shown_here.2), shown_here.0.min(shown_here.1).min(shown_here.2));
            assert_eq!((most, least), (253, 0), "row {n}");
            assert_eq!(shown(base.0, base.1, base.2), shown_here, "row {n}");
        }
        // A base of no hue shows as itself.
        assert_eq!(shown_fill("Theme(RGB(128, 128, 128))"), Some(Rgb(128, 128, 128)));
    }

    #[test]
    fn a_range_row_with_no_fill_is_the_themes_fill_mixed_with_white_by_its_place_and_a_unique_row_with_none_colours_nothing() {
        let formulas: Vec<String> = (0..5).map(open_range_formula).collect();
        assert_eq!(formulas[0], "BLEND(THEMEVAL(\"FillColor\"),RGB(255,255,255),0)");
        assert!(formulas[1].ends_with(",1/3)") && formulas[2].ends_with(",2/3)") && formulas[3].ends_with(",1)") && formulas[4].ends_with(",1)"));
        for formula in &formulas {
            assert!(diacraft_formula::parse(formula).ast.is_ok(), "{formula}");
        }
        let range = Assignment { matches: Matches::Range { from: "0".to_owned(), to: "5".to_owned() }, fill: String::new(), text_color: None };
        let unique = Assignment { matches: Matches::Value("x".to_owned()), fill: String::new(), text_color: None };
        assert_eq!(fill_formula(&range, 1), Some(formulas[1].clone()));
        assert_eq!(fill_formula(&unique, 1), None);
        assert_eq!(swatch_word(&range, 2), "open:2");
        assert_eq!(swatch_word(&unique, 2), "");
        let coloured = Assignment { fill: "#00ff00".to_owned(), text_color: Some("#112233".to_owned()), ..range };
        assert_eq!(fill_formula(&coloured, 0).as_deref(), Some("RGB(0,255,0)"));
        assert_eq!(text_formula(&coloured, 0).as_deref(), Some("RGB(17,34,51)"));
        assert_eq!(text_formula(&Assignment { text_color: None, ..coloured }, 0), None, "Use Default sets no text colour");
    }

    #[test]
    fn the_formulas_of_the_assignments_are_one_if_for_each_in_table_order_and_the_old_fill_last() {
        let fields = [];
        let item = |field: &str, assignments: Vec<Assignment>| {
            let mut item = Item::new(ItemType::ColorByValue, field);
            item.assignments = assignments;
            item
        };
        let on = |value: &str, fill: &str| Assignment { matches: Matches::Value(value.to_owned()), fill: fill.to_owned(), text_color: None };
        // A field the shape lacks gives no chain.
        assert_eq!(fill_chain(&[item("{Status}", vec![on("On", "#00ff00")])], &fields, "RGB(1,2,3)"), None);
        // An expression's value is read from its row, as a number or a text.
        let chain =
            fill_chain(&[item("A+1", vec![on("On", "#00ff00"), on("5", "Theme(RGB(191, 64, 64))")])], &fields, "RGB(1,2,3)").expect("a chain");
        assert_eq!(
            chain,
            "IF(STRSAME(User.DiaCraftDgValue1,\"On\"),RGB(0,255,0),IF(IF(NOT(ISERRVALUE(User.DiaCraftDgValue1+0)),User.DiaCraftDgValue1=5,STRSAME(User.DiaCraftDgValue1,\"5\")),RGB(253,0,0),RGB(1,2,3)))"
        );
        assert!(diacraft_formula::parse(&chain).ast.is_ok());
    }

    #[test]
    fn a_kept_cell_comes_back_as_it_was() {
        for (value, formula, want) in [
            ("F1||#ff0000", "RGB(255,0,0)", Some(Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000"))))),
            ("C1|BOOL|1", "", Some(Cell::constant(Value::from_text("1")).with_unit("BOOL"))),
            ("A0||", "", None),
            ("R0||", "", None),
            ("not a kept cell", "", None),
        ] {
            assert_eq!(decode(value, formula), want, "{value}");
        }
    }

    #[test]
    fn the_name_of_a_kept_cell_names_it_back() {
        for addr in [CellAddr::direct("FillForegnd"), CellAddr::direct("HideText"), CellAddr::in_row("Character", None, RowKey::Ix(3), "Color")] {
            assert_eq!(kept_name(&addr).as_deref().and_then(kept_addr), Some(addr));
        }
    }

    #[test]
    fn a_row_past_2_to_the_53_has_a_hue_below_360_and_shows_as_hue_0_did() {
        // Kani's counterexample, row 2^63: the place in its round rounded up to the round's end, and the hue was 360 exactly.
        for n in [1usize << 53, 1 << 63, usize::MAX] {
            let hue = offered_hue(n);
            assert!((0.0..360.0).contains(&hue), "row {n}: {hue}");
        }
        assert_eq!(offered_hue(1 << 53), 0.0);
        // A hue of 360 is shown as hue 0, so the colours of such a row are what they were.
        assert_eq!(
            (hue_channels(360.0, 127.5, 63.75), hue_channels(360.0, 253.0, 0.0)),
            (hue_channels(0.0, 127.5, 63.75), hue_channels(0.0, 253.0, 0.0))
        );
        // The rows a table has keep their hues: 1 to 8 step 45 degrees, row 256 is the last of its round.
        assert_eq!((offered_hue(1), offered_hue(8), offered_hue(256)), (0.0, 315.0, 358.593_75));
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the colours Color by Value offers and shows (the owner's ruling of 12-11 on the generator: hues 45 degrees apart,
    //! then each round the middle of every gap):
    //!
    //! * `the_hues_step_by_45_degrees_and_then_by_halves_up_to_row_256` ([`offered_hue`]): for every row from 1 to [`MAX_ASSIGNMENTS`], the hue is exactly
    //!   45 degrees times its place for rows 1 to 8, and for row `8 * 2^k + x + 1` (round `k`, place `x` in it) exactly `45 * (2x + 1) / 2^(k + 1)`: row 9 is 22.5,
    //!   row 17 is 11.25 and row 33 is 5.625;
    //! * `no_two_rows_up_to_256_share_a_hue` ([`offered_hue`]): two different rows from 1 to [`MAX_ASSIGNMENTS`] have different hues;
    //! * `a_row_before_2_to_the_53_has_a_hue_from_0_up_to_360` and `every_row_has_a_hue_from_0_up_to_360` ([`offered_hue`]): the hue is at least 0 and below 360,
    //!   for every row below 2^53 and for every `usize` (from row 2^53 on, the place in a round no longer fits the 53 bits of an `f64` and rounds up
    //!   to the end of the round, so row 2^53 had the hue 360 exactly; it is now 0, which is shown as 360 was; the callers ask for rows 1 to 257);
    //! * `any_row_is_offered_without_a_panic` ([`offered`]): for every `usize`.
    //!
    //! Called: `offered_hue(usize) -> f64`, `offered(usize) -> (Rgb, Rgb)` and [`MAX_ASSIGNMENTS`].
    //!
    //! **Not proved here:** that a colour shown has its largest channel 253 and its smallest 0, and that the base of each row has channels of 191 or 192 and 63 or 64
    //! ([`shown`], [`offered`]). Both go through `hue_channels`, which takes the remainder of two `f64`s, and Kani 0.68 over-approximates a float remainder, so no law
    //! of its value can be proved. The unit tests walk every row of the generator. An exact binary64 model finds both laws true for every row from 1 to 256.
    //!
    //! **Proved, then taken out:** that [`shown`] never panics for any `r`, `g` and `b` and shows a grey as itself, with [`offered`] stubbed by any two colours: 245 s,
    //! and 222 s with `diacraft_color::Rgba::to_hsl` stubbed too (the lookup over 256 rows is the cost), both over the 200 s a harness is kept at (`cargo xtask kani`
    //! gives each 300 s at `-j 4`). By reading, every step of `shown` is total: `max`, `min`, `abs_diff`, a bounded `find`, `to_hsl` (divisions by numbers that
    //! are not 0 for a colour that is not grey), saturating casts and `clamp`.
    //!
    //! **Out of reach:** that [`theme_of_rgb`] reads `Theme(RGB(r, g, b))` back as its numbers: ` Theme(RGB(d, e, f)) ` with each letter in either case and three
    //! digits any ran past 600 s, and with the letters as written and only the digits any again past 600 s (symbolic bytes through `to_ascii_lowercase`, `split`,
    //! `trim` and `parse::<u8>`). By reading, every step is total (`trim`, `strip_prefix`, `strip_suffix`, `split`, `?`), and the unit test reads both forms back.
    //!
    //! **Out of reach:** that [`open_range_formula`] gives one of four formulas, the fourth from place 3 on. Over any `usize` place CBMC ran out of memory
    //! (20 GB), and over places 0 to 4 and the last `usize` as constants it ran past 600 s: `format!` is the cost. By reading, the match gives one of four texts and
    //! its last arm takes every place from 3 on; the unit test checks places 0 to 4.

    use super::{MAX_ASSIGNMENTS, offered, offered_hue};

    #[kani::proof]
    #[kani::unwind(64)]
    fn the_hues_step_by_45_degrees_and_then_by_halves_up_to_row_256() {
        let n: usize = kani::any();
        kani::assume((1..=MAX_ASSIGNMENTS).contains(&n));
        let at = n - 1;
        let want = if at < 8 {
            45.0 * at as f64
        } else {
            // Round `k` holds the rows from `8 * 2^k` to `16 * 2^k` (from 0); `x` is the place in it.
            let k = usize::BITS - 1 - at.leading_zeros() - 3;
            let x = at - (8 << k);
            (45 * (2 * x + 1)) as f64 / f64::from(2_u32 << k)
        };
        assert!(offered_hue(n) == want);
        assert!((offered_hue(9) == 22.5) & (offered_hue(17) == 11.25) & (offered_hue(33) == 5.625));
        kani::cover!(n == 8, "the last of the first eight");
        kani::cover!(n == 16, "the last of the second round");
        kani::cover!(n == MAX_ASSIGNMENTS, "the last row of a table");
    }

    #[kani::proof]
    #[kani::unwind(64)]
    fn no_two_rows_up_to_256_share_a_hue() {
        let (n, m): (usize, usize) = (kani::any(), kani::any());
        kani::assume((1 <= n) & (n < m) & (m <= MAX_ASSIGNMENTS));
        assert!(offered_hue(n) != offered_hue(m));
        kani::cover!((n == 1) & (m == 9), "the first two rounds");
    }

    #[kani::proof]
    #[kani::unwind(64)]
    fn a_row_before_2_to_the_53_has_a_hue_from_0_up_to_360() {
        let n: usize = kani::any();
        kani::assume(n < 1 << 53);
        let hue = offered_hue(n);
        assert!((hue >= 0.0) & (hue < 360.0));
        kani::cover!(n == (1 << 53) - 1, "the last row before 2^53");
        kani::cover!(n == 0, "row 0, which is row 1");
    }

    /// The hue is from 0 up to 360 for every `usize`.
    #[kani::proof]
    #[kani::unwind(64)]
    fn every_row_has_a_hue_from_0_up_to_360() {
        let n: usize = kani::any();
        let hue = offered_hue(n);
        assert!((hue >= 0.0) & (hue < 360.0));
    }

    #[kani::proof]
    #[kani::unwind(64)]
    fn any_row_is_offered_without_a_panic() {
        let n: usize = kani::any();
        let (base, seen) = offered(n);
        kani::cover!(n == usize::MAX, "the last usize");
        kani::cover!((base.0 > 0) & (seen.1 == 0), "some row");
    }
}
