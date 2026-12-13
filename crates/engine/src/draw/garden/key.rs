//! **The Planting Key** (design "The planting key"): a group that the rule builds, with no master, which holds one entry for each variety of its page and is built
//! again after an edit that changes a plant of the page.
//!
//! * **What it holds.** The group's first member is the frame, a white box with a line round it that covers the whole key (the `.odg` writer and reader take a group's box from its
//!   members). Then, for each variety of the page in the page's order, an entry [`ENTRY_IN`] high: the picture ([`art`], 0.45 inch) and one text box with the variety's name in bold in
//!   its tint and, under it, the spacing with "centers", the germination range with the sowing date, and the window. At most [`MAX_VARIETIES`] entries, then "and N more".
//!   A page with no plant says so.
//! * **Its words.** The months are English unless the group's `Language` Shape Data names one of the seven languages the calendars know, which also write the day first. All dates are
//!   `jiff` dates ([`Variety`]); the other words are English.
//! * **Its place.** The pin is the middle of the top edge, so a key that gains or loses a variety keeps its place and grows or shrinks downward. `LocPinY` is a number, written with
//!   the height, and not the formula `Height*1`: an `.odg` holds the frame of a group as numbers but for a centred pin, so the formula would be lost. The `ID` of the group is kept.
//!   While the key holds the same parts, each member keeps its `ID` and all that a file's reader kept with it, and only its words and its place are written anew; when the parts are
//!   others (a variety came, went, changed its place in the page's order or its picture), every member is new and takes an `ID` no shape was ever given, so that nothing kept for an
//!   old member is taken for a new one (the `.odg` writer then writes the group anew).
//! * **When it is built.** A drop builds it. After an edit, a page's keys are built again when the edit added, changed, removed or reordered a plant of the page, or changed the
//!   key's own `Language`, or added a key. A key that would say and show what it holds is left as it is, so an edit that moves a plant writes nothing in it.
//! * **Locked.** `LockRotate` on the group and `LockTextEdit` on the group and its text. The rule writes with `WriteOrigin::AutomationForce`.
//! * **Bounded.** At most [`MAX_KEYS_PER_PAGE`] keys of a page are built, and a key's pictures hold at most [`MAX_KEY_MEMBERS`] members and [`MAX_KEY_POINTS`] points: a variety past
//!   them shows the ring.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, MAX_SHAPES_PER_PAGE, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList,
    ShapeRef, ShapeType, Sheet, SheetRef, TextPart, Value,
};
use diacraft_units::{Measure, Unit};
use jiff::civil::Date;

use crate::draw::garden::art::{self, Area};
use crate::draw::garden::{MAX_VARIETIES, PLANT_PART, Variety, varieties_of};
use crate::draw::text_edit::kept_over;
use crate::draw::{Problem, Reader, checked, page_mut, page_stats, require_page, shape_mut, units_per_inch};
use crate::schedule::dates;
use crate::schedule::parts::{Writes, length};
use crate::session::Followed;
use crate::stencil::{Built, BuiltGroup, number_text};

/// The marker of the group (design, "Parts and the follow hooks").
pub const PART_WORD: &str = "planting-key";
/// The `User` row that marks a part.
const PART_ROW: &str = "DiaCraftPart";
/// The Shape Data row of the key that names the language of its months.
const LANGUAGE_ROW: &str = "Language";

/// The key's width, an entry's height and the line of "and N more", in paper inches.
const WIDTH_IN: f64 = 2.5;
const ENTRY_IN: f64 = 0.6;
const MORE_IN: f64 = 0.25;
/// The picture's side, and its middle from the key's left edge.
const PICTURE_IN: f64 = 0.45;
const PICTURE_AT_IN: f64 = 0.3;
/// The text box of an entry, from the key's left edge.
const TEXT_LEFT_IN: f64 = 0.6;
const TEXT_RIGHT_IN: f64 = 2.45;
/// The letters, in points on paper.
const NAME_PT: f64 = 8.0;
const BODY_PT: f64 = 7.0;
/// The most characters of a variety's name the key shows, so that it takes one line.
const MAX_NAME_SHOWN: usize = 28;
/// The most keys of one page that are built, and the most members and points of the pictures of one key.
const MAX_KEYS_PER_PAGE: usize = 16;
const MAX_KEY_MEMBERS: usize = 4_096;
const MAX_KEY_POINTS: usize = 200_000;
/// The widest spacing a variety may have, in inches (design, "Limits and hostile input").
const MAX_SPACING_IN: f64 = 1_200.0;

/// What a drop of the Planting Key tile places. **Declares it for the tile in `family_garden`.**
pub(crate) static PLANTING_KEY: BuiltGroup = BuiltGroup { id: PART_WORD, build };

// ------------------------------------------------------------------------------------------------------------------------------ the words

/// A number held to two decimals, with no trailing zeros (`0.##`).
fn two_places(n: f64) -> String {
    let text = format!("{n:.2}");
    let trimmed = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    trimmed.to_owned()
}

/// "6 in centers", in the unit of the variety's row, or that no spacing is set.
fn spacing_words(v: &Variety) -> String {
    let Some(inches) = v.spacing.filter(|s| s.is_finite() && *s > 0.0 && *s <= MAX_SPACING_IN) else { return "spacing not set".to_owned() };
    let unit = v.spacing_unit.filter(|u| u.measure() == Measure::Length && u.suffix().is_some()).unwrap_or(Unit::Inch);
    let suffix = unit.suffix().unwrap_or("IN").to_ascii_lowercase();
    format!("{} {suffix} centers", two_places(unit.from_internal(inches)))
}

/// A day and its month's short name, with the year when `year`: "May 8, 2027", and in the other languages "8 mai 2027".
fn short_day(lang: usize, day: Date, year: bool) -> String {
    let month = super::dates::month(lang, day);
    let day_first = lang != 0;
    match (day_first, year) {
        (false, false) => format!("{month} {}", day.day()),
        (false, true) => format!("{month} {}, {}", day.day(), day.year()),
        (true, false) => format!("{} {month}", day.day()),
        (true, true) => format!("{} {month} {}", day.day(), day.year()),
    }
}

/// The window: "May 8–11", "Apr 28–May 5", over a year "Dec 28, 2027–Jan 4, 2028", and one day on its own.
fn window_words(lang: usize, (from, to): (Date, Date)) -> String {
    if from == to {
        short_day(lang, from, false)
    } else if from.year() != to.year() {
        format!("{}–{}", short_day(lang, from, true), short_day(lang, to, true))
    } else if from.month() != to.month() {
        format!("{}–{}", short_day(lang, from, false), short_day(lang, to, false))
    } else if lang == 0 {
        format!("{}–{}", short_day(lang, from, false), to.day())
    } else {
        format!("{}–{}", from.day(), short_day(lang, to, false))
    }
}

/// The sowing date with the month's whole name and the year: "May 1, 2027", and in the other languages "1 mai 2027".
fn sown_words(lang: usize, day: Date) -> String {
    let month = dates::month_name(lang, day);
    if lang == 0 { format!("{month} {}, {}", day.day(), day.year()) } else { format!("{} {month} {}", day.day(), day.year()) }
}

/// The lines under a variety's name.
fn lines(v: &Variety, lang: usize) -> Vec<String> {
    // Both ends 0 is what a plant with no germination data holds, and not a window of no days.
    let days = v.germination.filter(|g| *g != (0, 0)).map(|(a, b)| match (a, b) {
        (1, 1) => "1 day".to_owned(),
        _ if a == b => format!("{a} days"),
        _ => format!("{a}–{b} days"),
    });
    let sown = v.sown.map_or_else(|| "sowing date not set".to_owned(), |d| format!("sown {}", sown_words(lang, d)));
    let mut out = vec![spacing_words(v), days.map_or_else(|| sown.clone(), |days| format!("{days} · {sown}"))];
    match v.germination {
        None => out.push("check the germination days".to_owned()),
        Some((0, 0)) => out.push("germination days not set".to_owned()),
        Some(_) => match (v.sown, v.window) {
            (Some(_), Some(window)) => out.push(format!("expected {}", window_words(lang, window))),
            (Some(_), None) => out.push("check the germination days".to_owned()),
            (None, _) => {}
        },
    }
    out
}

/// The variety's name as the key shows it: no line breaks or other control characters, at most [`MAX_NAME_SHOWN`] characters.
fn shown_name(name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c }).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        "(no name)".to_owned()
    } else if clean.chars().count() <= MAX_NAME_SHOWN {
        clean.to_owned()
    } else {
        let mut cut: String = clean.chars().take(MAX_NAME_SHOWN - 1).collect();
        cut.push('…');
        cut
    }
}

/// The letter of a ring: the first of the name that is no space or punctuation, in capitals.
fn first_letter(name: &str) -> String {
    name.chars().find(|c| c.is_alphanumeric()).map_or_else(|| "?".to_owned(), |c| c.to_uppercase().take(1).collect())
}

// ------------------------------------------------------------------------------------------------------------------------------ the content

/// One variety's entry.
struct Entry {
    name: String,
    tint: String,
    lines: Vec<String>,
    picture: Option<Vec<Area>>,
}

/// What a key shows.
struct Content {
    entries: Vec<Entry>,
    /// How many varieties past the list.
    more: usize,
    /// What a person should be told: a limit stopped the reading.
    notes: Vec<String>,
}

/// What the key of page `page` shows, in the months of `lang`.
fn compose(doc: &Document, page: u32, lang: usize) -> Content {
    let found = varieties_of(doc, page);
    let reader = Reader::new(doc);
    // The places of the page's top-level shapes by `ID`, for the first plants.
    let places: HashMap<u32, usize> = doc.page(page).map_or_else(HashMap::new, |p| p.shapes.iter().enumerate().map(|(i, s)| (s.id, i)).collect());
    let (mut members_left, mut points_left) = (MAX_KEY_MEMBERS, MAX_KEY_POINTS);
    let mut pictures_left_out = false;
    let entries: Vec<Entry> = found
        .list
        .iter()
        .take(MAX_VARIETIES)
        .map(|v| {
            let picture = places
                .get(&v.first_plant)
                .and_then(|i| u32::try_from(*i).ok())
                .and_then(|i| art::picture(&reader, &ShapeRef::top(Owner::Page(page), i)))
                .filter(|areas| {
                    let points: usize = areas.iter().map(Area::points).sum();
                    let fits = areas.len() <= members_left && points <= points_left;
                    if fits {
                        members_left -= areas.len();
                        points_left -= points;
                    } else {
                        pictures_left_out = true;
                    }
                    fits
                });
            let tint = format!("#{:02x}{:02x}{:02x}", v.tint[0], v.tint[1], v.tint[2]);
            Entry { name: shown_name(&v.name), tint, lines: lines(v, lang), picture }
        })
        .collect();
    let mut notes = Vec::new();
    if found.more > 0 {
        let all = entries.len().saturating_add(found.more);
        notes.push(format!("The Planting Key lists the first {} of {all} varieties.", entries.len()));
    }
    if found.cut {
        notes.push("The Planting Key read only part of the page's shapes.".to_owned());
    }
    if pictures_left_out {
        notes.push("Some pictures of the Planting Key are too large for it, and their entries show a letter.".to_owned());
    }
    Content { entries, more: found.more, notes }
}

impl Content {
    /// The height of the key, in paper inches.
    fn height(&self) -> f64 {
        let more = if self.more > 0 { MORE_IN } else { 0.0 };
        self.entries.len().max(1) as f64 * ENTRY_IN + more
    }

    /// The members of the key in its own frame, `k` drawing units to a paper inch, with the `ID`s `next` gives, on the layers of `layers`.
    fn members(&self, k: f64, next: &mut dyn FnMut() -> Result<u32, Problem>, layers: Option<&Cell>) -> Result<Vec<Arc<Shape>>, Problem> {
        let height = self.height();
        let (w, h) = (WIDTH_IN * k, height * k);
        let mut made: Vec<Shape> = vec![frame(next()?, (w, h))];
        let text_w = (TEXT_RIGHT_IN - TEXT_LEFT_IN) * k;
        let text_x = (TEXT_LEFT_IN + TEXT_RIGHT_IN) * 0.5 * k;
        let mut top = height;
        for entry in &self.entries {
            let middle = (top - ENTRY_IN * 0.5) * k;
            let picture_at = (PICTURE_AT_IN * k, middle);
            match &entry.picture {
                Some(areas) => {
                    for area in areas {
                        made.push(art::art_member(next()?, area, picture_at, PICTURE_IN * k));
                    }
                }
                None => made.push(art::ring_member(next()?, &entry.tint, &first_letter(&entry.name), picture_at, PICTURE_IN * k)),
            }
            made.push(entry_text(next()?, entry, (text_x, middle), (text_w, ENTRY_IN * k)));
            top -= ENTRY_IN;
        }
        if self.entries.is_empty() {
            made.push(note_text(next()?, "No plants on this page", (w * 0.5, h * 0.5), (w, h)));
        }
        if self.more > 0 {
            let middle = (MORE_IN * 0.5) * k;
            made.push(note_text(next()?, &format!("and {} more", self.more), (w * 0.5, middle), (w, MORE_IN * k)));
        }
        if let Some(cell) = layers {
            let addr = CellAddr::direct("LayerMember");
            for shape in &mut made {
                let written = Arc::make_mut(&mut shape.sheet).set_cell(&addr, cell.clone());
                written.map_err(|e| Problem::failed(format!("the key's layers could not be written: {e}")))?;
            }
        }
        Ok(made.into_iter().map(Arc::new).collect())
    }
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn plain(n: f64) -> Cell {
    constant(&number_text(n))
}

fn text_cell(text: &str) -> Cell {
    constant(text).with_unit("STR")
}

/// The white box with a line round it that covers the whole key.
fn frame(id: u32, size: (f64, f64)) -> Shape {
    let mut own = art::placed_cells((size.0 * 0.5, size.1 * 0.5), size);
    own.extend([
        ("FillPattern", plain(1.0)),
        ("FillForegnd", constant("#ffffff")),
        ("LinePattern", plain(1.0)),
        ("LineColor", constant("#404040")),
        ("LineWeight", art::points(0.75)),
    ]);
    art::shape(id, own, vec![art::rectangle(size, false, false)], None)
}

/// The cells of a text box of the key: no fill, no line, the words in the middle of its height, and locked against typing. It holds a rectangle that draws nothing, so that
/// the `.odg` writer has a box for other programs.
fn text_box(centre: (f64, f64), size: (f64, f64), align: f64) -> (Vec<(&'static str, Cell)>, Vec<Arc<Section>>) {
    let mut own = art::placed_cells(centre, size);
    own.extend([
        ("FillPattern", plain(0.0)),
        ("LinePattern", plain(0.0)),
        ("VerticalAlign", plain(1.0)),
        ("LeftMargin", length(0.02)),
        ("RightMargin", length(0.02)),
        ("TopMargin", length(0.0)),
        ("BottomMargin", length(0.0)),
        ("LockTextEdit", plain(1.0)),
    ]);
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(ix_row(0, vec![("HorzAlign", plain(align))]));
    (own, vec![art::rectangle(size, true, true), Arc::new(paragraph)])
}

fn ix_row(ix: u32, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { ix: Some(ix), cells: cells_of(cells.into_iter().map(|(n, c)| (CellName::new(n), c))), ..Row::default() })
}

/// The text of a variety's entry: its name in bold in its tint, and the lines under it.
fn entry_text(id: u32, entry: &Entry, centre: (f64, f64), size: (f64, f64)) -> Shape {
    let (cells, mut sections) = text_box(centre, size, 0.0);
    let mut character = Section::new("Character", None);
    character.append_row(ix_row(0, vec![("Size", art::points(NAME_PT)), ("Style", plain(1.0)), ("Color", constant(&entry.tint))]));
    character.append_row(ix_row(1, vec![("Size", art::points(BODY_PT)), ("Style", plain(0.0)), ("Color", constant("#000000"))]));
    sections.push(Arc::new(character));
    let parts = vec![
        TextPart::Cp(0),
        TextPart::Pp(0),
        TextPart::Chars(Arc::from(format!("{}\n", entry.name))),
        TextPart::Cp(1),
        TextPart::Chars(Arc::from(entry.lines.join("\n"))),
    ];
    art::shape(id, cells, sections, Some(parts))
}

/// A line of the key's own words ("and 6 more"), centred.
fn note_text(id: u32, words: &str, centre: (f64, f64), size: (f64, f64)) -> Shape {
    let (cells, mut sections) = text_box(centre, size, 1.0);
    let mut character = Section::new("Character", None);
    character.append_row(ix_row(0, vec![("Size", art::points(BODY_PT)), ("Style", plain(0.0)), ("Color", constant("#000000"))]));
    sections.push(Arc::new(character));
    art::shape(id, cells, sections, Some(vec![TextPart::Chars(Arc::from(words))]))
}

// ------------------------------------------------------------------------------------------------------------------------------ the drop

/// The sheet of a new key of `size` drawing units with the marker and the `Language` Shape Data, its top middle at `pin`.
fn group_sheet(pin: (f64, f64), (w, h): (f64, f64)) -> Sheet {
    let share = |formula: &str, n: f64| Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN");
    let cells: Vec<(&str, Cell)> = vec![
        ("PinX", length(pin.0)),
        ("PinY", length(pin.1)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", share("Width*0.5", w * 0.5)),
        ("LocPinY", length(h)),
        ("LockRotate", plain(1.0)),
        ("LockTextEdit", plain(1.0)),
        ("FillPattern", plain(0.0)),
        ("LinePattern", plain(0.0)),
        ("ShdwPattern", plain(0.0)),
    ];
    let mut user = Section::new("User", None);
    user.append_row(Arc::new(Row {
        name: Some(Arc::from(PART_ROW)),
        cells: cells_of([(CellName::new("Value"), text_cell(PART_WORD))]),
        ..Row::default()
    }));
    let names: Vec<&str> = dates::LANGUAGES.iter().map(|(name, ..)| *name).collect();
    let mut data = Section::new("Property", None);
    data.append_row(Arc::new(Row {
        name: Some(Arc::from(LANGUAGE_ROW)),
        cells: cells_of(
            [
                ("Label", text_cell("Language")),
                ("Type", plain(1.0)),
                ("Format", text_cell(&names.join(";"))),
                ("Value", text_cell(names.first().copied().unwrap_or("English"))),
            ]
            .into_iter()
            .map(|(n, c)| (CellName::new(n), c)),
        ),
        ..Row::default()
    }));
    Sheet {
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        sections: vec![Arc::new(user), Arc::new(data)],
        ..Sheet::default()
    }
}

/// Places a key of page `page` centred at (`x`, `y`) drawing units, `k` drawing units to a paper inch, every `ID` above `above` and every `ID` on the page.
fn build(doc: &mut Document, page: u32, (x, y): (f64, f64), k: f64, above: u32) -> Result<Built, Problem> {
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    require_page(doc, page)?;
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    let content = compose(doc, page, 0);
    let height = content.height();
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let id = highest.max(above).checked_add(1).ok_or_else(ids_ran_out)?;
    let mut last = id;
    let members = content.members(
        k,
        &mut || {
            last = last.checked_add(1).ok_or_else(ids_ran_out)?;
            Ok(last)
        },
        None,
    )?;
    if count.saturating_add(members.len()).saturating_add(1) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes, and the key would take it past that")));
    }
    let (w, h) = (WIDTH_IN * k, height * k);
    let name: Arc<str> = Arc::from(format!("Planting Key.{id}").as_str());
    let group = Shape {
        kind: ShapeType::Group,
        name: Some(Arc::clone(&name)),
        name_u: Some(name),
        sheet: Arc::new(group_sheet((x, y + h * 0.5), (w, h))),
        children: ShapeList::from_vec(members),
        ..Shape::new(id)
    };
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(group));
    Ok(Built { id, highest: last, width: WIDTH_IN, height })
}

fn ids_ran_out() -> Problem {
    Problem::failed("no shape ids are left on the page")
}

// ------------------------------------------------------------------------------------------------------------------------------ the follow

/// The word of the part a shape is (`User.DiaCraftPart`, its own or its master's), in lower case; `None` for a shape that is no part.
fn part_of(res: &Resolver<'_>, at: &ShapeRef) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(PART_ROW), "Value");
    let cell = res.resolve(&SheetRef::Shape(at.clone()), &addr)?.value.cell?;
    let text = cell.value.as_ref()?.text().trim();
    (!text.is_empty() && text.len() <= 40).then(|| text.to_ascii_lowercase())
}

/// Whether a shape is a Planting Key: the marker on its own sheet, as the drop writes it and a file keeps it.
fn is_key(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group
        && shape.sheet.section(&SectionKey::new("User", None)).is_some_and(|user| {
            user.row(&RowKey::name(PART_ROW))
                .and_then(|row| row.cells.get("Value"))
                .and_then(|cell| cell.value.as_ref())
                .is_some_and(|v| v.text().trim().eq_ignore_ascii_case(PART_WORD))
        })
}

/// The language the key's `Language` Shape Data names; English where it names none.
fn language_of(shape: &Shape) -> usize {
    let name = shape
        .sheet
        .section(&SectionKey::new("Property", None))
        .and_then(|data| data.row(&RowKey::name(LANGUAGE_ROW)))
        .and_then(|row| row.cells.get("Value"))
        .and_then(|cell| cell.value.as_ref())
        .map_or("", |v| v.text());
    dates::language(name)
}

/// A key the edit asks to be built again: its place on the page, and whether the edit added it, so that what a limit stopped is said though nothing is written.
struct Due {
    place: usize,
    added: bool,
}

/// The shapes of the chunks of `list` that `other` does not share, with their places in `list`, back to front. A page an edit changed shares the chunks the edit did not write, so
/// this reads what the edit wrote and no more.
fn written<'a>(list: &'a ShapeList, other: Option<&ShapeList>) -> Vec<(usize, &'a Arc<Shape>)> {
    let shared: HashSet<*const Vec<Arc<Shape>>> = other.map_or_else(HashSet::new, |o| o.chunk_arcs().iter().map(Arc::as_ptr).collect());
    let mut out = Vec::new();
    let mut first = 0_usize;
    for chunk in list.chunk_arcs() {
        if !shared.contains(&Arc::as_ptr(chunk)) {
            out.extend(chunk.iter().enumerate().map(|(i, shape)| (first.saturating_add(i), shape)));
        }
        first = first.saturating_add(chunk.len());
    }
    out
}

/// The keys of page `page` of `after` that the edit asks to be built again. It reads the shapes of the chunks the edit wrote, and the whole page only when a plant of them changed:
/// a drop on a page with no plant among those shapes reads no more of a large page than of a small one.
fn due(after: &Document, before: &Document, page: u32) -> Vec<Due> {
    let Some(now) = after.page(page) else { return Vec::new() };
    let was = before.page(page);
    if was.is_some_and(|w| now.shapes.is_same_list_as(&w.shapes)) {
        return Vec::new();
    }
    let old = was.map_or_else(Vec::new, |w| written(&w.shapes, Some(&now.shapes)));
    let new = written(&now.shapes, was.map(|w| &w.shapes));
    let old_by_id: HashMap<u32, (usize, &Arc<Shape>)> = old.iter().map(|(place, shape)| (shape.id, (*place, *shape))).collect();
    let new_ids: HashSet<u32> = new.iter().map(|(_, shape)| shape.id).collect();
    let (res_now, res_was) = (Resolver::new(after), Resolver::new(before));
    let at = |i: usize| u32::try_from(i).ok().map(|i| ShapeRef::top(Owner::Page(page), i));
    let plant = |res: &Resolver<'_>, i: usize| at(i).and_then(|at| part_of(res, &at)).as_deref() == Some(PLANT_PART);
    let mut plants_changed = false;
    // The keys the edit added, and those whose language it changed.
    let mut asked: Vec<Due> = Vec::new();
    for (i, shape) in &new {
        let held = old_by_id.get(&shape.id);
        if held.is_some_and(|(_, o)| Arc::ptr_eq(o, shape)) {
            continue;
        }
        // A shape the edit made or changed: a plant before or after, or a key that is new or reads another language.
        plants_changed |= plant(&res_now, *i) || held.is_some_and(|(place, _)| plant(&res_was, *place));
        if is_key(shape) && held.is_none_or(|(_, o)| !is_key(o) || language_of(o) != language_of(shape)) {
            asked.push(Due { place: *i, added: held.is_none() });
        }
    }
    // A plant the edit removed.
    plants_changed |= old.iter().filter(|(_, shape)| !new_ids.contains(&shape.id)).any(|(place, _)| plant(&res_was, *place));
    // Shapes the edit moved up or down the page's order: the first plant of a variety, and the order of the entries, may be another.
    let kept_now = new.iter().map(|(_, shape)| shape.id).filter(|id| old_by_id.contains_key(id));
    let kept_was = old.iter().map(|(_, shape)| shape.id).filter(|id| new_ids.contains(id));
    plants_changed |= !kept_now.eq(kept_was);
    if plants_changed {
        let added: HashSet<u32> = new.iter().map(|(_, s)| s.id).filter(|id| !old_by_id.contains_key(id)).collect();
        let keys = now.shapes.iter().enumerate().filter(|(_, s)| is_key(s));
        keys.map(|(i, s)| Due { place: i, added: added.contains(&s.id) }).collect()
    } else {
        asked
    }
}

/// The cells that place a member in the key: written anew onto a member the key keeps.
const PLACE: [&str; 6] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"];

/// Whether two cells say the same: the same formula of their own, and the same number to a millionth, or the same word whatever its letters' case. A format's reader gives a number
/// another unit's name and a colour capitals, which say nothing else.
fn same_cell(new: Option<&Cell>, old: Option<&Cell>) -> bool {
    let (Some(new), Some(old)) = (new, old) else { return new.is_none() && old.is_none() };
    let formula = |cell: &Cell| match &cell.formula {
        FormulaSlot::Local(f) => Some(Arc::clone(&f.source)),
        _ => None,
    };
    if formula(new) != formula(old) {
        return false;
    }
    match (new.value.as_ref(), old.value.as_ref()) {
        (Some(a), Some(b)) => match (a.number(), b.number()) {
            (Some(x), Some(y)) => (x - y).abs() <= 1e-6 * x.abs().max(1.0),
            _ => a.text().eq_ignore_ascii_case(b.text()),
        },
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// Whether `old` holds the section `new`: its flags, as many rows, and in each row what the new one writes.
fn same_section(new: &Section, old: &Sheet) -> bool {
    let Some(had) = old.sections.iter().find(|s| s.name == new.name && s.ix == new.ix) else { return false };
    new.cells.iter().all(|(name, cell)| same_cell(Some(cell), had.cells.get(name.as_str())))
        && new.rows.iter().count() == had.rows.iter().count()
        && new
            .rows
            .iter()
            .zip(had.rows.iter())
            .all(|(a, b)| a.row_type == b.row_type && a.cells.iter().all(|(name, cell)| same_cell(Some(cell), b.cells.get(name.as_str()))))
}

/// Whether `old` is the part `new` is: the same geometry and the same look, whatever its words and its place say. Cells `old` holds beside them (a reader's defaults) say nothing here.
fn same_part(old: &Shape, new: &Shape) -> bool {
    let outlines = |shape: &Shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    old.kind == new.kind
        && old.children.is_empty()
        && new.children.is_empty()
        && outlines(old) == outlines(new)
        && new.sheet.cells.iter().all(|(name, cell)| PLACE.contains(&name.as_str()) || same_cell(Some(cell), old.sheet.cells.get(name.as_str())))
        && new.sheet.sections.iter().all(|section| same_section(section, &old.sheet))
}

/// The words of a member as runs: each with its `Character` and `Paragraph` row, so that the markers a reader adds or drops at the start say nothing.
fn words(shape: &Shape) -> Vec<(u32, u32, String)> {
    let (mut character, mut paragraph) = (0, 0);
    let mut out: Vec<(u32, u32, String)> = Vec::new();
    for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match part {
            TextPart::Cp(ix) => character = *ix,
            TextPart::Pp(ix) => paragraph = *ix,
            TextPart::Chars(chars) if !chars.is_empty() => match out.last_mut() {
                Some(run) if run.0 == character && run.1 == paragraph => run.2.push_str(chars),
                _ => out.push((character, paragraph, chars.to_string())),
            },
            _ => {}
        }
    }
    out
}

/// The member `old` with the words and the place of `new`: the very member where neither is another.
fn written_onto(old: &Arc<Shape>, new: &Shape) -> Result<Arc<Shape>, Problem> {
    let moved = PLACE.iter().any(|name| !same_cell(new.sheet.cell(name), old.sheet.cell(name)));
    let retyped = words(old) != words(new);
    if !moved && !retyped {
        return Ok(Arc::clone(old));
    }
    let mut shape = (**old).clone();
    if moved {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for name in PLACE {
            if let Some(cell) = new.sheet.cell(name) {
                sheet
                    .set_cell(&CellAddr::direct(name), cell.clone())
                    .map_err(|e| Problem::failed(format!("the key's place could not be written: {e}")))?;
            }
        }
    }
    if retyped {
        let ext = old.text.as_ref().map(|text| text.ext.clone()).unwrap_or_default();
        let parts = new.text.as_ref().map(|text| text.parts.clone()).unwrap_or_default();
        shape.text = kept_over(parts, ext, || false);
    }
    Ok(Arc::new(shape))
}

/// The members the key holds with what `made` says anew written onto them, when they are the same parts: as many, each the part at its place. `None` when they are others.
fn updated(held: &ShapeList, made: &[Arc<Shape>]) -> Result<Option<Vec<Arc<Shape>>>, Problem> {
    if held.len() != made.len() || !held.iter().zip(made).all(|(old, new)| same_part(old, new)) {
        return Ok(None);
    }
    held.iter().zip(made).map(|(old, new)| written_onto(old, new)).collect::<Result<Vec<_>, _>>().map(Some)
}

/// Builds the key `asked` of page `page` again, if what it shows has changed.
fn rebuild(doc: &mut Document, page: u32, asked: &Due, floor: u32) -> Result<Followed, Problem> {
    let place = asked.place;
    let Some(key) = doc.page(page).and_then(|p| p.shapes.get(place)).cloned() else { return Ok(Followed::default()) };
    let k = units_per_inch(doc, page);
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    let content = compose(doc, page, language_of(&key));
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    // Members that are other parts than the ones the key holds take `ID`s no shape of the page was given.
    let start = highest.max(floor);
    let mut last = start;
    let layers = key.children.iter().next().and_then(|frame| frame.sheet.cell("LayerMember"));
    let made = content.members(
        k,
        &mut || {
            last = last.checked_add(1).ok_or_else(ids_ran_out)?;
            Ok(last)
        },
        layers,
    )?;
    let (members, last) = match updated(&key.children, &made)? {
        Some(kept) => (kept, start),
        None => (made, last),
    };
    let (width, height) = (WIDTH_IN * k, content.height() * k);
    let same_members = members.len() == key.children.len() && members.iter().zip(key.children.iter()).all(|(a, b)| Arc::ptr_eq(a, b));
    let held = |name: &str| key.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
    let sized = |name: &str, want: f64| held(name).is_some_and(|n| (n - want).abs() < 1e-9);
    if same_members && sized("Width", width) && sized("Height", height) {
        let notes = if asked.added { content.notes } else { Vec::new() };
        return Ok(Followed { notes, ..Followed::default() });
    }
    if count.saturating_add(members.len()).saturating_sub(key.children.len()) > MAX_SHAPES_PER_PAGE {
        let left = "The Planting Key was left as it was: the page holds too many shapes.".to_owned();
        return Ok(Followed { notes: vec![left], ..Followed::default() });
    }
    let id = key.id;
    let index = u32::try_from(place).map_err(|_| Problem::failed("the page holds too many shapes"))?;
    let group = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("the key went away"))?;
    group.edit_members(|list| *list = ShapeList::from_vec(members));
    let mut writes = Writes::default();
    if !sized("Width", width) {
        writes.direct(id, "Width", length(width));
    }
    if !sized("Height", height) {
        // The key keeps its top edge, and its pin is there: a person may have resized it, which leaves the pin where it was on the box.
        if let (Some(pin), Some(loc), Some(was)) = (held("PinY"), held("LocPinY"), held("Height")) {
            let top = pin - loc + was;
            if top.is_finite() && (top - pin).abs() > 1e-9 {
                writes.direct(id, "PinY", length(top));
            }
        }
        writes.direct(id, "Height", length(height));
        writes.direct(id, "LocPinY", length(height));
    }
    writes.commit(doc, page)?;
    let ids = if last > start { vec![(page, last)] } else { Vec::new() };
    Ok(Followed { notes: content.notes, ids, ..Followed::default() })
}

/// Builds the key of each page where the edit changed a plant again. Called after the garden's other rules, by `draw::garden::follow`.
pub(crate) fn follow(after: &mut Document, before: &Document, floor: &dyn Fn(u32) -> u32) -> Result<Followed, Problem> {
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    let mut out = Followed::default();
    for page in pages {
        let mut keys = due(after, before, page);
        if keys.len() > MAX_KEYS_PER_PAGE {
            keys.truncate(MAX_KEYS_PER_PAGE);
            out.notes.push(format!("Only the first {MAX_KEYS_PER_PAGE} Planting Keys of a page are kept up to date."));
        }
        for asked in keys {
            // A key built before this one on the page may have given `ID`s above the session's floor.
            let given = out.ids.iter().filter(|(p, _)| *p == page).map(|(_, id)| *id).max().unwrap_or(0);
            out = out.and(rebuild(after, page, &asked, floor(page).max(given))?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn the_windows_of_the_design() {
        let w = |lang, from, to| window_words(lang, (from, to));
        assert_eq!(w(0, date(2027, 5, 8), date(2027, 5, 11)), "May 8–11");
        assert_eq!(w(0, date(2027, 5, 11), date(2027, 5, 14)), "May 11–14");
        assert_eq!(w(0, date(2027, 4, 28), date(2027, 5, 5)), "Apr 28–May 5");
        assert_eq!(w(0, date(2027, 12, 28), date(2028, 1, 4)), "Dec 28, 2027–Jan 4, 2028");
        assert_eq!(w(0, date(2027, 5, 8), date(2027, 5, 8)), "May 8");
        assert_eq!(w(3, date(2027, 5, 8), date(2027, 5, 11)), "8–11 mai");
        assert_eq!(w(3, date(2027, 12, 28), date(2028, 1, 4)), "28 déc 2027–4 jan 2028");
        assert_eq!(sown_words(0, date(2027, 5, 1)), "May 1, 2027");
        assert_eq!(sown_words(1, date(2027, 3, 1)), "1 März 2027");
    }

    #[test]
    fn a_name_is_one_line_of_a_bounded_length() {
        assert_eq!(shown_name("  "), "(no name)");
        assert_eq!(shown_name("a\nb\u{2028}c"), "a b c");
        let long = shown_name(&"x".repeat(5_000));
        assert_eq!(long.chars().count(), MAX_NAME_SHOWN);
        assert!(long.ends_with('…'));
        assert_eq!(first_letter("  'parsley'"), "P");
        assert_eq!(first_letter(""), "?");
    }

    #[test]
    fn two_places_drop_the_zeros() {
        assert_eq!(two_places(6.0), "6");
        assert_eq!(two_places(15.0000001), "15");
        assert_eq!(two_places(0.25), "0.25");
        assert_eq!(two_places(100.0), "100");
    }
}
