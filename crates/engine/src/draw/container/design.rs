//! A design on a container: making a container of a design, putting a design on a container that has another look and taking it off
//! again. The drawing of each design is `stencil::container::designs`; what moves between the shapes here is the heading's words and their formatting.
//!
//! * The words move with the look. A container of an older style holds its heading as its own text; a design holds it on its title member. A change between the two moves the
//!   text, its fields, its `Character`, `Paragraph` and `Tabs` rows and the text cells a person set (margins, background, direction), and nothing else of the person's is written. The design's ink
//!   goes on the rows that have no colour of their own or the old design's, and goes with the design when it is taken off, so a colour a person chose stays. The heading's alignment is the style's, as
//!   it is between older styles. A heading with a field that reads the container's own cells is refused a design in words, since the field would read the title member's after the move; a design's title
//!   with a field that reads the title's own cells is refused an older style the same way.
//! * What a change replaces. A change to a design, or from one, draws the members again: what a person changed on a drawn member (its fill, its line) is replaced, as a style
//!   replaces a container's own look. The members keep their `ID`s where the new look has a part for them (the title always does), a member that goes is unglued, and the members a person's own
//!   shapes are (none the program makes) stay. A group that holds such a shape is not made an older style, which would take the shape with it.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, Owner, RowKey, Section, Shape, ShapeList, ShapeRef, ShapeType, SheetRef, Text, TextPart, Value,
};
use diacraft_formula::{Expr, parse};

use crate::draw::shapes::unglue_connectors;
use crate::draw::text_edit::shows_something;
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::designs::{self, Design, PART_ROW, Parts, TITLE_PART, UNIT_INCHES};
use crate::stencil::container::{HEADING_ROW, STYLE_ROW, Side, StyleSpec, look};

/// The most members a design makes: the caps of a page and the budgets count them.
pub const MAX_DESIGN_MEMBERS: usize = 16;

/// The sections that make a heading's text and its look.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Field", "Tabs"];

/// The cells of a text a person sets, which move with it.
const TEXT_CELLS: [&str; 10] = [
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "TextBkgnd",
    "TextBkgndTrans",
    "TextDirection",
    "DefaultTabStop",
    "HideText",
    "LockTextEdit",
];

/// The cells of a container's own look, which a design takes away.
const LOOK_CELLS: [&str; 15] = [
    "FillPattern",
    "FillForegnd",
    "LinePattern",
    "LineColor",
    "LineWeight",
    "VerticalAlign",
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtAngle",
    "FillBkgnd",
    "FillGradientEnabled",
];

/// The design a container's own style row names, if it names one.
pub(crate) fn design_of(shape: &Shape) -> Option<&'static Design> {
    user_text(shape, STYLE_ROW).and_then(|id| designs::find(id.trim()))
}

/// The text of a `User` row a shape holds itself.
fn user_text(shape: &Shape, name: &str) -> Option<String> {
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = user.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The part of the design a member is, if it is one.
fn part_of(shape: &Shape) -> Option<String> {
    user_text(shape, PART_ROW)
}

/// The drawn members the design container `shape` holds, which a change to a design takes the places of ([`apply`]). 0 for a shape that is no design's.
pub(super) fn drawn_members(shape: &Shape) -> usize {
    if shape.kind != ShapeType::Group || design_of(shape).is_none() {
        return 0;
    }
    shape.children.iter().filter(|member| part_of(member).is_some()).count()
}

/// The place among the members of the design container `shape` of the member that holds its words.
pub(super) fn title_place(shape: &Shape) -> Option<usize> {
    shape.children.iter().enumerate().filter(|(_, m)| part_of(m).as_deref() == Some(TITLE_PART)).map(|(n, _)| n).next_back()
}

/// The `ID` of the title member of the design container `id` at the top of page `page`: `None` for any other shape.
pub fn title_member(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let at = crate::draw::page_index::find_shape(doc, page, id).filter(|at| at.path.len() == 1)?;
    let shape = doc.shape(&at)?;
    if shape.kind != ShapeType::Group || design_of(shape).is_none() {
        return None;
    }
    title_place(shape).and_then(|n| shape.children.get(n)).map(|m| m.id)
}

/// The words of a container's heading, wherever they are, and what formats them.
#[derive(Default)]
struct Words {
    text: Option<Arc<Text>>,
    text_sections: Vec<Arc<Section>>,
    cells: Vec<(CellName, Cell)>,
}

impl Words {
    /// What `holder` holds of a heading. Cells that are `design`'s own defaults are left out, so that the next look says its own.
    fn of(holder: &Shape, design: Option<&Design>) -> Words {
        let text_sections = holder.sheet.sections.iter().filter(|s| TEXT_SECTIONS.contains(&s.name.as_str())).cloned().collect();
        let cells = TEXT_CELLS
            .iter()
            .filter_map(|name| holder.sheet.cell(name).map(|c| (CellName::new(name), c.clone())))
            .filter(|(name, cell)| design.is_none_or(|d| !is_default(d, name.as_str(), cell)))
            .collect();
        Words { text: holder.text.clone(), text_sections, cells }
    }
}

/// Whether the cell holds a formula of its own, which a person wrote: a design writes constants.
fn has_formula(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Local(_))
}

/// Whether a text cell of a title member holds what the design `d` gave it.
fn is_default(d: &Design, name: &str, cell: &Cell) -> bool {
    if has_formula(cell) {
        return false;
    }
    let want = match name {
        "LeftMargin" | "RightMargin" => d.padding * UNIT_INCHES,
        "TopMargin" | "BottomMargin" => 0.0,
        _ => return false,
    };
    cell.value.as_ref().and_then(Value::number).is_some_and(|n| (n - want).abs() < 1.0e-9)
}

/// Whether a field of the heading reads a cell of the shape that holds it: a reference with no sheet before it.
fn reads_own_cell(formula: &str) -> bool {
    let Ok(tree) = parse(formula).ast else { return true };
    let mut stack: Vec<&Expr> = vec![&tree];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                if r.qualifiers.is_empty() {
                    return true;
                }
            }
            Expr::Call(c) => stack.extend(c.args.iter().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    false
}

/// Refuses a change that draws the members of the design container `shape` again while a drawn member holds words of its own (typed on it after a second click picked it), which the change would
/// take away. The title member's words move with the look.
pub(super) fn check_member_words(shape: &Shape) -> Result<(), Problem> {
    let wordy = shape
        .children
        .iter()
        .find(|member| part_of(member).is_some_and(|part| part != TITLE_PART) && member.text.as_deref().is_some_and(|t| shows_something(&t.parts)));
    match wordy {
        Some(member) => Err(Problem::failed(format!(
            "shape {} is a drawn member of the container and holds words of its own, which a change of the look would take away: put them on the title or take them off first",
            member.id
        ))),
        None => Ok(()),
    }
}

/// Whether a field of the heading `holder` holds reads a cell of `holder`.
fn holds_a_field_reading_its_own_cells(holder: &Shape) -> bool {
    holder
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Field")
        .flat_map(|s| s.rows.iter())
        .any(|row| row.cells.get("Value").and_then(|c| c.formula.text()).is_some_and(reads_own_cell))
}

/// Refuses to move the heading of the container `shape` (`ID` `id`) onto a title member when one of its fields reads the container's own cells.
pub(super) fn check_fields(shape: &Shape, id: u32) -> Result<(), Problem> {
    if holds_a_field_reading_its_own_cells(shape) {
        return Err(Problem::failed(format!(
            "container {id}'s heading holds a field that reads the container's own cells, which a design would move to its title: change the field, or choose an older container style"
        )));
    }
    Ok(())
}

/// Refuses to move the heading of the design container `shape` (`ID` `id`) off its title member onto the container when one of its fields reads the title's own cells: the
/// older style the container takes would have the field read the container's.
pub(super) fn check_title_fields(shape: &Shape, id: u32) -> Result<(), Problem> {
    if title_place(shape).and_then(|n| shape.children.get(n)).is_some_and(|title| holds_a_field_reading_its_own_cells(title)) {
        return Err(Problem::failed(format!(
            "container {id}'s heading holds a field that reads the title's own cells, which an older style would move to the container: change the field, or choose a design"
        )));
    }
    Ok(())
}

/// Puts the colour of a look on the `Character` rows of the heading `holder` holds: a row with no colour, or with the colour of the design `old`, takes the colour of the design `new`, and loses it
/// when there is no new design. A colour a person chose stays, and so does a formula, whatever it gives: a design writes its ink as a constant. A heading with no rows of its own (a container a file
/// holds) gets the design's ink on a bold first row.
fn recolour(holder: &mut Shape, old: Option<&Design>, new: Option<&Design>) -> Result<(), Problem> {
    let old_ink = old.map(|d| designs::ink_hex(d.ink));
    // A row's key, the colour it holds, and whether a formula of its own gives it.
    let rows: Vec<(RowKey, Option<String>, bool)> = holder
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Character")
        .flat_map(|s| s.rows.iter())
        .filter_map(|r| {
            let cell = r.cells.get("Color");
            let colour = cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase());
            r.key("Character").map(|key| (key, colour, cell.is_some_and(has_formula)))
        })
        .collect();
    let at = |key: RowKey, cell: &str| CellAddr::in_row("Character", None, key, cell);
    let failed = |e: diacraft_doc::DocError| Problem::failed(e.to_string());
    let mut counted = holder.counted_sheet();
    if rows.is_empty() {
        if let Some(d) = new {
            counted.set_cell(&at(RowKey::Ix(0), "Style"), Cell::constant(Value::from_text("1"))).map_err(failed)?;
            counted.set_cell(&at(RowKey::Ix(0), "Color"), designs::ink_cell(d.ink)).map_err(failed)?;
        }
        return Ok(());
    }
    for (key, colour, formula) in rows {
        if formula || (colour.is_some() && colour != old_ink) {
            continue;
        }
        match new {
            Some(d) => {
                counted.set_cell(&at(key, "Color"), designs::ink_cell(d.ink)).map_err(failed)?;
            }
            None if old_ink.is_some() => {
                counted.remove_cell(&at(key, "Color"));
            }
            None => {}
        }
    }
    Ok(())
}

/// Sets `HorzAlign` of the first paragraph row of the heading `holder` holds to `align`, as a style does.
fn realign(holder: &mut Shape, align: u8) -> Result<(), Problem> {
    let at = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign");
    let cell = Cell::constant(Value::from_text(&align.to_string()));
    holder.counted_sheet().set_cell(&at, cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// Puts the words on `holder`: the text, the sections in place of the holder's (at the same places, so that a look drawn again is the look it was), and the cells.
fn wear(holder: &mut Shape, words: Words) {
    holder.text = words.text;
    let mut counted = holder.counted_sheet();
    let names: HashSet<String> = words.text_sections.iter().map(|s| s.name.as_str().to_owned()).collect();
    let place = counted.sheet.sections.iter().position(|s| names.contains(s.name.as_str())).unwrap_or(counted.sheet.sections.len());
    counted.retain_sections(|s| !names.contains(s.name.as_str()));
    let place = place.min(counted.sheet.sections.len());
    for (n, section) in words.text_sections.into_iter().enumerate() {
        counted.insert_section(place + n, section);
    }
    for (name, cell) in words.cells {
        // A cell this model refuses (none of these names is one) is left as the look made it.
        let _ = counted.set_cell(&CellAddr::direct(name.as_str()), cell);
    }
}

/// Works the formulas of the members of the new container at `at` out, so that their saved values are the evaluator's, as every later edit leaves them (a change of look drawn again is then the
/// look it was).
pub(super) fn work_out(doc: &mut Document, page: u32, at: usize) -> Result<(), Problem> {
    let place = |n: usize| u32::try_from(n).map_err(|_| Problem::failed("a shape's place is out of range"));
    let group = ShapeRef { owner: Owner::Page(page), path: vec![place(at)?] };
    let mut to_work_out: Vec<(SheetRef, CellAddr)> = Vec::new();
    if let Some(shape) = doc.shape(&group) {
        for (n, member) in shape.children.iter().enumerate() {
            let at = group.child(place(n)?);
            let formulas = crate::draw::remap::cells(&member.sheet).into_iter().filter(|(_, c)| matches!(c.formula, FormulaSlot::Local(_)));
            to_work_out.extend(formulas.map(|(addr, _)| (SheetRef::Shape(at.clone()), addr)));
        }
    }
    crate::draw::settle::settle_cells(doc, page, to_work_out)
}

/// `ID`s for new members: above every `ID` of the page and the session's mark.
pub(super) struct Ids {
    last: u32,
}

impl Ids {
    pub(super) fn above(last: u32) -> Ids {
        Ids { last }
    }

    /// The highest `ID` given.
    pub(super) fn highest(&self) -> u32 {
        self.last
    }

    fn next(&mut self) -> Result<u32, Problem> {
        self.last = self.last.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        Ok(self.last)
    }
}

/// A new container of a design, empty: the group `parts.group`, its members drawn with `ID`s from `ids`, and `heading` on its title member.
pub(super) fn new_container(parts: &Parts<'_>, centre: (f64, f64), margin: f64, resize: u8, heading: &str, ids: &mut Ids) -> Result<Shape, Problem> {
    let names = designs::part_names(parts.design);
    let mut taken = Vec::with_capacity(names.len());
    for _ in &names {
        taken.push(ids.next()?);
    }
    let mut members = designs::members(&Parts { ids: &taken, ..*parts });
    if !heading.is_empty()
        && let Some(title) = members.last_mut()
    {
        title.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(heading))], ..Default::default() }));
    }
    let sheet = designs::group_sheet(parts.design, parts.side, parts.size, centre, margin, resize);
    let children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children, ..Shape::new(parts.group) })
}

/// What a design is put on or taken off: the container's place in the page's list, its `ID`, its size and the heading's side it will have.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub page: u32,
    pub at: usize,
    pub id: u32,
    pub size: (f64, f64),
    pub side: Side,
    /// Drawing units to a paper inch.
    pub scale: f64,
}

/// The members of the design container `container` that are not parts of a design: a person's own.
fn own_members(container: &Shape) -> Vec<Arc<Shape>> {
    container.children.iter().filter(|m| part_of(m).is_none()).cloned().collect()
}

/// Puts the design `design` on the container at `place`, drawing its members again.
pub(super) fn apply(doc: &mut Document, place: Place, design: &'static Design, ids: &mut Ids) -> Result<(), Problem> {
    let index = u32::try_from(place.at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let path = ShapeRef { owner: Owner::Page(place.page), path: vec![index] };
    let old = doc.shape(&path).ok_or_else(|| Problem::failed("a shape went away"))?;
    // Whether the container reads the page's theme now: the members drawn again follow it only then.
    let themed = crate::theme::reads_theme_style(doc, old);
    let old_design = design_of(old).filter(|_| old.kind == ShapeType::Group);
    let title = old_design.and(title_place(old)).and_then(|n| old.children.get(n));
    let holder = title.map_or(old, |t| t);
    let words = Words::of(holder, old_design);
    // The members that go: the ones of the old design.
    let old_parts: Vec<(String, u32)> = old.children.iter().filter_map(|m| part_of(m).map(|p| (p, m.id))).collect();
    let kept: Vec<Arc<Shape>> = if old_design.is_some() { own_members(old) } else { Vec::new() };
    let layers = old.sheet.cell("LayerMember").cloned();
    let names = designs::part_names(design);
    // The title keeps its `ID`, and the other parts take the old ones in order; the parts past them take new ones.
    let old_title = old_parts.iter().rev().find(|(p, _)| p == TITLE_PART).map(|(_, id)| *id);
    let mut spare = old_parts.iter().filter(|(_, id)| Some(*id) != old_title).map(|(_, id)| *id);
    let mut taken: Vec<u32> = Vec::with_capacity(names.len());
    for name in &names {
        let id = if *name == TITLE_PART { old_title } else { spare.next() };
        taken.push(match id {
            Some(id) => id,
            None => ids.next()?,
        });
    }
    let used: HashSet<u32> = taken.iter().copied().collect();
    let gone: BTreeSet<u32> = old_parts.iter().map(|(_, id)| *id).filter(|id| !used.contains(id)).collect();
    let mut members = designs::members(&Parts { design, group: place.id, side: place.side, size: place.size, scale: place.scale, ids: &taken });
    if let Some(title) = members.last_mut() {
        wear(title, words);
        recolour(title, old_design, Some(design))?;
        realign(title, design.align)?;
    }
    if let Some(layers) = &layers {
        for member in &mut members {
            member.counted_sheet().set_cell(&CellAddr::direct("LayerMember"), layers.clone()).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    // The parts from the back, a person's own members over them, and the title last.
    let title = members.pop();
    let mut children: Vec<Arc<Shape>> = members.into_iter().map(Arc::new).collect();
    children.extend(kept);
    children.extend(title.map(Arc::new));
    unglue_gone(doc, place.page, &gone)?;
    let shape = shape_mut(doc, place.page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    shape.kind = ShapeType::Group;
    shape.edit_members(|list| *list = ShapeList::from_vec(children));
    shape.text = None;
    let mut counted = shape.counted_sheet();
    for name in LOOK_CELLS.iter().chain(&TEXT_CELLS) {
        counted.remove_cell(&CellAddr::direct(name));
    }
    counted.retain_sections(|s| s.name.as_str() != "Geometry" && !TEXT_SECTIONS.contains(&s.name.as_str()));
    let mut group = std::collections::BTreeMap::new();
    designs::group_cells(&mut group);
    for (name, cell) in group {
        counted.set_cell(&CellAddr::direct(name.as_str()), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    set_rows(shape, design.id, place.side)?;
    // The members drawn again follow the page's theme where the container did, as its own did when it was added (their inks are their own). A change of design is no new shape, so Apply
    // Theme to New Shapes has no say.
    if themed { crate::theme::follow_page_theme(doc, place.page, place.id) } else { Ok(()) }
}

/// Takes the design off the container at `place` and puts the older style `style` on it, one shape again. `band` is the older style's strip.
pub(super) fn remove(doc: &mut Document, place: Place, style: &'static StyleSpec, band: f64) -> Result<(), Problem> {
    let index = u32::try_from(place.at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let path = ShapeRef { owner: Owner::Page(place.page), path: vec![index] };
    let old = doc.shape(&path).ok_or_else(|| Problem::failed("a shape went away"))?;
    let design = design_of(old);
    if !own_members(old).is_empty() {
        return Err(Problem::failed(format!(
            "container {} holds shapes of its own as members of its group, which an older style would take with it: take them out of the group first, or choose a design",
            place.id
        )));
    }
    let title = title_place(old).and_then(|n| old.children.get(n));
    let mut words = title.map_or_else(Words::default, |t| Words::of(t, design));
    let gone: BTreeSet<u32> = old.children.iter().map(|m| m.id).collect();
    let new = look(style, place.side, place.size, band);
    // The heading takes the older style's text rows where it holds none of its own.
    let held: HashSet<String> = words.text_sections.iter().map(|s| s.name.as_str().to_owned()).collect();
    words.text_sections.extend(new.text_sections.into_iter().filter(|s| !held.contains(s.name.as_str())).map(Arc::new));
    unglue_gone(doc, place.page, &gone)?;
    let shape = shape_mut(doc, place.page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    shape.kind = ShapeType::Shape;
    shape.edit_members(|list| *list = ShapeList::default());
    {
        let mut counted = shape.counted_sheet();
        for name in ["SelectMode", "IsTextEditTarget"] {
            counted.remove_cell(&CellAddr::direct(name));
        }
        for (name, cell) in new.cells {
            counted.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        // The geometry goes where a container's is: before its text rows.
        for (n, section) in new.geometry.into_iter().enumerate() {
            counted.insert_section(n, Arc::new(section));
        }
    }
    wear(shape, words);
    recolour(shape, design, None)?;
    realign(shape, u8::from(style.centred))?;
    set_rows(shape, style.id, place.side)
}

/// Writes the style and the heading's side in a container's settings.
fn set_rows(shape: &mut Shape, style: &str, side: Side) -> Result<(), Problem> {
    let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let text = Cell::with_formula(&format!("\"{style}\""), Some(Value::from_text(style))).with_unit("STR");
    let number = Cell::constant(Value::from_text(&side.number().to_string()));
    let mut counted = shape.counted_sheet();
    counted.set_cell(&row(STYLE_ROW), text).map_err(|e| Problem::failed(e.to_string()))?;
    counted.set_cell(&row(HEADING_ROW), number).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// Takes out the glue and the comments of the members `gone`, which are about to go.
fn unglue_gone(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    if gone.is_empty() {
        return Ok(());
    }
    unglue_connectors(doc, page, gone)?;
    if let Some(p) = crate::draw::page_mut(doc, page) {
        let kept = p.connects.iter().filter(|c| !gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet)).cloned().collect();
        p.connects = diacraft_doc::Connects::from_vec(kept);
    }
    if !doc.comments.is_empty() {
        doc.comments.remove_shapes(page, gone);
    }
    crate::draw::data_linking::forget_shapes(doc, page, gone);
    Ok(())
}

/// The side the heading of a container takes when its style changes from `old` (`None` for an older style) to `new` (`None` too): the side it is on, unless that is the old look's own, which gives way
/// to the new look's own.
pub(super) fn side_after(now: Side, old: Option<&Design>, new: Option<&Design>) -> Side {
    let own = |d: Option<&Design>| d.map_or(Side::Top, |d| d.side);
    if now == own(old) { own(new) } else { now }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_field_reads_its_own_cells_when_a_reference_has_no_sheet_before_it() {
        for own in ["Width", "Prop.Cost", "ROUND(Height*2,1)", "User.x+1", "NOW()+Width", "not a formula ("] {
            assert!(reads_own_cell(own), "{own}");
        }
        for other in ["NOW()", "PAGENUMBER()", "Sheet.4!Width", "ThePage!PageWidth", "TheDoc!User.x", "\"Width\""] {
            assert!(!reads_own_cell(other), "{other}");
        }
    }

    #[test]
    fn a_heading_side_follows_the_looks_own_side_and_keeps_a_chosen_one() {
        let left = designs::find("reed-sleeve");
        let top = designs::find("marsh-header");
        assert_eq!(side_after(Side::Top, None, left), Side::Left);
        assert_eq!(side_after(Side::Left, left, None), Side::Top);
        assert_eq!(side_after(Side::Left, left, top), Side::Top);
        assert_eq!(side_after(Side::Bottom, None, left), Side::Bottom);
        assert_eq!(side_after(Side::Right, left, top), Side::Right);
        assert_eq!(side_after(Side::Top, left, top), Side::Top);
        assert_eq!(side_after(Side::Top, None, None), Side::Top);
    }
}
