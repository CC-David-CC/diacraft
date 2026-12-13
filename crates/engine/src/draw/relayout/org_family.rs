//! Changing the family of an org chart, and the kind of a position (and the owner's ruling of 2026-11-29 on Q9): **`orgchart.change_family`** and
//! **`orgchart.change_type`**, each one undo step. The rules are ours and `docs/editing-commands.md` ("The org chart families") lists them.
//!
//! * A change of family moves every position of the page to the master **of the same kind** of the chosen family (`Change Shape`'s swap, `change.rs`: the shape keeps its `ID`,
//!   its own cells, its Shape Data, its text, its picture and the glue of its reporting lines; an automatic name is given again, and the formulas that named the position by its old
//!   one name the new one) and takes the new master's size (the families' sizes differ) round its pin, so every
//!   position keeps its centre (a card whose local pin is not in its middle has its pin moved to keep it): the reference's "Apply Style" step (census). The layout that follows, when Change Style's Apply Automatic Layouts to Shape Styles is
//!   checked, is a step of its own, "Layout" ([`lay_out_again`], run by the command). The kind is the position's marker (`User.DiaCraftOrgPosition`), which the swap keeps: a family that has no master of that kind
//!   (Compact has no Position) takes its Staff card, and the marker brings the kind back on the next change. **The change writes the page's family row** in the same
//!   undo step; on a page with no position it writes the row alone, so the next drop takes the family.
//! * **A style applies on top of any family**: a page that wears one of the twelve styles has it taken off before the swap and put on again after it, so the new family's
//!   cards wear the same style. The twelve styles and the eleven families are two choices: neither is mapped to the other.
//! * The words a position shows are its fields: the title on the group, the name on the `name` member. Where the group's text is fields alone,
//!   or still its old master's, the new family's text replaces it (Compact shows the title over the name), and the new `name` member shows its own field; words a person typed over the group's fields stay as
//!   they are; **a name typed on the name is the position's `Name` data, and a title typed on the title its `Title` data** (
//!   `org_group::words_to_data`), which the new family shows, a Compact card's lines included.
//! * Owner ruling 2026-11-30, Q38-B (b). **The chart's family** is the page's user row `User.DiaCraftOrgFamily` (a family's id, read to
//!   [`MAX_FAMILY_CHARS`] characters; a value that is no family's id is no choice), else the family all the page's positions of the ten families share, else Outline
//!   ([`chart_family`]). **A drop** of a position master of the ten families is a drop of the master of the same kind in the chart's family, its Staff card where the family has
//!   none of that kind ([`drop_master`]): the shape is new, so nothing is carried. A Compact master, and every other master, drops as itself. Paste, duplicate and Change
//!   Position Type keep the family a position has (provisional).
//! * A change of kind (the seven items of Change Position Type) moves the positions to the master of that kind **in their own family**, writes the marker, takes the master's size and
//!   lays the chart out again. A position already of that kind is unchanged (no undo step).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Text, TextPart, Value};

use super::org::{self, ChartRequest, Position};
use super::org_group::{Role, data_words};
use super::{org_group, org_picture, org_style};
use crate::draw::change::{Replacement, change_shapes_keeping_ids};
use crate::draw::change_ids::{Move, follow_names};
use crate::draw::{Problem, Reader, shape_mut, write_cells, write_length};
use crate::stencil::hooks::{self, Kind, Look};
use crate::stencil::orgchart::MARKER_ROW;
use crate::stencil::{self, MasterSpec};

/// What a change of family or of kind did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    /// The positions of the page, and those whose master changed.
    pub positions: usize,
    pub changed: usize,
    /// Positions whose family has no master of their kind and took the family's Staff card.
    pub stood_in: usize,
    /// The style put on again over the new family, if the page wore one.
    pub style: Option<String>,
    /// Pictures kept on a frame of no size (the Vacancy's) and drawn nowhere, and pictures not kept because the new master has no frame (Compact).
    pub pictures_held: usize,
    pub pictures_dropped: usize,
    /// Whether the page's family row changed.
    pub chose: bool,
    /// The highest `ID` the swaps gave a shape (a member a new master made): the caller notes it as given (`Session::note_id`). `0` when no master changed.
    pub highest_id: u32,
}

// ---- the family of a chart ---------------------------------------------------------------------------------------------------------------------------------

/// The page's user row that holds the family chosen for its chart: the family's id ([`Look::word`]).
pub const FAMILY_ROW: &str = "DiaCraftOrgFamily";

/// The most characters the row is read to: a longer value is no choice (the limits).
pub const MAX_FAMILY_CHARS: usize = 32;

fn family_addr() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(FAMILY_ROW), "Value")
}

/// The text the page's own row holds, when it holds one of at most [`MAX_FAMILY_CHARS`] characters.
fn row_text(doc: &Document, page: u32) -> Option<&str> {
    let Lookup::Found(cell) = doc.page(page)?.sheet.lookup(&family_addr()) else { return None };
    let text = cell.value.as_ref()?.text();
    text.chars().nth(MAX_FAMILY_CHARS).is_none().then_some(text.trim())
}

/// The family page `page` chose: its row, when the row names one of the eleven families (blanks around the id and the case of its letters aside); `None` for no row, a
/// longer value or one that names no family.
pub(crate) fn chosen_family(doc: &Document, page: u32) -> Option<Look> {
    let word = row_text(doc, page)?;
    Look::ALL.into_iter().find(|look| look.word().eq_ignore_ascii_case(word))
}

/// The family of the built-in master the document's master `master` copies, when it is one of the ten families' (Compact's is not).
fn ten_family_of_master(doc: &Document, master: u32) -> Option<Look> {
    doc.master(master)
        .and_then(|own| stencil::builtin_of_master(own))
        .and_then(hooks::family_of)
        .map(|(look, _)| look)
        .filter(|look| *look != Look::Compact)
}

/// The family every position of the ten families among `positions` is of; Outline, the reference's default, when there is none or more than one. Each
/// master is looked up once.
fn shared_family(doc: &Document, positions: &[Position]) -> Look {
    let mut of_master: HashMap<u32, Option<Look>> = HashMap::new();
    let mut found: Option<Look> = None;
    for position in positions {
        let Some(master) = doc.shape(&position.at).and_then(|shape| shape.master) else { continue };
        let Some(look) = *of_master.entry(master).or_insert_with(|| ten_family_of_master(doc, master)) else { continue };
        match found {
            None => found = Some(look),
            Some(other) if other != look => return Look::Outline,
            Some(_) => {}
        }
    }
    found.unwrap_or(Look::Outline)
}

/// The family of the chart on `page`, whose positions are `positions` ([`org::positions`]): the page's choice ([`chosen_family`]), else the family all its
/// positions of the ten families share, else Outline.
pub(crate) fn chart_family(doc: &Document, page: u32, positions: &[Position]) -> Look {
    chosen_family(doc, page).unwrap_or_else(|| shared_family(doc, positions))
}

/// The family of the chart on `page` ([`chart_family`]) and whether the page holds a choice: what `orgchart.info` says.
pub(crate) fn family_of_chart(doc: &Document, page: u32, positions: &[Position]) -> (Look, bool) {
    match chosen_family(doc, page) {
        Some(look) => (look, true),
        None => (shared_family(doc, positions), false),
    }
}

/// Writes `look` as the page's choice, unless the row holds it already. → whether it changed.
fn choose(doc: &mut Document, page: u32, look: Look) -> Result<bool, Problem> {
    if row_text(doc, page) == Some(look.word()) {
        return Ok(false);
    }
    let cell = Cell::constant(Value::from_text(look.word())).with_unit("STR");
    write_cells(doc, vec![(SheetRef::Page(page), family_addr(), CellEdit::Cell(cell))])?;
    Ok(true)
}

/// The master of the same kind as `spec` in the family `look`, when `spec` is a position master of the ten families of another family: its Staff card where `look` has none of
/// that kind. `None` for any other master (Compact's, and every master that is no position) and for one already of `look`.
pub(crate) fn in_family(spec: &MasterSpec, look: Look) -> Option<&'static MasterSpec> {
    let (own, kind) = hooks::family_of(spec).filter(|(own, kind)| *own != Look::Compact && kind.is_position())?;
    if own == look {
        return None;
    }
    target(look, kind).map(|(found, _)| found)
}

/// What a drop of a master on a page is to make.
pub(crate) struct Dropping {
    /// The master to drop.
    pub spec: &'static MasterSpec,
    /// The chart's family, when the master dropped is not the one asked for.
    pub family: Option<Look>,
    /// The page's positions, when the rule read them (the page holds no choice): the drop's link reads them from here rather than walking the page again.
    pub positions: Option<Vec<Position>>,
}

/// The master a drop of `spec` on `page` makes. A position master of the ten families is dropped as the master of the same kind in the chart's family
/// ([`chart_family`], [`in_family`]); any other master as itself, with nothing read. The page's positions are read only when it holds no choice; a page past what the chart reads
/// keeps the master asked for, and its drop says why as it always has (`org::on_drop`).
pub(crate) fn drop_master(doc: &Document, page: u32, spec: &'static MasterSpec) -> Dropping {
    let (found, positions) = family_rule(doc, page, spec);
    match found {
        Some((found, look)) => Dropping { spec: found, family: Some(look), positions },
        None => Dropping { spec, family: None, positions },
    }
}

/// [`drop_master`] for a caller that needs only the master a drop makes (the preview of a drop, `snap::drop_preview`): the chart family's master when the rule changes it.
pub(crate) fn dropped_as(doc: &Document, page: u32, spec: &MasterSpec) -> Option<&'static MasterSpec> {
    family_rule(doc, page, spec).0.map(|(found, _)| found)
}

/// The rule of [`drop_master`]: the master and the family a drop of `spec` takes when they are not `spec`'s, and the page's positions when they were read.
fn family_rule(doc: &Document, page: u32, spec: &MasterSpec) -> (Option<(&'static MasterSpec, Look)>, Option<Vec<Position>>) {
    if !hooks::family_of(spec).is_some_and(|(own, kind)| own != Look::Compact && kind.is_position()) {
        return (None, None);
    }
    let (look, positions) = match chosen_family(doc, page) {
        Some(look) => (look, None),
        None => match org::positions(doc, page) {
            Ok(positions) => (shared_family(doc, &positions), Some(positions)),
            Err(_) => return (None, None),
        },
    };
    (in_family(spec, look).map(|found| (found, look)), positions)
}

/// The family and the kind of the master the shape `id` of `page` is an instance of, if it is one of the eleven families'.
fn master_family(doc: &Document, page: u32, id: u32) -> Option<(Look, Kind)> {
    hooks::family_of(stencil::builtin_of_shape(doc, page, id)?)
}

/// The master of `kind` in `look`, or the family's Staff card where it has none.
fn target(look: Look, kind: Kind) -> Option<(&'static MasterSpec, bool)> {
    hooks::master_of(look, kind).map(|m| (m, false)).or_else(|| hooks::master_of(look, Kind::Staff).map(|m| (m, true)))
}

fn marker() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(MARKER_ROW), "Value")
}

/// Whether a text is fields alone: no characters but line breaks between its fields and its format marks (words a person typed are characters of their own).
fn fields_only(text: &Text) -> bool {
    text.parts.iter().all(|part| match part {
        TextPart::Chars(chars) => chars.chars().all(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')),
        _ => true,
    })
}

/// Whether two texts are the same sequence of runs and fields (the words a field shows apart).
fn same_form(a: &Text, b: &Text) -> bool {
    a.parts.len() == b.parts.len()
        && a.parts.iter().zip(&b.parts).all(|(x, y)| match (x, y) {
            (TextPart::Fld { ix: i, .. }, TextPart::Fld { ix: j, .. }) => i == j,
            _ => x == y,
        })
}

/// The plain characters of a text.
fn chars_of(text: &Text) -> String {
    text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// The `name` or `title` member (by `role`) of the position `at`, found by `org_group::parts` at any depth it reads.
fn member_of(doc: &Document, at: &ShapeRef, role: Role) -> Option<org_group::Member> {
    let parts = org_group::parts(doc, at);
    match role {
        Role::Name => parts.name().cloned(),
        Role::Title => parts.title().cloned(),
    }
}

/// The word `role` a person typed on its member of the position `at` that its data does not hold: the member's own text when that holds characters other than the position's data for the
/// word (a Compact card's line, written from that data, is no typing). After [`org_group::words_to_data`] that is a word the data could not take only. `None` where the member shows its
/// field, or the position has no such member.
fn typed_word(doc: &Document, at: &ShapeRef, role: Role) -> Option<Text> {
    let member = member_of(doc, at, role)?;
    let text = doc.shape(&member.at)?.text.as_deref()?.clone();
    if fields_only(&text) {
        return None;
    }
    (chars_of(&text) != data_words(doc, at, role)).then_some(text)
}

/// Writes `text` on the member of the position `at` that holds the word `role`, where it has one: a word typed that the position's data could not take
/// ([`org_group::words_to_data`]: a position with no such row) goes onto the new member, a Compact card's line included, which `compact_words` has written from the data.
fn put_typed_word(doc: &mut Document, page: u32, at: &ShapeRef, role: Role, text: Text) -> Result<(), Problem> {
    let Some(member) = member_of(doc, at, role) else { return Ok(()) };
    let shape = shape_mut(doc, page, &member.at.path).ok_or_else(|| Problem::failed("a member of the position went away"))?;
    shape.text = Some(Arc::new(text));
    Ok(())
}

/// Where the position `position` is now: its own place in the page's list, which a swap in place keeps, else found by its `ID`. The page's positions are not read again for each
/// card of a chart.
fn place_of(doc: &Document, page: u32, position: &Position) -> Result<ShapeRef, Problem> {
    if doc.shape(&position.at).is_some_and(|shape| shape.id == position.id) {
        return Ok(position.at.clone());
    }
    doc.find_shape(Owner::Page(page), position.id).ok_or_else(|| Problem::failed("the position went away"))
}

/// The swap of the positions `moves` of a page (each to its master), keeping their size the new master's and their text the new family's where it was the old one's. The members
/// a new master makes take `ID`s above `above` (`Session::id_floor`) and above one another's; the highest is left in `moved`.
fn swap(doc: &mut Document, page: u32, moves: &[(Position, &'static MasterSpec)], moved: &mut Moved, above: u32) -> Result<usize, Problem> {
    let before = doc.clone();
    let mut changed = 0;
    let mut floor = above;
    let mut touched = Vec::with_capacity(moves.len());
    // Where each card's middle stood before its size went to the new master's (each keeps its centre).
    let mut centres = Vec::with_capacity(moves.len());
    // Each position swapped, with the name a formula reached it by before: the swap gives an automatic name again.
    let mut named = Vec::with_capacity(moves.len());
    for (position, spec) in moves {
        // A position already wearing the target master needs no swap, and its picture must not come off for one that changes nothing (a change to the family it has keeps it).
        let units = stencil::Units::of_page(doc, page);
        let master = stencil::ensure_master_in(doc, spec, units)?;
        if doc.shape(&position.at).and_then(|shape| shape.master) == Some(master) {
            continue;
        }
        let old_text = old_master_text(doc, page, position.id);
        // A name or title that stands apart from the position's data (typed on a card whose file did not keep the two as one) is its data first, so that every
        // family shows it.
        org_group::words_to_data(doc, page, &position.at);
        let typed = [Role::Name, Role::Title].map(|role| typed_word(doc, &position.at, role));
        let was_named = doc.shape(&position.at).and_then(|shape| shape.name_u.clone().or_else(|| shape.name.clone()));
        // The picture comes off the old frame (or the single shape) before the swap remakes the members, and goes onto the new frame after it.
        let taken = org_group::take_picture(doc, page, &position.at)?;
        let done = change_shapes_keeping_ids(doc, page, &[position.id], &Replacement::Builtin(spec), floor)?;
        floor = floor.max(done.highest_id);
        moved.highest_id = moved.highest_id.max(done.highest_id);
        if let Some(skipped) = done.skipped.first() {
            return Err(Problem::failed(format!("position {} could not change: {}", position.id, skipped.why)));
        }
        if done.changed.is_empty() {
            continue;
        }
        changed += 1;
        touched.push(position.id);
        let at = place_of(doc, page, position)?;
        centres.push((position.id, at.clone(), centre_of(doc, &at)));
        named.push(Move { at: at.clone(), was: position.id, now: position.id, name: was_named });
        // The new family's size: the swap kept the old one as cells of the shape's own.
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the position went away"))?;
        {
            let mut counted = shape.counted_sheet();
            for name in ["Width", "Height"] {
                counted.remove_cell(&CellAddr::direct(name));
            }
        }
        // The new family's fields on the group (the title, or the Staff's name), where its words were the old master's (Compact's hidden word too) or fields alone; the
        // `name` member, made again from the new master, shows its own field.
        if shape.text.as_deref().is_none_or(|now| fields_only(now) || old_text.as_ref().is_some_and(|old| same_form(old, now)))
            && let Some((text, _)) = hooks::dressing(spec)
        {
            shape.text = Some(Arc::new(text));
        }
        // A Compact card's lines are its members' words, written from the position's data; a name or title a person typed that the data could not take goes onto the new member.
        compact_words(doc, page, &at)?;
        for (role, text) in [Role::Name, Role::Title].into_iter().zip(typed) {
            if let Some(text) = text {
                put_typed_word(doc, page, &at, role, text)?;
            }
        }
        if let Some(picture) = &taken {
            match org_group::carry_picture(doc, page, picture, &at)? {
                org_group::Carry::Placed => {}
                org_group::Carry::Held => moved.pictures_held += 1,
                org_group::Carry::Dropped => moved.pictures_dropped += 1,
            }
        }
    }
    // The formulas that named a position by its old name name the new one, before the recalculation.
    follow_names(doc, page, &named)?;
    crate::draw::settle::settle(doc, &before, page, &touched, &[])?;
    recentre(doc, page, &centres)?;
    crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
    Ok(changed)
}

/// The middle of the box of the shape at `at`, in the frame of its parent.
fn centre_of(doc: &Document, at: &ShapeRef) -> (f64, f64) {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    reader.pose(&sheet).up((reader.number(&sheet, "Width") / 2.0, reader.number(&sheet, "Height") / 2.0))
}

/// A card whose local pin is not in the middle of its box has its middle put back where it was (`centres`, taken before the new master's size), once that size is
/// worked out: its `PinX` and `PinY` move, where they are values of its own. A card whose pin is in its middle does not move.
fn recentre(doc: &mut Document, page: u32, centres: &[(u32, ShapeRef, (f64, f64))]) -> Result<(), Problem> {
    let sized = doc.clone();
    let mut moved = Vec::new();
    for (id, at, was) in centres {
        let now = centre_of(doc, at);
        let (dx, dy) = (was.0 - now.0, was.1 - now.1);
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the position went away"))?;
        let own = ["PinX", "PinY"].iter().all(|name| shape.sheet.cell(name).is_some_and(|cell| !cell.owns_formula()));
        if !own || (dx.abs() <= SAME_PLACE && dy.abs() <= SAME_PLACE) || !dx.is_finite() || !dy.is_finite() {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        let reader = Reader::new(doc);
        let (x, y) = (reader.number(&sheet, "PinX") + dx, reader.number(&sheet, "PinY") + dy);
        write_length(doc, &sheet, "PinX", x)?;
        write_length(doc, &sheet, "PinY", y)?;
        moved.push(*id);
    }
    if moved.is_empty() {
        return Ok(());
    }
    crate::draw::settle::settle(doc, &sized, page, &moved, &[])
}

/// Two places this close, in drawing units, are one.
const SAME_PLACE: f64 = 1.0e-9;

/// The most characters a Compact card's line is written with.
pub(super) const MAX_LINE_CHARS: usize = 512;

/// Writes a Compact card's `name` and `title` members' words from the position's Name and Title: what a change into Compact keeps of the person. The title, where the data has
/// none, is the kind the marker names. A line longer than [`MAX_LINE_CHARS`] is refused in words. Nothing for a position with no such members.
fn compact_words(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let parts = org_group::parts(doc, at);
    let (Some(name), Some(title)) = (parts.name().cloned(), parts.title().cloned()) else { return Ok(()) };
    let lines = [(name, data_words(doc, at, Role::Name)), (title, data_words(doc, at, Role::Title))];
    for (member, words) in lines {
        if words.chars().count() > MAX_LINE_CHARS {
            return Err(Problem::bad(format!(
                "a line of position {} is longer than the {MAX_LINE_CHARS} characters a Compact card holds",
                member.id
            )));
        }
        let shape = shape_mut(doc, page, &member.at.path).ok_or_else(|| Problem::failed("a member of the position went away"))?;
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words.as_str()))], ..Text::default() }));
    }
    Ok(())
}

/// The text a shape's master gives a shape dropped from it: what `hooks::dressing` made for it.
fn old_master_text(doc: &Document, page: u32, id: u32) -> Option<Text> {
    hooks::dressing(stencil::builtin_of_shape(doc, page, id)?).map(|(text, _)| text)
}

/// Lays the chart of the page out again when it has links between its positions (`orgchart.relayout`'s layout). → whether it moved a position.
pub(crate) fn lay_out_again(doc: &mut Document, page: u32) -> Result<bool, Problem> {
    if org::chart(doc, page)?.links.is_empty() {
        return Ok(false);
    }
    Ok(org::lay_out(doc, page, &ChartRequest::default())?.changed)
}

/// Every position of `page` to the family `look`, each keeping its centre, and a style put on again over it: the "Apply Style"
/// step. The chart is not laid out here: the layout is a step of its own ([`lay_out_again`]). `above` is the floor of the new `ID`s (`Session::id_floor`).
pub(crate) fn change_family(doc: &mut Document, page: u32, look: Look, into_odg: bool, above: u32) -> Result<Moved, Problem> {
    let positions = org::positions(doc, page)?;
    // The page's choice, in the same undo step; on a page with no position, the row alone.
    let chose = choose(doc, page, look)?;
    if positions.is_empty() {
        return Ok(Moved { chose, ..Moved::default() });
    }
    let worn = org_style::page_style(doc, &positions);
    let style = (worn != org_style::DEFAULT && worn != org_style::MIXED).then_some(worn);
    if style.is_some() {
        org_style::change(doc, page, None, into_odg)?;
    }
    let mut moves = Vec::with_capacity(positions.len());
    let mut stood_in = 0;
    for position in &positions {
        let kind = Kind::of_word(&position.kind).or_else(|| master_family(doc, page, position.id).map(|(_, k)| k)).unwrap_or(Kind::Position);
        let Some((spec, staff)) = target(look, kind) else { continue };
        stood_in += usize::from(staff);
        moves.push((position.clone(), spec));
    }
    let mut moved = Moved::default();
    let changed = swap(doc, page, &moves, &mut moved, above)?;
    if let Some(id) = &style {
        let family = crate::stencil::orgchart::families::family(id).ok_or_else(|| Problem::failed(format!("the style `{id}` is no style")))?;
        org_style::change(doc, page, Some(family), into_odg)?;
    }
    Ok(Moved { positions: positions.len(), changed, stood_in, style, chose, ..moved })
}

/// The positions `ids` of `page` to the master of `kind` in their own family, their marker written. `above` is the floor of the new `ID`s (`Session::id_floor`).
pub(crate) fn change_type(doc: &mut Document, page: u32, ids: &[u32], kind: Kind, above: u32) -> Result<Moved, Problem> {
    let word = kind.word().ok_or_else(|| Problem::bad("a position's kind is one of the seven positions"))?;
    let positions = org::positions(doc, page)?;
    let mut moves = Vec::new();
    let mut stood_in = 0;
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        // A member's `ID` names its position.
        let found = org_group::position_of(doc, page, *id)?;
        if !seen.insert(found.id) {
            continue;
        }
        let position = positions
            .iter()
            .find(|p| p.id == found.id)
            .ok_or_else(|| Problem::bad(format!("shape {id} of page {page} is not a position of an org chart")))?;
        let look = master_family(doc, page, position.id).map_or(Look::Outline, |(l, _)| l);
        let Some((spec, staff)) = target(look, kind) else { continue };
        if Kind::of_word(&position.kind) == Some(kind)
            && master_family(doc, page, position.id) == Some((look, if staff { Kind::Staff } else { kind }))
        {
            continue;
        }
        stood_in += usize::from(staff);
        moves.push((position.clone(), spec));
    }
    let mut moved = Moved::default();
    let changed = swap(doc, page, &moves, &mut moved, above)?;
    for (position, _) in &moves {
        let at = place_of(doc, page, position)?;
        write_cells(doc, vec![(SheetRef::Shape(at), marker(), CellEdit::Value(Value::from_text(word)))])?;
    }
    if changed > 0 {
        lay_out_again(doc, page)?;
    }
    Ok(Moved { positions: positions.len(), changed, stood_in, style: None, ..moved })
}

/// Hide Picture on a position's menu: hides its picture, or shows it again (`orgchart.picture_hide`). → whether it changed.
pub fn toggle_picture(doc: &mut Document, page: u32, id: u32) -> Result<bool, Problem> {
    let at = org::positions(doc, page)?
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.at)
        .ok_or_else(|| Problem::bad(format!("shape {id} is not a position")))?;
    let now = org_picture::state(doc, &at);
    org_picture::hide_picture(doc, page, id, !now.hidden)
}

/// The id of the built-in stencil that holds family `family`'s masters (`outline` is the Organization Chart Shapes, `orgchart`; `round` is `orgchart-round`, and so on): what the
/// window opens in the Shapes window when a person chooses the family. `None` for a word that names no family.
pub fn stencil_of(family: &str) -> Option<&'static str> {
    Look::parse(family.trim()).map(Look::stencil)
}

/// The ten families of the Families gallery, each `(id, name)`, in the reference's Change Style order (owner ruling 2026-11-30, Q38-C (a)): no Compact, DiaCraft's name for the
/// reference's Cards. That is DiaCraft's own rule: `orgchart.change_family` still takes `compact`, so a drawing that already uses it keeps working.
pub fn families() -> Vec<(&'static str, &'static str)> {
    Look::GALLERY.iter().map(|l| (l.word(), l.name())).collect()
}

/// The family the positions of a page are of: its id, `mixed` when they are of several, `None` for a page with none of the eleven families' positions.
pub fn page_family(doc: &Document, positions: &[Position], page: u32) -> Option<String> {
    let mut found: Option<Look> = None;
    for position in positions {
        let Some((look, _)) = master_family(doc, page, position.id) else { continue };
        match found {
            None => found = Some(look),
            Some(other) if other != look => return Some(org_style::MIXED.to_owned()),
            Some(_) => {}
        }
    }
    found.map(|l| l.word().to_owned())
}

/// The family the positions of page `page` are of ([`page_family`]): what the window's Families gallery marks. `None` for a page it cannot read or with no position of the families.
pub fn family_of_page(doc: &Document, page: u32) -> Option<String> {
    let positions = org::positions(doc, page).ok()?;
    page_family(doc, &positions, page)
}

/// A drawing of three positions of the family `id` (an executive over two managers, their words drawn as strokes): **the picture of the family's tile** in the window's gallery, on the same
/// board as the styles' tiles (`org_style::SAMPLE_WIDTH`).
pub fn sample(id: &str) -> Result<Document, Problem> {
    let look = Look::parse(id).ok_or_else(|| Problem::bad(format!("there is no org chart family `{id}`")))?;
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    crate::draw::set_size(&mut doc, page, crate::draw::SizeChoice::Custom { width: org_style::SAMPLE_WIDTH, height: org_style::SAMPLE_HEIGHT })?;
    let mut cards = [0_u32; 3];
    for (card, (kind, x, y)) in cards.iter_mut().zip([(Kind::Executive, 2.6, 2.3), (Kind::Manager, 1.35, 0.8), (Kind::Manager, 3.85, 0.8)]) {
        let spec = hooks::master_of(look, kind).ok_or_else(|| Problem::failed("a position master went away"))?;
        *card = crate::draw::drop_shape(&mut doc, page, spec, x, y)?.id;
    }
    let before = doc.clone();
    let mut writes = Vec::new();
    for position in org::positions(&doc, page)? {
        for (row, strokes) in [("Name", "\u{2014}\u{2014}\u{2014}\u{2014}"), ("Title", "\u{2014}\u{2014}\u{2014}")] {
            let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
            let cell = diacraft_doc::Cell::constant(Value::from_text(strokes)).with_unit("STR");
            writes.push((SheetRef::Shape(position.at.clone()), addr, CellEdit::Cell(cell)));
        }
    }
    write_cells(&mut doc, writes)?;
    let [boss, left, right] = cards;
    crate::draw::settle::settle(&mut doc, &before, page, &cards, &[])?;
    for report in [left, right] {
        let (from, to) = (crate::draw::End::Shape { id: boss, point: None }, crate::draw::End::Shape { id: report, point: None });
        crate::draw::add_connector_above(&mut doc, page, &from, &to, 0)?;
    }
    crate::draw::fields::refresh_all_after_edit(&mut doc, &crate::draw::fields::Env::none());
    Ok(doc)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// Every family the gallery lists names the stencil that holds its masters, which the window opens when it is chosen; a word that is no family names none.
    #[test]
    fn each_family_names_its_stencil_and_another_word_none() {
        assert_eq!(super::stencil_of("outline"), Some("orgchart"));
        assert_eq!(super::stencil_of(" round "), Some("orgchart-round"));
        assert_eq!(super::stencil_of("side-bar"), Some("orgchart-side-bar"));
        assert_eq!(super::stencil_of("compact"), Some("orgchart-compact"));
        assert_eq!(super::stencil_of("nope"), None);
        assert_eq!(super::stencil_of(""), None);
        for (id, _) in super::families() {
            assert!(super::stencil_of(id).is_some_and(|s| s.starts_with("orgchart")), "{id}");
        }
    }

    use super::*;

    /// A one-page drawing with an Outline Executive dropped on it → the document, the page and the position's `ID`.
    fn outline_card() -> (Document, u32, u32) {
        let mut doc = Document::new_blank();
        let page = doc.first_foreground_page().map(|p| p.id).expect("a new drawing has a page");
        let spec = hooks::master_of(Look::Outline, Kind::Executive).expect("an Outline Executive");
        let id = crate::draw::drop_shape(&mut doc, page, spec, 4.0, 5.0).expect("the drop").id;
        (doc, page, id)
    }

    /// What shape `id` shows: its characters, then its fields' results.
    fn shown_words(doc: &Document, page: u32, id: u32) -> String {
        let view = crate::draw::shown_text_view(doc, page, id).expect("the shape");
        let mut out = view.chars;
        for field in view.fields {
            out.push_str(&field.text);
        }
        out
    }

    fn name_member(doc: &Document, page: u32, id: u32) -> u32 {
        let at = doc.find_shape(Owner::Page(page), id).expect("the position");
        org_group::parts(doc, &at).name().expect("a name member").id
    }

    fn data_name(doc: &Document, page: u32, id: u32) -> Option<String> {
        org_group::data_text(doc, &doc.find_shape(Owner::Page(page), id).expect("the position"), "Name")
    }

    /// A card of a file whose name member holds words the card's `Name` data does not: no edit made them, so no edit wrote the data. A change of family or style writes them to the data first,
    /// and every family then shows them (the file of a person who typed the name).
    #[test]
    fn a_name_that_stands_apart_from_the_data_is_the_data_after_a_change_of_family() {
        for family in [Look::Compact, Look::Round] {
            let (mut doc, page, id) = outline_card();
            let member = name_member(&doc, page, id);
            crate::draw::set_text(&mut doc, page, member, "Ann Lee").expect("the text is set");
            assert_eq!(data_name(&doc, page, id).as_deref(), Some("Name"), "a bare write leaves the data");
            change_family(&mut doc, page, family, false, 1_000).expect("the change");
            assert_eq!(data_name(&doc, page, id).as_deref(), Some("Ann Lee"), "{family:?}: the data");
            let name = name_member(&doc, page, id);
            assert_eq!(shown_words(&doc, page, name), "Ann Lee", "{family:?}: the name shown");
        }
    }

    /// A position with no `Name` row cannot hold the typed name in its data: the typed words go onto the new family's name member all the same, a Compact line included.
    #[test]
    fn a_name_the_data_cannot_take_is_kept_on_the_new_name_member_even_on_a_compact_card() {
        let (mut doc, page, id) = outline_card();
        let only_title = crate::draw::shapedata::FieldSpec { row: Some("Title".to_owned()), ..Default::default() };
        crate::draw::shapedata::apply(&mut doc, page, id, &[only_title], true).expect("the list of the Title alone");
        assert_eq!(data_name(&doc, page, id), None, "the Name row is gone");
        let member = name_member(&doc, page, id);
        crate::draw::set_text(&mut doc, page, member, "Ann Lee").expect("the text is set");
        change_family(&mut doc, page, Look::Compact, false, 1_000).expect("the change");
        let name = name_member(&doc, page, id);
        assert_eq!(shown_words(&doc, page, name), "Ann Lee");
    }

    fn data_title(doc: &Document, page: u32, id: u32) -> Option<String> {
        org_group::data_text(doc, &doc.find_shape(Owner::Page(page), id).expect("the position"), "Title")
    }

    /// The shape that holds the title of the position `id`: its `title` member, else the position.
    fn title_shape(doc: &Document, page: u32, id: u32) -> u32 {
        let at = doc.find_shape(Owner::Page(page), id).expect("the position");
        org_group::parts(doc, &at).title().map_or(id, |member| member.id)
    }

    /// A card of a file whose title holds words the card's `Title` data does not: no edit made them, so no edit wrote the data. A change of family writes them to the data first, and every
    /// family then shows them.
    #[test]
    fn a_title_that_stands_apart_from_the_data_is_the_data_after_a_change_of_family() {
        for family in [Look::Compact, Look::Round] {
            let (mut doc, page, id) = outline_card();
            crate::draw::set_text(&mut doc, page, id, "Chief Officer").expect("the text is set");
            assert_eq!(data_title(&doc, page, id).as_deref(), Some("Title"), "a bare write leaves the data");
            change_family(&mut doc, page, family, false, 1_000).expect("the change");
            assert_eq!(data_title(&doc, page, id).as_deref(), Some("Chief Officer"), "{family:?}: the data");
            let title = title_shape(&doc, page, id);
            assert_eq!(shown_words(&doc, page, title), "Chief Officer", "{family:?}: the title shown");
        }
    }

    /// A Compact card with no `Title` row cannot hold the typed title in its data: the typed line goes onto the new card's title member all the same, which `compact_words` has written from the kind.
    #[test]
    fn a_title_the_data_cannot_take_is_kept_on_the_new_title_member_of_a_compact_card() {
        let (mut doc, page, id) = outline_card();
        change_family(&mut doc, page, Look::Compact, false, 1_000).expect("the change into Compact");
        let only_name = crate::draw::shapedata::FieldSpec { row: Some("Name".to_owned()), ..Default::default() };
        crate::draw::shapedata::apply(&mut doc, page, id, &[only_name], true).expect("the list of the Name alone");
        assert_eq!(data_title(&doc, page, id), None, "the Title row is gone");
        let line = title_shape(&doc, page, id);
        crate::draw::set_text(&mut doc, page, line, "Chief Officer").expect("the text is set");
        change_type(&mut doc, page, &[id], Kind::Manager, 1_000).expect("the change of kind");
        let line = title_shape(&doc, page, id);
        assert_eq!(shown_words(&doc, page, line), "Chief Officer");
    }
}
