//! A field shows what the cell it reads is now, also where an edit changed that cell through the recalculation and not by writing it.
//!
//! The refresh of an edit's own shapes ([`super::refresh_changed`]) looks at the cells the edit **wrote**. A line glued to a shape that moves is written by no one: its ends read
//! the shape (`PAR(PNT(Sheet.2!Connections.X1, ...))`), the recalculation works them out, and its length, and the `Value` of the `Field` row that shows the length, from them. The row was right
//! and the text kept the number it had. So at the end of an edit, when every recalculation and every route of it is made, the shapes **whose `Field` rows the edit left with other cells, and
//! whose text does not show what those rows hold**, have their texts worked out again, in the edit's own undo step. A row the edit did not change shows what it showed, and its shape is not
//! looked at.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_calc::{Budget, saved_field_text};
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Resolver, SectionKey, Shape, ShapeList, ShapeRef, TextPart};

use super::super::Problem;
use super::super::settle::{CallScope, route_recalculated_on_within};
use super::super::sheet::changed_pages;
use super::{Env, MAX_FIELDS, MAX_FIELDS_PER_CALL, Scope, fld_count, refresh_within};

/// The most shapes whose fields one edit works out again when it ends, on all its pages. The fields of the others keep the text they had, for `text.update_fields`.
const MAX_FOLLOWED: usize = 10_000;

/// Works out again the texts of the fields whose rows `doc` holds with other cells than `before` did, the document as the edit found it, and routes again the connectors glued
/// to a shape that its new text resized.
///
/// **What it costs.** The rows are found by comparing what the edit copied ([`left_behind`]), and only their fields are worked out: an edit that changed the value of no field works none out and
/// makes no commit, however many shapes it moved. The fields, the commits of their texts and the routes share one budget of the evaluator's steps, at most [`MAX_FOLLOWED`] shapes are refreshed
/// and at most [`super::MAX_AUTO_FIELDS`] fields of a page are counted. A refresh that cannot be made within that budget leaves every text as it was, for `text.update_fields`, and is no refusal
/// of the edit.
pub(crate) fn follow_edit(before: &Document, doc: &mut Document) {
    let found = left_behind(before, doc);
    if found.is_empty() {
        return;
    }
    let was = doc.clone();
    if let Err(problem) = refresh_found(doc, &was, &found) {
        log::warn!("the fields an edit changed keep the text they had: {}", problem.message);
        *doc = was;
    }
}

/// The refresh of the shapes `found` and the routes it moves. `was` is `doc` as it is handed in.
fn refresh_found(doc: &mut Document, was: &Document, found: &[(u32, Vec<ShapeRef>)]) -> Result<(), Problem> {
    let _call = CallScope::enter();
    let mut steps = Budget::DEFAULT_STEPS;
    let mut updated = 0_usize;
    for (page, refs) in found {
        let done = refresh_within(doc, Scope::Refs(*page, refs), &Env::none(), false, Some(&mut steps))?;
        updated = updated.saturating_add(done.updated);
    }
    if updated == 0 {
        return Ok(());
    }
    let pages = changed_pages(was, doc);
    route_recalculated_on_within(doc, was, &pages, &mut steps)
}

/// The shapes of each page whose `Field` section holds other cells in `doc` than in `before` and whose own text does not show them ([`is_behind`]). **What is the same allocation in both is passed
/// over** (a page, a chunk of a list, a shape), so this reads what the edit copied and nothing else. A shape the edit made, and one it gave another master, is left out: its text is the command's
/// that made it.
fn left_behind(before: &Document, doc: &Document) -> Vec<(u32, Vec<ShapeRef>)> {
    let fields = SectionKey::new("Field", None);
    let mut out = Vec::new();
    let (mut left, mut fields_left) = (MAX_FOLLOWED, MAX_FIELDS_PER_CALL);
    let language = doc.props.language.as_deref();
    let mut resolver: Option<Resolver<'_>> = None;
    for id in changed_pages(before, doc) {
        let (Some(old), Some(new)) = (before.page(id), doc.page(id)) else { continue };
        let mut refs = Vec::new();
        compare(&old.shapes, &new.shapes, Owner::Page(id), &fields, &mut Vec::new(), &mut refs);
        if refs.is_empty() {
            continue;
        }
        let res = resolver.get_or_insert_with(|| Resolver::new(doc));
        refs.retain(|at| {
            let Some(shape) = doc.shape(at) else { return false };
            // A shape of more than [`MAX_FIELDS`] fields is skipped by every refresh.
            let count = fld_count(shape);
            if count > MAX_FIELDS.min(fields_left) {
                return false;
            }
            fields_left = fields_left.saturating_sub(count);
            is_behind(res, at, shape, language)
        });
        refs.truncate(left);
        left = left.saturating_sub(refs.len());
        if !refs.is_empty() {
            out.push((id, refs));
        }
    }
    out
}

/// Whether a field of the shape's own text shows other characters than its row holds: the row's `Value` as the edit left it, through the row's `Format`. A text the shape has from its master is
/// read from the rows and is never behind them, and a field whose value has no text keeps the one it has.
fn is_behind(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape, language: Option<&str>) -> bool {
    shape.text.iter().flat_map(|text| text.parts.iter()).any(|part| match part {
        TextPart::Fld { ix, text: shown } => saved_field_text(res, at, *ix, language).is_some_and(|now| now != shown.as_ref()),
        _ => false,
    })
}

/// [`left_behind`] for one list of shapes and their members, at most [`MAX_SHAPE_DEPTH`] deep. A shape is compared with the one in its place before when that has its `ID`, and else with the one
/// of its `ID` among the chunks the edit did not share (a shape taken out of a list, or put in another order, moves those after it).
fn compare(old: &ShapeList, new: &ShapeList, owner: Owner, fields: &SectionKey, path: &mut Vec<u32>, out: &mut Vec<ShapeRef>) {
    if old.is_same_list_as(new) || path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    let (was, now) = (old.chunk_arcs(), new.chunk_arcs());
    let mut elsewhere: Option<HashMap<u32, &Arc<Shape>>> = None;
    let mut place = 0_usize;
    for (k, chunk) in now.iter().enumerate() {
        let earlier = was.get(k);
        if !earlier.is_some_and(|e| Arc::ptr_eq(e, chunk)) {
            for (offset, shape) in chunk.iter().enumerate() {
                let found = match earlier.and_then(|e| e.get(offset)).filter(|e| e.id == shape.id) {
                    Some(here) => Some(here),
                    None => elsewhere.get_or_insert_with(|| by_id(was, now)).get(&shape.id).copied(),
                };
                let Some(earlier_shape) = found.filter(|e| !Arc::ptr_eq(e, shape)) else { continue };
                let Ok(step) = u32::try_from(place.saturating_add(offset)) else { return };
                path.push(step);
                if rows_differ(earlier_shape, shape, fields) {
                    out.push(ShapeRef { owner, path: path.clone() });
                }
                compare(&earlier_shape.children, &shape.children, owner, fields, path, out);
                path.pop();
            }
        }
        place = place.saturating_add(chunk.len());
    }
}

/// The shapes of the chunks of `was` that `now` does not hold in the same place, by `ID`: the first of two that have one `ID`.
fn by_id<'a>(was: &'a [Arc<Vec<Arc<Shape>>>], now: &[Arc<Vec<Arc<Shape>>>]) -> HashMap<u32, &'a Arc<Shape>> {
    let mut out = HashMap::new();
    for (k, chunk) in was.iter().enumerate() {
        if now.get(k).is_some_and(|n| Arc::ptr_eq(n, chunk)) {
            continue;
        }
        for shape in chunk.iter() {
            out.entry(shape.id).or_insert(shape);
        }
    }
    out
}

/// Whether the two copies of a shape, of one master, hold other `Field` rows.
fn rows_differ(was: &Shape, now: &Shape, fields: &SectionKey) -> bool {
    if was.master != now.master || was.master_shape != now.master_shape || was.del != now.del || Arc::ptr_eq(&was.sheet, &now.sheet) {
        return false;
    }
    match (was.sheet.section(fields), now.sheet.section(fields)) {
        (Some(a), Some(b)) => !Arc::ptr_eq(a, b) && a.rows != b.rows,
        (None, Some(_)) => true,
        // No row of its own: nothing the edit worked out for the shape is left to show.
        (_, None) => false,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_doc::{Cell, Row, Section, Text, TextPart, Value};
    use diacraft_testkit::build::{DocBuilder, PageBuilder};

    use super::*;

    /// A shape with a field that shows `shown` and whose row holds `formula` and its value `value`.
    fn with_field(id: u32, formula: &str, value: &str, shown: &str) -> Shape {
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert("Value".into(), Cell::with_formula(formula, Some(Value::from_text(value))));
        row.cells.insert("Format".into(), Cell::constant(Value::from_text("esc(0)")).with_unit("STR"));
        let mut section = Section::new("Field", None);
        section.rows.push(Arc::new(row));
        let mut shape = Shape::new(id);
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(shown) }], ..Text::default() }));
        shape
    }

    /// A drawing of one page that holds `shapes`.
    fn page_of(shapes: Vec<Shape>) -> Document {
        let mut doc = DocBuilder::new().page(1, PageBuilder::new()).build();
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
        doc
    }

    /// Puts `to` in the place of the shape `at` (a path) of page 1.
    fn change(doc: &mut Document, at: &[u32], to: impl FnOnce(&mut Shape)) {
        to(crate::draw::shape_mut(doc, 1, at).unwrap());
    }

    fn set_value(shape: &mut Shape, value: &str) {
        let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Field", None)).unwrap();
        let row = Arc::make_mut(section.rows.iter_mut().next().unwrap());
        row.cells.insert("Value".into(), Cell::with_formula("2*1", Some(Value::from_text(value))));
    }

    fn paths(before: &Document, doc: &Document) -> Vec<Vec<u32>> {
        left_behind(before, doc).into_iter().flat_map(|(_, refs)| refs).map(|at| at.path).collect()
    }

    fn shown(doc: &Document, at: &[u32]) -> String {
        let shape = doc.shape(&ShapeRef { owner: Owner::Page(1), path: at.to_vec() }).unwrap();
        match shape.text.as_ref().unwrap().parts.first() {
            Some(TextPart::Fld { text, .. }) => text.to_string(),
            other => panic!("no field: {other:?}"),
        }
    }

    /// 200 shapes are four chunks: the rows that changed are found wherever they are, and no other shape is, whatever else of it the edit wrote.
    #[test]
    fn the_shapes_whose_field_rows_changed_are_found_and_no_other_is() {
        let before = page_of((1..=200).map(|id| with_field(id, "2*1", "1", "1")).collect());
        assert!(left_behind(&before, &before).is_empty());
        let mut doc = before.clone();
        for n in 0..200 {
            change(&mut doc, &[n], |shape| {
                Arc::make_mut(&mut shape.sheet).cells.insert("PinX".into(), Cell::constant(Value::from_text("7")));
            });
        }
        assert!(left_behind(&before, &doc).is_empty(), "a move changes no row of a field");
        for n in [3, 64, 199] {
            change(&mut doc, &[n], |shape| set_value(shape, "2"));
        }
        assert_eq!(paths(&before, &doc), [[3], [64], [199]]);
    }

    /// An edit that wrote a row and its text together, or a command that has refreshed the field already, is left as it is: the text shows what the row holds.
    #[test]
    fn a_text_that_shows_what_its_row_holds_is_not_behind_whatever_the_formula_gives() {
        let before = page_of(vec![with_field(1, "2*1", "1", "1"), with_field(2, "2*1", "1", "1")]);
        let mut doc = page_of(vec![with_field(1, "2*1", "7", "7"), with_field(2, "2*1", "7", "1")]);
        assert_eq!(paths(&before, &doc), [[1]]);
        follow_edit(&before, &mut doc);
        assert_eq!((shown(&doc, &[0]), shown(&doc, &[1])), ("7".to_owned(), "2".to_owned()));
    }

    /// The work of an edit that changed the rows of more shapes than it may refresh is bounded: the first of them are refreshed.
    #[test]
    fn an_edit_refreshes_the_first_10000_shapes_whose_rows_it_changed() {
        let count = u32::try_from(MAX_FOLLOWED).unwrap() + 5;
        let before = page_of((1..=count).map(|id| with_field(id, "2*1", "1", "1")).collect());
        let after = page_of((1..=count).map(|id| with_field(id, "2*1", "2", "1")).collect());
        let found = paths(&before, &after);
        assert_eq!((found.len(), found.last()), (MAX_FOLLOWED, Some(&vec![count - 6])));
    }

    /// A shape that is at another place in its list is compared with itself, and one the edit made is not compared.
    #[test]
    fn a_shape_is_found_by_its_id_where_the_list_changed_and_a_new_one_is_left_to_the_command_that_made_it() {
        let before = page_of((1..=130).map(|id| with_field(id, "2*1", "1", "1")).collect());
        let mut doc = before.clone();
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.remove(0);
        assert!(left_behind(&before, &doc).is_empty(), "the shapes after the one taken out are what they were");
        change(&mut doc, &[0], |shape| set_value(shape, "2"));
        change(&mut doc, &[100], |shape| set_value(shape, "2"));
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).push_shape(Arc::new(with_field(900, "2*1", "2", "1")));
        assert_eq!(paths(&before, &doc), [[0], [100]]);
    }

    /// The members of a group are looked at, at any depth, and a shape that was given another master is not.
    #[test]
    fn a_member_is_found_in_its_group_and_a_shape_of_another_master_is_not() {
        let group = |id: u32, member: Shape| Shape { children: ShapeList::from_vec(vec![Arc::new(member)]), ..Shape::new(id) };
        let before = page_of(vec![group(1, group(2, with_field(3, "2*1", "1", "1"))), with_field(4, "2*1", "1", "1")]);
        let mut doc = before.clone();
        change(&mut doc, &[0, 0, 0], |shape| set_value(shape, "2"));
        change(&mut doc, &[1], |shape| {
            set_value(shape, "2");
            shape.master = Some(9);
        });
        assert_eq!(paths(&before, &doc), [vec![0, 0, 0]]);
        follow_edit(&before, &mut doc);
        assert_eq!(shown(&doc, &[0, 0, 0]), "2");
        assert_eq!(shown(&doc, &[1]), "1");
    }
}
