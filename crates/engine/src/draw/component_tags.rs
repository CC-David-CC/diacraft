//! **A component's tag takes the next number of its letter, a valve's does not** (and its siblings). A component of
//! a process diagram holds its tag in `User.PEComponentTag` (the class's letter, a hyphen and a number: `V-0` on the master, 0 meaning not numbered) and the number alone in
//! `User.PETagNumber`. The specs say every component shows a number and that DiaCraft gives a tag per drawing, and not which number, so the rule is ours.
//!
//! * Our rule: a component that arrives on a page, by a drop, a paste or a duplicate, keeps a number that no other shape of the drawing holds, and takes otherwise the number
//!   after the highest one its letter has in the drawing (`E-1`, `E-2`, ...; `P-`, `I-` and `S-` each count apart). **A valve (the letter `V`) is not numbered**: the census read every valve, dropped,
//!   pasted or duplicated, at `V-0`, so a valve keeps the tag its master or its source gives it (`V-0` for a stock valve, `V-3` for a copy of `V-3`). The census read no other letter as
//!   un-numbered, and they stay numbered. A tag that is a formula or has another form is a person's or a file's own, and is left. Opening a file numbers nothing.
//!
//! This is the one place the rule lives: `draw::shapes::drop_shape_from` calls it for a drop, `draw::clipboard::paste_shapes` for a paste and a duplicate (a split connector is one),
//! `draw::clipboard::transfer_shapes` for a move or copy to another page (a move has left its numbers free), and `stencil::drop_opened` for a drop from a stencil file.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, MAX_SHAPE_DEPTH, Owner, Resolver, RowKey, Shape, ShapeList, ShapeRef, SheetRef, Value};

use super::{Problem, require_shape_indexed, write_cells};

/// The row that holds a component's tag.
const TAG: &str = "PEComponentTag";
/// The letter of a valve's tag, which no arrival numbers.
const VALVE: &str = "V";
/// The row that holds the tag's number alone.
const NUMBER: &str = "PETagNumber";
/// The most shapes the search for the numbers taken reads, and the most one arrival brings: a drawing is a person's, and no search goes past it.
const MAX_SHAPES: usize = 200_000;
/// The most letters a tag starts with.
const MAX_LETTERS: usize = 4;
/// The highest number a tag takes: the longest one [`parse`] reads back.
const MAX_NUMBER: u32 = 999_999_999;

/// A tag: the class's letter and the number.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Tag {
    letter: String,
    number: u32,
}

/// `text` as a tag: one to [`MAX_LETTERS`] capital letters, a hyphen and a number of at most nine digits.
fn parse(text: &str) -> Option<Tag> {
    let (letter, number) = text.trim().split_once('-')?;
    let letters = (1..=MAX_LETTERS).contains(&letter.len()) && letter.bytes().all(|b| b.is_ascii_uppercase());
    let digits = (1..=9).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit());
    if !(letters && digits) {
        return None;
    }
    Some(Tag { letter: letter.to_owned(), number: number.parse().ok()? })
}

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

/// The `Value` of the `User` row `row` of the shape at `at`, its own or its master's, and whether it is a formula's; `None` for a row the shape does not have.
fn held(res: &Resolver<'_>, at: &ShapeRef, row: &str) -> Option<(String, bool)> {
    let found = res.resolve(&SheetRef::Shape(at.clone()), &user(row))?;
    let text = found.value.cell?.value.as_ref()?.text().to_owned();
    let formula = found.formula.cell.is_some_and(|c| c.formula.text().is_some());
    Some((text, formula))
}

/// The tag of the shape at `at` when it is one the rule may write: both rows are there, neither is a formula's, and it is no valve's.
fn own_tag(res: &Resolver<'_>, at: &ShapeRef) -> Option<Tag> {
    let (tag, tag_formula) = held(res, at, TAG)?;
    let (_, number_formula) = held(res, at, NUMBER)?;
    if tag_formula || number_formula {
        return None;
    }
    parse(&tag).filter(|tag| tag.letter != VALVE)
}

/// Every shape of `list` and its members, depth first, each with where it is; at most [`MAX_SHAPES`] of them, a deleted-member marker none.
fn walk(page: u32, list: &ShapeList, left: &mut usize, mut each: impl FnMut(&ShapeRef, &Shape)) {
    let mut stack: Vec<(&ShapeList, usize)> = vec![(list, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        if shape.del {
            continue;
        }
        let Some(rest) = left.checked_sub(1) else { return };
        *left = rest;
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        each(&ShapeRef { owner: Owner::Page(page), path: path.clone() }, shape);
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
}

/// What an arrival brought.
#[derive(Default)]
struct Arriving {
    /// The components, in the order given, each with its tag as it stands.
    components: Vec<(ShapeRef, Tag)>,
    /// The id of every shape that came, members too.
    members: HashSet<u32>,
}

/// The shapes `ids` of page `page` and their members.
fn arriving(doc: &Document, page: u32, ids: &[u32]) -> Result<Arriving, Problem> {
    let res = Resolver::new(doc);
    let mut came = Arriving::default();
    let mut left = MAX_SHAPES;
    for id in ids {
        let at = require_shape_indexed(doc, page, *id)?;
        let Some(top) = doc.shape(&at) else { continue };
        came.members.insert(top.id);
        if let Some(tag) = own_tag(&res, &at) {
            came.components.push((at.clone(), tag));
        }
        walk(page, &top.children, &mut left, |inner, shape| {
            let mut path = at.path.clone();
            path.extend_from_slice(&inner.path);
            let inside = ShapeRef { owner: Owner::Page(page), path };
            came.members.insert(shape.id);
            if let Some(tag) = own_tag(&res, &inside) {
                came.components.push((inside, tag));
            }
        });
    }
    Ok(came)
}

/// The numbers each letter has in the drawing, but for the shapes `but` of page `page`.
fn taken(doc: &Document, page: u32, but: &HashSet<u32>) -> HashMap<String, HashSet<u32>> {
    let res = Resolver::new(doc);
    let mut out: HashMap<String, HashSet<u32>> = HashMap::new();
    let mut left = MAX_SHAPES;
    for sheet in doc.pages.iter() {
        walk(sheet.id, &sheet.shapes, &mut left, |at, shape| {
            if sheet.id == page && but.contains(&shape.id) {
                return;
            }
            if let Some(tag) = held(&res, at, TAG).and_then(|(text, _)| parse(&text))
                && tag.number > 0
            {
                out.entry(tag.letter).or_default().insert(tag.number);
            }
        });
    }
    out
}

/// The shapes `ids` of page `page` have just arrived, by a drop or as copies: each component among them and their members whose number is 0, or is held by another shape of the drawing,
/// takes the next number of its letter. Part of the edit that brought them.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let Arriving { components, members } = arriving(doc, page, ids)?;
    if components.is_empty() {
        return Ok(());
    }
    let mut numbers = taken(doc, page, &members);
    let mut highest: HashMap<String, u32> = numbers.iter().map(|(letter, held)| (letter.clone(), held.iter().copied().max().unwrap_or(0))).collect();
    // Every number that is free is kept before a new one is given, so that no new number takes one that came along.
    let mut wanting = Vec::new();
    for (at, tag) in components {
        if tag.number > 0 && numbers.entry(tag.letter.clone()).or_default().insert(tag.number) {
            let top = highest.entry(tag.letter).or_insert(0);
            *top = (*top).max(tag.number);
        } else {
            wanting.push((at, tag));
        }
    }
    let mut writes = Vec::new();
    for (at, tag) in wanting {
        let top = highest.entry(tag.letter.clone()).or_insert(0);
        // The last number a tag can show is not passed: such a copy keeps the tag it came with.
        let Some(next) = top.checked_add(1).filter(|n| *n <= MAX_NUMBER) else { continue };
        *top = next;
        let sheet = SheetRef::Shape(at);
        let number = Cell::constant(Value::from_text(&next.to_string()));
        let words = Cell::constant(Value::from_text(&format!("{}-{next}", tag.letter))).with_unit("STR");
        writes.push((sheet.clone(), user(NUMBER), CellEdit::Cell(number)));
        writes.push((sheet, user(TAG), CellEdit::Cell(words)));
    }
    if writes.is_empty() { Ok(()) } else { write_cells(doc, writes) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_is_capital_letters_a_hyphen_and_a_number() {
        let tag = |letter: &str, number| Some(Tag { letter: letter.to_owned(), number });
        assert_eq!(parse("V-0"), tag("V", 0));
        assert_eq!(parse(" E-12 "), tag("E", 12));
        assert_eq!(parse("ABCD-999999999"), tag("ABCD", 999_999_999));
        for other in ["", "-1", "V-", "V1", "v-1", "V-1a", "V- 1", "V--1", "ABCDE-1", "V-1000000000", "HV-101-A", "\u{c9}-1"] {
            assert_eq!(parse(other), None, "{other:?}");
        }
    }
}
