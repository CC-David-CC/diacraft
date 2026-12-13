//! The masters of the styles of data graphic items: one for each style in use in the
//! drawing, shared by every data graphic that uses the style.
//!
//! * A style master is a hidden master of `MasterType` 34 whose top shape is a group that says `msvCalloutType`, and its name is the style's. It holds the rows the
//!   reference saves, the style's Details with their defaults, and **DiaCraft's own drawing of the style** at a sample value: the 24 Text styles, the thirteen Data Bar styles, the eighteen
//!   icon sets and DiaCraft's own five styles. A style DiaCraft does not draw yet has the rows and no drawing. None of the reference's drawing rows is written.
//! * Our rule. Where another master has the style's name, the style master takes the name with the lowest free number from 2 after it. The group inside is named as the
//!   style, so that the style is found again whatever its master is called.
//! * The shapes inside a master a data graphic makes (a style's, a definition's, the border's) are numbered from
//!   [`MASTER_SHAPE_ID`], as a stencil's are: the reference application leaves out, in silence, an instance of a master whose shapes are numbered from 1, and the shape that holds it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, MAX_NAME_CHARS, MAX_SHAPE_DEPTH, Master, RawAttrs, Shape, ShapeList, Sheet, Text, TextPart, Value};

use super::build::{Stand, group, user_number};
use super::definition::{self, Item, ItemType};
use super::own_sets::{self, OwnSet};
use super::saved::{self, Rows, constant, string};
use super::{
    Design, Follows, Linked, PART_ROW, SHARE_ROW, TAG_PART, bar_styles, design_members, host, icon_set, progress, settings, size_of, text_styles,
    user_value,
};
use crate::draw::Problem;
use crate::draw::remap::remap_sheet;
use crate::draw::shapedata::Kind;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units, renewed};

/// The `MasterType` of a style master.
const MASTER_TYPE: &str = "34";
/// The most shapes of a style master a member copies.
const MAX_SHAPES: usize = 512;
/// The size of the group of a style DiaCraft does not draw yet, in inches.
const NOT_DRAWN: (f64, f64) = (1.0, 0.25);
/// The sample values the drawings show, ours.
const SAMPLE_NUMBER: &str = "75";
const SAMPLE_SHARE: f64 = 0.75;
const SAMPLE_WORDS: &str = "Text";
const SAMPLE_LABEL: &str = "Label";

/// Whether `name` and `other` are the same in any letter case.
fn same(name: &str, other: &str) -> bool {
    name.to_lowercase() == other.to_lowercase()
}

/// The top shape of a master.
fn top_of(master: &Master) -> Option<&Shape> {
    master.shapes.iter().find(|s| !s.del).map(|s| &**s)
}

/// Whether a master is the master of a style.
pub fn is_style_master(master: &Master) -> bool {
    master.raw.get("MasterType") == Some(MASTER_TYPE)
        && top_of(master).is_some_and(|top| Rows::of(&top.sheet).value(saved::TYPE_ROW).is_some_and(|v| !v.is_empty()))
}

/// Whether `name` is a style's.
fn is_a_style(name: &str) -> bool {
    ItemType::ALL.iter().any(|kind| kind.styles().iter().any(|s| same(s, name)))
}

/// The `ID` of the style master called `name`, in any letter case: what a member's `USE` names.
pub(super) fn named(doc: &Document, name: &str) -> Option<u32> {
    let is_it = |held: Option<&str>| held.is_some_and(|n| same(n, name));
    doc.masters.iter().find(|m| is_style_master(m) && (is_it(m.name_u.as_deref()) || is_it(m.name.as_deref()))).map(|m| m.id)
}

/// The `ID` of the master of the style `style`, in any letter case.
pub fn find(doc: &Document, style: &str) -> Option<u32> {
    let masters = || doc.masters.iter().filter(|m| is_style_master(m));
    let group_name = |m: &Master| top_of(m).and_then(|top| top.name_u.clone());
    masters()
        .find(|m| group_name(m).is_some_and(|n| same(&n, style)))
        // A file's master may name its group otherwise: it is the style its own name says.
        .or_else(|| {
            masters()
                .find(|m| m.name_u.as_deref().or(m.name.as_deref()).is_some_and(|n| same(n, style)) && !group_name(m).is_some_and(|n| is_a_style(&n)))
        })
        .map(|m| m.id)
}

/// The `ID` of the master of the style `style` of items of `kind`, made when the drawing has none. Making it needs the file of a stencil for an icon set.
pub fn ensure(doc: &mut Document, kind: ItemType, style: &str) -> Result<u32, Problem> {
    ensure_beside(doc, kind, style, "")
}

/// [`ensure`], with a master it makes kept off the name `reserved`, which the data graphic about to be added takes.
pub(super) fn ensure_beside(doc: &mut Document, kind: ItemType, style: &str, reserved: &str) -> Result<u32, Problem> {
    if let Some(found) = find(doc, style) {
        return Ok(found);
    }
    let style = saved::cut(style, MAX_NAME_CHARS);
    // Numbered as the shapes of every master are.
    let mut next = MASTER_SHAPE_ID;
    let top = copy_of(&drawing(doc, kind, &style)?, &mut next)?;
    let name = free_name(doc, &style, reserved);
    let id = definition::next_master_id(doc)?;
    let unique = definition::free_guid(doc, &format!("data graphic style\u{1}{style}"));
    let base = renewed(&format!("data graphic style base\u{1}{style}"), 0);
    let mut raw = RawAttrs::new();
    for (key, value) in [
        ("BaseID", base.as_str()),
        ("Hidden", "1"),
        ("MasterType", MASTER_TYPE),
        ("Prompt", style.as_str()),
        ("IsCustomName", "1"),
        ("IsCustomNameU", "1"),
        ("IconSize", "1"),
        ("AlignName", "2"),
        ("MatchByName", "0"),
        ("IconUpdate", "0"),
    ] {
        raw.push(key, value);
    }
    let mut master = Master {
        id,
        unique_id: Some(Arc::from(unique.as_str())),
        name: Some(Arc::from(name.as_str())),
        name_u: Some(Arc::from(name.as_str())),
        pattern_flags: Some(0),
        raw,
        sheet: Arc::new(page_sheet()?),
        ..Master::default()
    };
    master.edit_shapes(|list| *list = ShapeList::from_vec(vec![Arc::new(top)]));
    doc.add_master(master)?;
    Ok(id)
}

/// `style`, or `style` and the lowest number from 2 that no master has and `reserved` is not.
fn free_name(doc: &Document, style: &str, reserved: &str) -> String {
    let mut taken: HashSet<String> = doc.masters.iter().flat_map(|m| [&m.name, &m.name_u]).flatten().map(|n| n.to_lowercase()).collect();
    taken.insert(reserved.to_lowercase());
    if !taken.contains(&style.to_lowercase()) {
        return style.to_owned();
    }
    // At most one try for each name held, and one more.
    let tries = taken.len().saturating_add(1);
    let numbered = |n: usize| format!("{style} {n}");
    (2..=tries.saturating_add(1)).map(numbered).find(|n| !taken.contains(&n.to_lowercase())).unwrap_or_else(|| numbered(tries.saturating_add(2)))
}

/// The page sheet of a style master: a page of 1 by 0.5, whose scale is one millimetre to one.
fn page_sheet() -> Result<Sheet, Problem> {
    let mut sheet = Sheet::default();
    for (name, value, unit) in [
        ("PageWidth", "1", Some("IN")),
        ("PageHeight", "0.5", Some("IN")),
        ("PageScale", "0.03937007874015748", Some("MM")),
        ("DrawingScale", "0.03937007874015748", Some("MM")),
        ("DrawingSizeType", "3", None),
        ("DrawingScaleType", "0", None),
        ("DrawingResizeType", "0", None),
        ("InhibitSnap", "0", Some("BOOL")),
        ("PageLockReplace", "0", Some("BOOL")),
        ("PageLockDuplicate", "0", Some("BOOL")),
        ("UIVisibility", "0", None),
        ("ShdwType", "0", None),
        ("ShdwObliqueAngle", "0", None),
        ("ShdwScaleFactor", "1", None),
        ("ShdwOffsetX", "0.1181102362204724", Some("IN")),
        ("ShdwOffsetY", "-1.377952755905512", Some("IN")),
    ] {
        let cell = Cell::constant(Value::from_text(value));
        let cell = unit.map_or_else(|| cell.clone(), |u| cell.clone().with_unit(u));
        sheet.set_cell(&diacraft_doc::CellAddr::direct(name), cell)?;
    }
    Ok(sheet)
}

/// The top group of the master of a style: DiaCraft's drawing of it at the sample value, or nothing in it for a style not drawn yet, with the rows.
fn drawing(doc: &Document, kind: ItemType, style: &str) -> Result<Shape, Problem> {
    drawn(doc, kind, style, None)
}

/// The drawing of a style as [`drawing`] makes it, `width` inches wide: what a member of a definition that is as wide as the shape it stands against copies, so that the values its parts
/// hold are those of that width. Its `Width` is the number the caller replaces by a formula.
pub(super) fn drawing_wide(doc: &Document, kind: ItemType, style: &str, width: f64) -> Result<Shape, Problem> {
    drawn(doc, kind, style, Some(width))
}

fn drawn(doc: &Document, kind: ItemType, style: &str, width: Option<f64>) -> Result<Shape, Problem> {
    let mut item = Item::new(kind, SAMPLE_LABEL);
    item.style = style.to_owned();
    item.details = definition::default_details(kind, style).into_iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    if let Some(width) = width {
        let said = format!("{} in", crate::stencil::number_text(width));
        match item.details.iter_mut().find(|(name, _)| name == "Callout Width") {
            Some(detail) => detail.1 = said,
            None => item.details.push(("Callout Width".to_owned(), said)),
        }
    }
    let mut top = match (kind, style) {
        (ItemType::Text, style) if text_styles::draws(style) => {
            let board = text_styles::draw(&item, SAMPLE_LABEL, (String::new(), None), Linked::No);
            with_words(board.shape(1, 1.0), SAMPLE_WORDS)
        }
        (ItemType::DataBar, "Progress bar") => {
            let board = progress::draw(&item, SAMPLE_LABEL, (String::new(), None), sample_number());
            with_words(board.shape(1, 1.0), SAMPLE_NUMBER)
        }
        (ItemType::DataBar, style) if bar_styles::draws(style) => {
            let reading = bar_styles::Reading { number: 1, name: SAMPLE_LABEL.to_owned(), shows: (String::new(), None), linked: sample_number() };
            match bar_styles::draw(&item, vec![reading]) {
                Some(board) => with_words(board.shape(1, 1.0), SAMPLE_NUMBER),
                None => saved::empty_group(1, NOT_DRAWN)?,
            }
        }
        (ItemType::IconSet, _) => match (icon_set::master_of(style), own_sets::find(style)) {
            (Some(set), _) => icons(set, Units::of_drawing(Some(doc)), shown_icon(style))?,
            (None, Some(own)) => own_icons(own, shown_icon(style))?,
            (None, None) => saved::empty_group(1, NOT_DRAWN)?,
        },
        _ => match host::drawer(&item) {
            Some(design) => design_drawing(design),
            None => saved::empty_group(1, NOT_DRAWN)?,
        },
    };
    top.name = Some(Arc::from(style));
    top.name_u = Some(Arc::from(style));
    saved::set_user(&mut top, saved::TYPE_ROW, string(saved::type_word(kind, style)))?;
    for (row, value) in [(saved::DEFAULT_POS_ROW, "0"), (saved::CALLOUT_ITEM_ROW, "5"), (saved::STACK_ROW, "0"), (saved::VERSION_ROW, "15")] {
        saved::set_user(&mut top, row, constant(value))?;
    }
    // An icon set's drawing shows the icon this row names, counted from 0.
    if kind == ItemType::IconSet {
        let shown = shown_icon(style).to_string();
        for (row, value) in [(saved::ICON_NUMBER_ROW, shown.as_str()), (saved::ICON_COUNT_ROW, "5")] {
            saved::set_user(&mut top, row, constant(value))?;
        }
    }
    for detail in settings::table(kind, style) {
        saved::add_property(&mut top, detail.row, saved::detail_cells(Some(detail), detail.caption, detail.default, None))?;
    }
    let sample = if kind == ItemType::Text { SAMPLE_WORDS } else { SAMPLE_NUMBER };
    let mut row_cells =
        vec![("Value", string(sample)), ("Label", string("")), ("Prompt", string("")), ("Type", constant("0")), ("SortKey", string("Label"))];
    row_cells.extend(saved::hidden_row_cells());
    saved::add_property(&mut top, saved::SAMPLE_ROW, row_cells)?;
    Ok(top)
}

/// What the drawing of a number shows: the sample between 0 and 100.
fn sample_number() -> Linked {
    Linked::Number { row: None, source: SAMPLE_NUMBER.to_owned(), min: 0.0, max: 100.0, share: SAMPLE_SHARE }
}

/// One of DiaCraft's designs as a style draws it.
fn design_drawing(design: &Design) -> Shape {
    let words = design.follows == Some(Follows::Text);
    let linked = if words { Linked::Text { row: None, source: String::new(), format: None, kind: Kind::String } } else { sample_number() };
    let size = size_of(design, 1.0);
    let rows = if words { Vec::new() } else { vec![user_number(SHARE_ROW, SAMPLE_SHARE)] };
    let shape = group(1, design_members(1, design, 1.0, &linked), size, &Stand::At(size.0 * 0.5, size.1 * 0.5), rows);
    if words { with_words(shape, SAMPLE_WORDS) } else { shape }
}

/// The group with `words` in the part that shows the field.
fn with_words(mut shape: Shape, words: &str) -> Shape {
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    for member in &mut members {
        if user_value(member, PART_ROW).as_deref() == Some(TAG_PART) {
            Arc::make_mut(member).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
        }
    }
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
    shape
}

/// The icon a style master's drawing shows, counted from 0: Traffic signal 1 shows its fourth, as the reference's master does, and every other set its first. The definition's member
/// copies the number, and a page's member sets its own.
fn shown_icon(style: &str) -> usize {
    if style == "Traffic signal 1" { 3 } else { 0 }
}

/// The drawing of an icon set: the shapes of the set's master of the `icon-sets` stencil in a group of its size, showing icon `number` (counted from 0).
fn icons(set: &'static MasterSpec, units: Units, number: usize) -> Result<Shape, Problem> {
    let mut scratch = Document::new_blank();
    let id = crate::stencil::ensure_master_in(&mut scratch, set, units)?;
    let master = scratch.master(id).ok_or_else(|| Problem::failed("the icon set's master is not there"))?;
    let (width, height) = set.size_in(units);
    let mut top = saved::empty_group(1, (width, height))?;
    let mut next = 2;
    for shape in master.shapes.iter().filter(|s| !s.del) {
        let mut copy = copy_of(shape, &mut next)?;
        for (cell, value) in [("PinX", width * 0.5), ("PinY", height * 0.5)] {
            saved::set_cell(&mut copy, cell, constant(&crate::stencil::number_text(value)).with_unit("IN"))?;
        }
        icon_set::follow_number(&mut copy, set, top.id, number)?;
        top.push_member(Arc::new(copy));
    }
    Ok(top)
}

/// The drawing of an icon set of DiaCraft's own (`own_sets`): its group, in a group of its size, showing icon `number` (counted from 0) as the top group's row says.
fn own_icons(set: &'static OwnSet, number: usize) -> Result<Shape, Problem> {
    let (width, height) = own_sets::size(1.0);
    let mut top = saved::empty_group(1, (width, height))?;
    let mut shape = set.instance(2, 1.0, &Stand::At(width * 0.5, height * 0.5))?;
    icon_set::follow_row(&mut shape, own_sets::DISPLAY_ROW, top.id, number)?;
    top.push_member(Arc::new(shape));
    Ok(top)
}

/// A copy of `shape` and everything inside it, numbered from `next` in document order, its formulas naming the copies. At most [`MAX_SHAPES`] shapes.
pub(super) fn copy_of(shape: &Shape, next: &mut u32) -> Result<Shape, Problem> {
    let mut map = HashMap::new();
    let mut count = 0;
    number(shape, *next, &mut count, &mut map, 0)?;
    rebuild(shape, &map, next)
}

/// Finds the id each shape of the copy gets.
fn number(shape: &Shape, first: u32, count: &mut usize, map: &mut HashMap<u32, u32>, depth: usize) -> Result<(), Problem> {
    // A member stands two levels down, and what it holds below that.
    if *count >= MAX_SHAPES || depth.saturating_add(2) >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("the master of the style holds too many shapes to copy"));
    }
    let id = u32::try_from(*count).ok().and_then(|n| first.checked_add(n)).ok_or_else(|| Problem::failed("no shape ids are left"))?;
    *count += 1;
    map.entry(shape.id).or_insert(id);
    for child in shape.children.iter().filter(|c| !c.del) {
        number(child, first, count, map, depth + 1)?;
    }
    Ok(())
}

/// The copy of a shape [`number`] has counted, so its depth and its count are within bounds.
fn rebuild(shape: &Shape, map: &HashMap<u32, u32>, next: &mut u32) -> Result<Shape, Problem> {
    let mut copy = shape.clone();
    copy.id = *next;
    *next = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left"))?;
    copy.sheet = remap_sheet(&shape.sheet, map, false);
    let mut children = Vec::new();
    for child in shape.children.iter().filter(|c| !c.del) {
        children.push(Arc::new(rebuild(child, map, next)?));
    }
    copy.edit_members(|list| *list = ShapeList::from_vec(children));
    Ok(copy)
}
