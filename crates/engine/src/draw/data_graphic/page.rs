//! A data graphic as a page holds it (the owner's rulings of 2026-12-11): the rows of the shape that
//! has one (its **host**), which shapes are its **members**, the page's `Data Graphic` layer and the master of the border.
//!
//! * A host names its definition in `User.visDGDisplayFormat` by a `USE` of the definition master's `UniqueID` in braces; a name in quotes is read too. The
//!   braced `UniqueID` is matched in any letter case, a name by the master's `NameU` and then its `Name`, in any letter case. A host that names no definition master of the drawing has none
//!   It also says the definition's default position in `User.visDGDefaultPos`.
//! * A host's members are its direct members that hold `visDGCalloutItem`, their own or that of their style's master. They are tied to the definition's members
//!   by their order: no row of a member on the page says which item it draws.
//! * The owner's ruling of 2026-12-11. Every member, and every shape inside it, is on the page's layer `Data Graphic` and on no other. The layer is made, as any new
//!   layer is, when the first member is drawn on a page that has none of that name; one that is there is used as it is.
//! * The border is an instance of a hidden master `Border rectangle`, one for the drawing, whose one shape says `visDGMinBorderSize`; where another master has
//!   that name it takes the name with the lowest free number from 2 after it.
//! * Census. A member at an outside place stands the page's `User.msvDGCalloutGap` from its shape, its pins referring to that row; the row is
//!   written on the page with the first member that needs it (`callout_gap`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, RawAttrs, RowKey, SectionKey, Shape, ShapeList, ShapeRef, ShapeType, Sheet, Value,
};
use diacraft_formula::Expr;

use super::build::frame;
use super::definition::{self, Position};
use super::saved::{self, constant, string};
use super::style_master;
use crate::draw::remap::frozen;
use crate::draw::{Problem, layers, page_mut, shape_mut};
use crate::stencil::{MASTER_SHAPE_ID, number_text, renewed};

/// The `User` row of a host that names its data graphic.
pub(super) const FORMAT_ROW: &str = "visDGDisplayFormat";
/// The `User` row every host holds, 1 as a value; by its name it makes a layout count the group's members.
pub(super) const LAYOUT_ROW: &str = "msvLayoutIncludeSubshapes";
/// The name of the layer the members of data graphics are on.
const LAYER: &str = "Data Graphic";
/// The name of the master of the border.
pub(super) const BORDER_NAME: &str = "Border rectangle";
/// The row that tells the master of the border.
const BORDER_SIZE_ROW: &str = "visDGMinBorderSize";
/// The size of the shape of the border master, in inches; a member's own size is its border's.
const BORDER_SIZE: (f64, f64) = (1.0, 0.5);

// ---- the host ------------------------------------------------------------------------------------------------------------------

/// What the `USE` of a host's row names its definition by, in the letter case it is matched in.
enum Reference {
    /// A `UniqueID`, without its braces.
    Id(String),
    Name(String),
}

/// A `UniqueID` as it is compared: without braces, in small letters.
fn guid_key(id: &str) -> String {
    id.trim().trim_start_matches('{').trim_end_matches('}').to_ascii_lowercase()
}

fn user_cell<'a>(shape: &'a Shape, row: &str) -> Option<&'a Cell> {
    let held = shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?;
    (!held.del).then_some(())?;
    held.cells.get("Value")
}

/// What the row of a shape names a data graphic by: the first argument of the `USE` its formula is.
fn reference(shape: &Shape) -> Option<Reference> {
    let FormulaSlot::Local(formula) = &user_cell(shape, FORMAT_ROW)?.formula else { return None };
    let Ok(Expr::Call(call)) = formula.ast.as_ref() else { return None };
    if !call.is("USE") {
        return None;
    }
    match call.args.first()? {
        Some(Expr::Guid(id)) => Some(Reference::Id(guid_key(id))),
        Some(Expr::Str(name)) => Some(Reference::Name(name.to_lowercase())),
        _ => None,
    }
}

/// Whether a shape says it has a data graphic of a definition, whether or not the drawing holds that definition.
pub(super) fn is_host(shape: &Shape) -> bool {
    reference(shape).is_some()
}

/// The definition masters of a drawing by what a host names them by.
pub(super) struct Definitions<'d> {
    by_id: HashMap<String, &'d Master>,
    by_name_u: HashMap<String, &'d Master>,
    by_name: HashMap<String, &'d Master>,
}

impl<'d> Definitions<'d> {
    pub(super) fn of(masters: impl IntoIterator<Item = &'d Arc<Master>>) -> Definitions<'d> {
        let mut found = Definitions { by_id: HashMap::new(), by_name_u: HashMap::new(), by_name: HashMap::new() };
        for master in masters.into_iter().map(|m| &**m).filter(|m| definition::is_definition(m)) {
            if let Some(id) = master.unique_id.as_deref() {
                found.by_id.entry(guid_key(id)).or_insert(master);
            }
            if let Some(name) = master.name_u.as_deref() {
                found.by_name_u.entry(name.to_lowercase()).or_insert(master);
            }
            if let Some(name) = master.name.as_deref() {
                found.by_name.entry(name.to_lowercase()).or_insert(master);
            }
        }
        found
    }

    /// The definition master the host `shape` names; `None` for a shape that names none, or one the drawing has not.
    pub(super) fn named_by(&self, shape: &Shape) -> Option<&'d Master> {
        match reference(shape)? {
            Reference::Id(id) => self.by_id.get(&id).copied(),
            Reference::Name(name) => self.by_name_u.get(&name).or_else(|| self.by_name.get(&name)).copied(),
        }
    }
}

/// The definition master called `name`, in any letter case.
pub(super) fn definition_master<'d>(doc: &'d Document, name: &str) -> Option<&'d Master> {
    let wanted = name.to_lowercase();
    doc.masters.iter().map(|m| &**m).find(|m| definition::is_definition(m) && saved::name_of(m).is_some_and(|n| n.to_lowercase() == wanted))
}

/// Whether the text is a `UniqueID` a formula can hold: `{`, 36 hexadecimal digits and hyphens, `}`.
fn is_braced_guid(text: &str) -> bool {
    let inner = text.strip_prefix('{').and_then(|t| t.strip_suffix('}'));
    inner.is_some_and(|t| {
        t.len() == 36 && t.char_indices().all(|(at, c)| if matches!(at, 8 | 13 | 18 | 23) { c == '-' } else { c.is_ascii_hexdigit() })
    })
}

/// The cell of a host's row that names `master`: its `UniqueID` in braces, or its name in quotes where it has no `UniqueID` a formula can hold. The value of a `USE` is 254.
pub(super) fn format_cell(master: &Master) -> Cell {
    let argument = match master.unique_id.as_deref() {
        Some(id) if is_braced_guid(id) => id.to_owned(),
        _ => format!("\"{}\"", saved::name_of(master).unwrap_or_default().replace('"', "\"\"")),
    };
    Cell::with_formula(&format!("USE({argument})"), Some(Value::from_text("254")))
}

/// Gives a host the rows of the definition `master`, whose default position is `default`.
pub(super) fn write_host_rows(shape: &mut Shape, master: &Master, default: Position) -> Result<(), Problem> {
    saved::set_user(shape, FORMAT_ROW, format_cell(master))?;
    let point = format!("PNT({},{})", default.horizontal.value(), default.vertical.value());
    saved::set_user(shape, saved::DEFAULT_POS_ROW, Cell::with_formula(&point, Some(Value::from_text(&point))).with_unit("PNT"))?;
    saved::set_user(shape, LAYOUT_ROW, constant("1"))
}

// ---- the members ---------------------------------------------------------------------------------------------------------------

/// The one shape of a master.
pub(super) fn top_of(master: &Master) -> Option<&Shape> {
    master.shapes.iter().find(|s| !s.del).map(|s| &**s)
}

fn says_it_is_a_callout(shape: &Shape) -> bool {
    user_cell(shape, saved::CALLOUT_ITEM_ROW).is_some()
}

/// Whether the shape draws a part of a data graphic: it says `visDGCalloutItem`, or it is an instance of the master of a style or of the border, which says it. The master of a stencil's
/// icon says it too, so a shape dropped from a stencil is not one.
pub(crate) fn is_member(doc: &Document, shape: &Shape) -> bool {
    if shape.del {
        return false;
    }
    if says_it_is_a_callout(shape) {
        return true;
    }
    shape
        .master
        .and_then(|id| doc.master(id))
        .filter(|m| style_master::is_style_master(m) || is_border_master(m))
        .and_then(|m| top_of(m))
        .is_some_and(says_it_is_a_callout)
}

/// Whether a shape holds members that draw its data graphic.
pub(super) fn holds_members(doc: &Document, shape: &Shape) -> bool {
    shape.children.iter().any(|c| is_member(doc, c))
}

/// Whether the only members a shape holds are the ones its data graphic made: the shape was no group before its graphic, so Ungroup of it takes nothing apart.
pub(crate) fn only_members(doc: &Document, shape: &Shape) -> bool {
    holds_members(doc, shape) && !shape.children.iter().any(|c| !c.del && !is_member(doc, c))
}

/// Whether a shape has a data graphic of a definition: it names one, or holds members that were left without a name.
pub(crate) fn has_graphic(doc: &Document, shape: &Shape) -> bool {
    is_host(shape) || holds_members(doc, shape)
}

/// Makes the icon number of each member of a data graphic that the groups at `groups` hold the constant of the number it gives now. It is called when the groups are taken apart (
/// B): a member left as a shape of the page shows the icon it showed, and no rule of the graphic works it out again. The cells that read the group are made constants
/// by the ungroup itself; this one reads the member's own `visDGField` row. A number that has no value yet keeps its formula.
pub(crate) fn keep_icon_numbers(doc: &mut Document, page: u32, groups: &[ShapeRef]) -> Result<(), Problem> {
    for group in groups {
        let Some(held) = doc.shape(group) else { continue };
        let numbers: Vec<(u32, Cell)> = held
            .children
            .iter()
            .enumerate()
            .filter(|(_, member)| is_member(doc, member))
            .filter_map(|(place, member)| {
                let cell = user_cell(member, saved::ICON_NUMBER_ROW).filter(|c| matches!(c.formula, FormulaSlot::Local(_)))?;
                Some((u32::try_from(place).ok()?, frozen(cell)?))
            })
            .collect();
        for (place, number) in numbers {
            let at = group.child(place);
            let member = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a member went away"))?;
            saved::set_user(member, saved::ICON_NUMBER_ROW, number)?;
        }
    }
    Ok(())
}

/// The shape that the shape at `at` is a part of a data graphic of: the one whose member it is, or is inside.
pub(super) fn owner_of(doc: &Document, at: &ShapeRef) -> Option<u32> {
    (2..=at.path.len()).find_map(|len| {
        let member = ShapeRef { owner: at.owner, path: at.path.get(..len)?.to_vec() };
        let holder = ShapeRef { owner: at.owner, path: at.path.get(..len - 1)?.to_vec() };
        doc.shape(&member).filter(|s| is_member(doc, s))?;
        doc.shape(&holder).map(|s| s.id)
    })
}

// ---- the room between a shape and its items -------------------------------------------------------------------------------------

/// The room between a shape and the items of its data graphics that stand outside it, in inches of paper: the `User` row `msvDGCalloutGap` of the page's own page sheet.
/// The first member drawn on a page whose page sheet has no such row writes it, 0.0625, in the step that draws the member; a row that is there is used as it is, and one that holds no number
/// reads as 0.0625 and is left alone.
pub(super) fn callout_gap(doc: &mut Document, page: u32) -> Result<f64, Problem> {
    let found = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let rows = saved::Rows::of(&found.sheet);
    if let Some(said) = rows.value(saved::GAP_ROW) {
        return Ok(diacraft_calc::parse_decimal(said).filter(|g| g.is_finite()).unwrap_or(saved::GAP));
    }
    let on_page = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let row = CellAddr::in_row("User", None, RowKey::name(saved::GAP_ROW), "Value");
    Arc::make_mut(&mut on_page.sheet).set_cell(&row, constant(&number_text(saved::GAP)))?;
    Ok(saved::GAP)
}

// ---- the layer -----------------------------------------------------------------------------------------------------------------

/// The number of the page's layer `Data Graphic`, which is made with a new layer's settings where the page has none.
pub(super) fn data_layer(doc: &mut Document, page: u32) -> Result<u32, Problem> {
    let all = layers::read_layers(doc, page)?;
    let found = all.iter().find(|l| l.name.trim() == LAYER).or_else(|| all.iter().find(|l| l.name_univ.trim() == LAYER));
    match found {
        Some(layer) => Ok(layer.ix),
        None => layers::add_layer(doc, page, &layers::Settings { name: Some(LAYER.to_owned()), ..layers::Settings::default() }),
    }
}

/// Puts the shape and every shape inside it on the layer `ix`, and on no other.
pub(super) fn put_on_layer(shape: &mut Shape, ix: u32) -> Result<(), Problem> {
    fn walk(shape: &mut Shape, cell: &Cell, depth: usize) -> Result<(), Problem> {
        saved::set_cell(shape, "LayerMember", cell.clone())?;
        if depth >= MAX_SHAPE_DEPTH || shape.children.is_empty() {
            return Ok(());
        }
        let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
        for member in members.iter_mut().filter(|m| !m.del) {
            walk(Arc::make_mut(member), cell, depth + 1)?;
        }
        shape.edit_members(|list| *list = ShapeList::from_vec(members));
        Ok(())
    }
    walk(shape, &string(&ix.to_string()), 0)
}

// ---- the master of the border --------------------------------------------------------------------------------------------------

/// Whether a master is the one of the border: its one shape is no group and says `visDGMinBorderSize`, and the master is no data graphic.
pub(super) fn is_border_master(master: &Master) -> bool {
    !definition::is_definition(master) && top_of(master).is_some_and(|top| top.kind != ShapeType::Group && user_cell(top, BORDER_SIZE_ROW).is_some())
}

/// The `ID` of the master of the border, made where the drawing has none.
pub(super) fn border_master(doc: &mut Document) -> Result<u32, Problem> {
    if let Some(found) = doc.masters.iter().find(|m| is_border_master(m)) {
        return Ok(found.id);
    }
    let (width, height) = BORDER_SIZE;
    let length = |n: f64| (format!("{} in", number_text(n)), n);
    let mut top = frame(MASTER_SHAPE_ID, [length(width * 0.5), length(height * 0.5), length(width), length(height)]);
    let size = format!("PNT({},{})", number_text(width), number_text(height));
    for (row, cell) in [
        (saved::CALLOUT_ITEM_ROW, saved::string("Border")),
        (saved::DEFAULT_POS_ROW, constant("0")),
        (BORDER_SIZE_ROW, constant(&size).with_unit("PNT")),
        (saved::VERSION_ROW, constant("15")),
    ] {
        saved::set_user(&mut top, row, cell)?;
    }
    top.name = Some(Arc::from(BORDER_NAME));
    top.name_u = Some(Arc::from(BORDER_NAME));
    let name = free_name(doc, BORDER_NAME);
    let id = definition::next_master_id(doc)?;
    let unique = definition::free_guid(doc, "data graphic border");
    let base = renewed("data graphic border base", 0);
    let mut raw = RawAttrs::new();
    for (key, value) in [
        ("BaseID", base.as_str()),
        ("Hidden", "1"),
        ("MasterType", "2"),
        ("Prompt", ""),
        ("IsCustomName", "1"),
        ("IsCustomNameU", "1"),
        ("IconSize", "1"),
        ("AlignName", "2"),
        ("MatchByName", "0"),
        ("IconUpdate", "0"),
    ] {
        raw.push(key, value);
    }
    let mut sheet = Sheet::default();
    for (cell, value) in [("PageWidth", width), ("PageHeight", height)] {
        sheet.set_cell(&diacraft_doc::CellAddr::direct(cell), constant(&number_text(value)).with_unit("IN"))?;
    }
    let mut master = Master {
        id,
        unique_id: Some(Arc::from(unique.as_str())),
        name: Some(Arc::from(name.as_str())),
        name_u: Some(Arc::from(name.as_str())),
        pattern_flags: Some(0),
        raw,
        sheet: Arc::new(sheet),
        ..Master::default()
    };
    master.edit_shapes(|list| *list = ShapeList::from_vec(vec![Arc::new(top)]));
    doc.add_master(master)?;
    Ok(id)
}

/// `wanted`, or `wanted` and the lowest number from 2 that no master has.
fn free_name(doc: &Document, wanted: &str) -> String {
    let taken: HashSet<String> = doc.masters.iter().flat_map(|m| [&m.name, &m.name_u]).flatten().map(|n| n.to_lowercase()).collect();
    if !taken.contains(&wanted.to_lowercase()) {
        return wanted.to_owned();
    }
    // At most one try for each name held, and one more.
    let tries = taken.len().saturating_add(2);
    let numbered = |n: usize| format!("{wanted} {n}");
    (2..=tries).map(numbered).find(|n| !taken.contains(&n.to_lowercase())).unwrap_or_else(|| numbered(tries.saturating_add(1)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_unique_id_in_braces_is_told_from_any_other_text() {
        assert!(is_braced_guid("{0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1F0}"));
        for text in [
            "",
            "{}",
            "0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1F0",
            "{0F1E2D3C4B5A-6978-8796-A5B4C3D2E1F0}",
            "{0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1FG}",
            "{é}",
        ] {
            assert!(!is_braced_guid(text), "{text}");
        }
        assert_eq!(guid_key("{0F1E-a}"), "0f1e-a");
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of how a host's `USE` names its definition by `UniqueID`.
    //!
    //! * `only_the_whole_braced_guid_of_a_text_is_one`: of any part of a `UniqueID` in two pairs of braces, only the one in one pair is one.
    //!
    //! Called: `is_braced_guid`.
    //!
    //! **Not proved here:**
    //! * that one character of a braced `UniqueID` changed to any byte leaves one exactly when the character is a brace at the ends, a hyphen at a place of the hyphens and a
    //!   hexadecimal digit elsewhere: past 600 s with the place symbolic over all 38, and past 600 s at a fixed place too (the 38-byte text is checked as UTF-8 and walked
    //!   character by character with one symbolic byte). Its unit test `a_unique_id_in_braces_is_told_from_any_other_text` holds examples;
    //! * that two ids that differ only in the case of letters give one key, which has no capital letter (`guid_key`): proved over five symbolic characters in 293 s and over
    //!   four in 353 s, too near or past the 300 s `cargo xtask kani` gives a harness, so taken out. The same unit test holds an example.

    use super::is_braced_guid;

    const BRACED: &str = "{{0F1E2D3C-4B5A-6978-8796-a5b4c3d2e1f0}}";

    #[kani::proof]
    #[kani::unwind(42)]
    fn only_the_whole_braced_guid_of_a_text_is_one() {
        let (from, to): (usize, usize) = (kani::any(), kani::any());
        kani::assume(from <= to && to <= BRACED.len());
        let Some(text) = BRACED.get(from..to) else { return };
        assert_eq!(is_braced_guid(text), from == 1 && to == 39);
        kani::cover!((from == 1) & (to == 39), "the one in one pair");
        kani::cover!((from == 0) & (to == 38), "two braces at the start");
    }
}
