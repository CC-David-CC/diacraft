//! **The shadow a shape shows, as the file says it**. Another program reads only the style a shape names, so `draw:shadow` and the attributes beside it say what the
//! shape shows after its master, its style sheet and its page's default, and not only what the shape's own cells hold. ODF has no inner shadow: one is written hidden whatever gives its type.
//!
//! **How.** The style is made from a copy of the sheet with the shown cells put over it ([`shown`]). A cell of the six the attributes stand for ([`SHADOW_CELLS`]) that is not the shape's own
//! as written is then no cell "written natively": DiaCraft's data carries the shape's own value, or says the shape has none ([`unsay`]), so that DiaCraft reads its file back as it was. Each
//! such item is stamped with the shadow the markup says ([`crate::ext::fingerprint::shadow_fp`]), so that a shadow another program edits wins.
//!
//! **A save into a file** writes an edit of a shape's shadow the same way ([`edit`]), and makes DiaCraft's data of the six cells anew against the shadow the style says afterwards ([`restate`],
//! [`stamp`]). A shape whose shadow cells did not change is left as the file has it.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, OdfShape, Owner, Page, Resolver, ShapeList, ShapeRef, Sheet, SheetRef, Source,
    Value,
};

use super::stylemap::{CellVal, GRAPHIC, Op, StyleEdit, Val, ops_for, static_cell};
use crate::ext::fingerprint::{Key, SHADOW_CELLS, shadow_fp};
use crate::ext::names::Gone;
use crate::ext::native::Display;
use crate::ext::payload::Tier2;
use crate::read::names::Ns;
use crate::read::units;

/// A rounded whole number of a cell's value, 0 for none and for a value that is no number a type could be.
fn whole(value: Option<f64>) -> i64 {
    value.filter(|n| n.is_finite() && n.abs() < 1.0e9).map_or(0, |n| n.round() as i64)
}

/// The sheet the shadow of the shape at `at` of the document `res` reads is written from: `own` (the sheet being written) with the shadow it shows put over it. `own` itself when the shape shows no
/// shadow, and when the shadow is as an `.odg` the shape came from said it, which the writer then writes again ([`super::held`]).
///
/// What is put over it: `ShdwPattern`, `ShdwForegnd` (a palette number as its colour), `ShdwForegndTrans`, `ShapeShdwBlur` and the two offsets where the shape holds none and another program
/// would not read them for itself (below); `ShapeShdwType` 3 where the shown shadow is inner and the shape's own cell does not say so, with the pattern, so that the shadow is hidden; and,
/// where the shape's type is the page's default (`ShapeShdwType` 0), the page's offsets, whatever the shape holds.
///
/// **What another program reads for itself** is what a style sheet the shape is linked to gives: the sheet is the parent of the shape's style in the file. The root style is no parent, so its
/// cells are put over the sheet, but for a shape of an `.odg`, whose root is the file's own default style. A master's cell is never read for itself.
///
/// `res` is the caller's: it keeps the maps of the masters and the style sheets, so that a page of many shapes builds them once.
pub(crate) fn shown<'s>(res: &Resolver<'_>, at: &ShapeRef, own: &'s Sheet) -> Cow<'s, Sheet> {
    let doc = res.document();
    let shape = res.shape(at);
    if shape.is_some_and(|shape| super::held::shadow_held(shape, own)) {
        return Cow::Borrowed(own);
    }
    let of_a_file = shape.and_then(|shape| shape.ext.get()).is_some_and(|data| data.odf != OdfShape::default());
    let sheet_ref = SheetRef::Shape(at.clone());
    // What the shape reads with no cell of its own: its master's cell, or a style sheet's.
    let found = |name: &str| res.resolve_or_root(&sheet_ref, &CellAddr::direct(name)).map(|r| r.value);
    let inherited = |name: &str| -> Option<Value> { found(name)?.cell?.value.clone() };
    // The same, but for what another program reads for itself.
    let unsaid = |name: &str| -> Option<Value> {
        let found = found(name)?;
        match found.source {
            Source::Style { id, .. } if id != 0 || of_a_file => None,
            _ => found.cell?.value.clone(),
        }
    };
    let value = |name: &str| -> Option<Value> {
        match own.cells.get(name) {
            Some(cell) => cell.value.clone(),
            None => inherited(name),
        }
    };
    let number = |name: &str| value(name).and_then(|v| v.number());
    // No value is the default 0, no shadow; a value that is no number (a theme's marker) is a shadow.
    if value("ShdwPattern").is_none_or(|v| v.number() == Some(0.0)) {
        return Cow::Borrowed(own);
    }
    let own_type = whole(number("ShapeShdwType"));
    let page = match at.owner {
        Owner::Page(id) => res.page(id).map(|page| &page.sheet),
        Owner::Master(_) => None,
    };
    let of_page = |name: &str| page.and_then(|sheet| sheet.cells.get(name)).and_then(|c| c.value.as_ref()?.number());
    let inner = if own_type == 0 { whole(of_page("ShdwType")) == 3 } else { own_type == 3 };
    let mut over: Vec<(&str, Value)> = Vec::new();
    for name in ["ShdwPattern", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwBlur"] {
        if own.cells.contains_key(name) {
            continue;
        }
        // An inner shadow is hidden by the shape's own style, whatever gives the pattern.
        let given = if inner && name == "ShdwPattern" { inherited(name) } else { unsaid(name) };
        let Some(found) = given else { continue };
        let found = if name == "ShdwForegnd" { colour_of(doc, &found) } else { Some(found) };
        if let Some(found) = found {
            over.push((name, found));
        }
    }
    if inner
        && own.cells.get("ShapeShdwType").and_then(|c| c.value.as_ref()?.number()) != Some(3.0)
        && let Some(three) = Value::from_number(3.0)
    {
        over.push(("ShapeShdwType", three));
    }
    for (name, page_name) in [("ShapeShdwOffsetX", "ShdwOffsetX"), ("ShapeShdwOffsetY", "ShdwOffsetY")] {
        let offset = if own_type == 0 {
            page_offset(own.cells.get(name), of_page(page_name), number(name))
        } else if own.cells.contains_key(name) {
            None
        } else {
            unsaid(name)
        };
        if let Some(offset) = offset {
            over.push((name, offset));
        }
    }
    if over.is_empty() {
        return Cow::Borrowed(own);
    }
    let mut sheet = own.clone();
    for (name, value) in over {
        put(&mut sheet, name, value);
    }
    Cow::Owned(sheet)
}

/// The offset to put over the sheet of a shape whose type is the page's default, `held` being the shape's own cell, `page` the page's offset and `shows` the one the shape reads: the page's, 0
/// where the page holds none. `None` where the shape's own cell says it already, and for a shape and a page that say nothing of an offset.
fn page_offset(held: Option<&Cell>, page: Option<f64>, shows: Option<f64>) -> Option<Value> {
    let wanted = page.or(shows.map(|_| 0.0))?;
    if held.and_then(|c| c.value.as_ref()?.number()) == Some(wanted) {
        return None;
    }
    Value::from_number(wanted)
}

/// Puts the constant `value` in the cell `name` of a sheet the writer made to write from. A sheet that holds all the cells it may takes no more, and the style says no more.
fn put(sheet: &mut Sheet, name: &str, value: Value) {
    let _ = sheet.set_cell(&CellAddr::direct(name), Cell::constant(value));
}

/// A colour cell's value as the colour the file writes, in lower case: its `#rrggbb` text, or the colour a number of the palette names. `None` for any other value.
fn colour_of(doc: &Document, value: &Value) -> Option<Value> {
    if super::stylemap::is_colour(value.text()) {
        return Some(Value::from_text(&value.text().to_ascii_lowercase()));
    }
    let index = value.number().filter(|n| n.fract() == 0.0 && (0.0..1.0e6).contains(n))?;
    let colour = doc.color(index as i64)?;
    Some(Value::from_text(&format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b)))
}

/// What the attribute `local` of the style `ops` make says: the last value written to it, `None` for an attribute not written or taken out.
fn said<'o>(ops: &'o [Op], local: &str) -> Option<&'o Val> {
    ops.iter().rev().find(|o| o.prop == GRAPHIC && o.ns == Ns::Draw && o.local == local).map(|o| &o.val).filter(|v| **v != Val::Remove)
}

/// The cells the reader makes of the shadow attributes `ops` write: what the fingerprints of the carried items stand for.
pub(crate) fn markup_cells(ops: &[Op]) -> Sheet {
    let text = |local: &str| match said(ops, local) {
        Some(Val::Text(t)) => Some(t.as_str()),
        _ => None,
    };
    let length = |local: &str| match said(ops, local) {
        Some(Val::Length(inches)) => Some(*inches),
        Some(Val::Text(t)) => units::length(t).map(|l| l.inches),
        _ => None,
    };
    let pattern = match text("shadow") {
        Some("visible") => Some(1.0),
        Some("hidden") => Some(0.0),
        _ => None,
    };
    let numbers = [
        ("ShdwPattern", pattern),
        ("ShapeShdwType", pattern.filter(|p| *p == 1.0)),
        ("ShdwForegndTrans", text("shadow-opacity").and_then(units::percent).map(|p| (1.0 - p / 100.0).clamp(0.0, 1.0))),
        ("ShapeShdwOffsetX", length("shadow-offset-x")),
        // The file's y runs down the page and the cell's up.
        ("ShapeShdwOffsetY", length("shadow-offset-y").map(|y| -y)),
    ];
    let mut sheet = Sheet::default();
    for (name, number) in numbers {
        if let Some(value) = number.and_then(Value::from_number) {
            put(&mut sheet, name, value);
        }
    }
    if let Some(colour) = text("shadow-color") {
        put(&mut sheet, "ShdwForegnd", Value::from_text(colour));
    }
    sheet
}

/// After a style is made from the sheet [`shown`] gave: takes out of `names` (the cells written natively) each of the six that is not the shape's own as it was written, so that DiaCraft's data
/// carries the shape's own value; has a cell the markup gives and the shape does not hold said to be gone (`Display::adds`); and keeps what the markup says, for the stamps.
pub(crate) fn unsay(own: &Sheet, shown: &Sheet, ops: &[Op], names: &mut Vec<&'static str>, display: &mut Display) {
    let markup = markup_cells(ops);
    for name in SHADOW_CELLS {
        if own.cells.get(name) == shown.cells.get(name) {
            continue;
        }
        names.retain(|n| *n != name);
        if !own.cells.contains_key(name) && markup.cells.contains_key(name) && !display.adds.contains(&name) {
            display.adds.push(name);
        }
    }
    display.shadow = Some(Box::new(markup));
}

/// Whether the cells that say a shape's shadow differ between the file's sheet and the model's.
pub(crate) fn differs(old: &Sheet, new: &Sheet) -> bool {
    SHADOW_CELLS.iter().any(|name| old.cells.get(*name) != new.cells.get(*name))
}

/// What an edit of a shape of the file writes of its shadow, `shown` being what [`shown`] gives for the model's sheet: the style cells say what the shape shows now, an inner shadow hidden.
/// A cell neither the shape nor what it inherits holds any more is taken out of the style; a value no attribute can say leaves the attribute as it is.
pub(crate) fn edit(old: &Sheet, shown: &Sheet, style: &mut StyleEdit) {
    let inner = super::fx::inner_shadow(shown) && super::fx::shadow_on(shown);
    style.changes.retain(|(c, _)| !SHADOW_CELLS.contains(c));
    for name in SHADOW_CELLS {
        // The type has no attribute of its own: a visible shadow says 1, and DiaCraft's data says the rest.
        let Some(cell) = static_cell(name).filter(|c| *c != "ShapeShdwType") else { continue };
        match shown.cells.get(name) {
            Some(_) if name == "ShdwPattern" && inner => style.changes.push((cell, Some(super::fx::hidden_shadow()))),
            Some(held) => {
                if let Some(value) = CellVal::of(held).ok().or_else(|| CellVal::cached(held)) {
                    style.changes.push((cell, Some(value)));
                }
            }
            None if old.cells.contains_key(name) => style.changes.push((cell, None)),
            None => {}
        }
    }
    style.shadow_visible = Some(style.changes.iter().any(|(c, v)| *c == "ShdwPattern" && v.as_ref().and_then(|v| v.number) == Some(1.0)));
    let unsaid: Vec<&'static str> =
        style.changes.iter().filter(|(c, v)| SHADOW_CELLS.contains(c) && ops_for(c, v.as_ref(), style).is_err()).map(|(c, _)| *c).collect();
    style.changes.retain(|(c, _)| !unsaid.contains(c));
}

/// Whether a read of the markup's cell `read` gives the model's cell `have`: a plain constant of the same number, or of the same colour.
fn reads_as(have: &Cell, read: &Cell) -> bool {
    if have.formula != FormulaSlot::Absent || have.error.is_some() || !have.raw.is_empty() || have.extra.is_some() {
        return false;
    }
    let (Some(a), Some(b)) = (have.value.as_ref(), read.value.as_ref()) else { return false };
    match (a.number(), b.number()) {
        (Some(a), Some(b)) => (a - b).abs() <= 1e-9,
        _ => a.text().eq_ignore_ascii_case(b.text()),
    }
}

/// Whether a style that says `markup` leaves anything of the model's six cells for DiaCraft's data to say ([`restate`]): a shape with no data of DiaCraft's is given none otherwise.
pub(crate) fn needs_data(model: &Sheet, markup: &Sheet) -> bool {
    SHADOW_CELLS.iter().any(|name| match (model.cells.get(*name), markup.cells.get(*name)) {
        (Some(have), Some(read)) => !reads_as(have, read),
        (have, read) => have.is_some() || read.is_some(),
    })
}

/// Makes DiaCraft's items for the six cells anew, for a style that says `markup` ([`markup_cells`]) after an edit: each carries the model's cell, says the model has none, or is not needed
/// because the markup says what the model holds.
pub(crate) fn restate(t: &mut Tier2, model: &Sheet, markup: &Sheet) {
    t.cells.retain(|name, _| !SHADOW_CELLS.contains(&name.as_str()));
    t.gone.retain(|g| !matches!(g, Gone::Cell(n) if SHADOW_CELLS.contains(&n.as_str())));
    for name in SHADOW_CELLS {
        match (model.cells.get(name), markup.cells.get(name)) {
            (Some(have), Some(read)) if reads_as(have, read) => {}
            (Some(have), _) => {
                t.cells.insert(CellName::new(name), have.clone());
            }
            (None, Some(_)) => t.gone.push(Gone::Cell(name.to_owned())),
            (None, None) => {}
        }
    }
}

/// Stamps every item of the six cells with the shadow the style says, and takes out the stamp of a cell that has none.
pub(crate) fn stamp(t: &mut Tier2, markup: &Sheet) {
    for name in SHADOW_CELLS {
        let attr = Key::Cell(name.to_owned()).attr();
        if t.cells.contains_key(name) || t.gone.iter().any(|g| matches!(g, Gone::Cell(n) if n == name)) {
            t.fps.insert(attr, shadow_fp(name, markup).text());
        } else {
            t.fps.remove(&attr);
        }
    }
}

/// Where the shapes of one page are, by `ID`: made by one walk of the page the first time a shape is asked for.
#[derive(Default)]
pub(crate) struct Places(OnceCell<HashMap<u32, Vec<u32>>>);

impl Places {
    /// The first shape of `page` with the `ID` `id`.
    pub(crate) fn at(&self, page: &Page, id: u32) -> Option<ShapeRef> {
        let paths = self.0.get_or_init(|| {
            let mut paths = HashMap::new();
            let mut lists: Vec<(&ShapeList, Vec<u32>)> = vec![(&page.shapes, Vec::new())];
            while let Some((list, above)) = lists.pop() {
                for (at, shape) in (0u32..).zip(list.iter()) {
                    let mut path = above.clone();
                    path.push(at);
                    if !shape.children.is_empty() && path.len() < MAX_SHAPE_DEPTH {
                        lists.push((&shape.children, path.clone()));
                    }
                    paths.entry(shape.id).or_insert(path);
                }
            }
            paths
        });
        paths.get(&id).map(|path| ShapeRef { owner: Owner::Page(page.id), path: path.clone() })
    }
}
