//! The data graphics of a drawing as the gallery's tile menu changes them: [`rename`], [`duplicate`] and [`delete`].
//! The commands are `data_graphic.rename`, `data_graphic.duplicate` and `data_graphic.delete` (`cmd/data_graphic_definitions.rs`).
//!
//! * Our rule (the census read the menu's entries, not their rules). A data graphic is renamed in place: its master keeps its place and `UniqueID`, and the shapes that use it
//!   name it by that `UniqueID`, so they follow. A name another master has is refused, in any letter case; the same name in another letter case is a rename.
//! * The census: the copy of "Data Graphic" was "Data Graphic.15". A copy has the items and settings of the data graphic and no shape. Its name is the name
//!   given, else the data graphic's name, a dot and the number the new master takes (`definition::numbered`); a name that ends in a dot and digits loses them first (not read: kept as for shapes).
//! * Our rule, the owner's question (a). Delete takes the graphic off every shape that uses it, on every page, as `data_graphic.remove` does (the shapes and
//!   their data stay, a Color by Value shape gets its colours back), and then takes the data graphic out of the drawing. The masters of its styles stay. It is one function,
//!   [`free_of_users`], so that a rule that refuses a data graphic in use is a change of that function.

use std::sync::Arc;

use diacraft_doc::{Document, Master, SheetRef};

use super::definition::{self, check_name, is_definition};
use super::{remove, saved};
use crate::draw::Problem;
use crate::draw::layers::{self, Locks};
use crate::draw::scan::Named;
use crate::draw::worked::Worked;
use crate::error::shown;

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Where in the masters the data graphic called `name` is, in any letter case.
fn index_of(doc: &Document, name: &str) -> Option<usize> {
    doc.masters.iter().position(|m| is_definition(m) && saved::name_of(m).is_some_and(|n| same_name(n, name)))
}

fn missing(name: &str) -> Problem {
    Problem::failed(format!("there is no data graphic called `{}`", shown(name)))
}

/// Whether a master other than the one at `except` has `name`, in any letter case.
fn taken(doc: &Document, name: &str, except: Option<usize>) -> bool {
    doc.masters.iter().enumerate().any(|(at, m)| Some(at) != except && [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, name)))
}

/// Renames the data graphic `from` to `to`. → the name it has now, `None` when it had that name already.
pub fn rename(doc: &mut Document, from: &str, to: &str) -> Result<Option<String>, Problem> {
    check_name(to).map_err(Problem::bad)?;
    let at = index_of(doc, from).ok_or_else(|| missing(from))?;
    let master = doc.masters.get(at).map(Arc::clone).ok_or_else(|| missing(from))?;
    if saved::name_of(&master) == Some(to) {
        return Ok(None);
    }
    if taken(doc, to, Some(at)) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", shown(to))));
    }
    let mut renamed = Master::clone(&master);
    renamed.name = Some(Arc::from(to));
    renamed.name_u = Some(Arc::from(to));
    doc.masters.set(at, Arc::new(renamed)).map_err(|_| missing(from))?;
    Ok(Some(to.to_owned()))
}

/// The name a copy of `from` takes: its name with the number of the new master, `<name>.<n>`. A name that ends in `.<digits>` is a copy's already, and loses them first,
/// as a copied shape's name does.
fn copy_name(doc: &Document, from: &str) -> String {
    let base = from
        .rsplit_once('.')
        .filter(|(base, digits)| !base.is_empty() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .map_or(from, |(base, _)| base);
    definition::numbered(doc, base)
}

/// Makes a copy of the data graphic `from`. → its name.
pub fn duplicate(doc: &mut Document, from: &str, to: Option<&str>) -> Result<String, Problem> {
    let mut copy = definition::find(doc, from).ok_or_else(|| missing(from))?;
    let name = to.map_or_else(|| copy_name(doc, &copy.name), str::to_owned);
    check_name(&name).map_err(Problem::bad)?;
    if taken(doc, &name, None) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", shown(&name))));
    }
    copy.name.clone_from(&name);
    definition::put(doc, copy)?;
    Ok(name)
}

/// The shapes of each page that use the data graphic `name`, by page, in document order.
pub fn users_of(doc: &Document, name: &str) -> Result<Vec<(u32, Vec<u32>)>, Problem> {
    let mut found = Vec::new();
    for page in doc.pages.iter().map(|p| p.id) {
        let ids: Vec<u32> = definition::hosts_on(doc, page, None)?.into_iter().filter(|h| same_name(&h.definition, name)).map(|h| h.shape).collect();
        if !ids.is_empty() {
            found.push((page, ids));
        }
    }
    Ok(found)
}

/// The first of `ids` that is on a locked layer of the page, if any.
fn first_locked(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<u32>, Problem> {
    if !layers::has_locked_layer(doc, page) {
        return Ok(None);
    }
    let at = Named::of(doc, page, ids.iter().copied())?;
    let worked = Worked::new(doc);
    let mut locks = Locks::default();
    for id in ids {
        let Some(place) = at.get(*id) else { continue };
        let Some(shape) = doc.shape(place) else { continue };
        if locks.of(&worked, page, shape, || SheetRef::Shape(place.clone()))?.is_some() {
            return Ok(Some(*id));
        }
    }
    Ok(None)
}

/// What Delete does to the shapes that use the data graphic: the graphic comes off each of them. A shape on a locked layer is not changed: it refuses the delete, in words.
/// → how many shapes had it. **This is the one place that says what a data graphic in use means for Delete.**
fn free_of_users(doc: &mut Document, name: &str) -> Result<usize, Problem> {
    let users = users_of(doc, name)?;
    for (page, ids) in &users {
        if let Some(id) = first_locked(doc, *page, ids)? {
            return Err(Problem::failed(format!("shape {id} on page {page} uses the data graphic and is on a locked layer: unlock it first")));
        }
    }
    let mut count = 0_usize;
    for (page, ids) in &users {
        count = count.saturating_add(remove(doc, *page, ids)?.shapes.len());
    }
    Ok(count)
}

/// What [`delete`] did.
#[derive(Debug)]
pub struct Deleted {
    /// The data graphic's name, as the drawing spelled it.
    pub name: String,
    /// How many shapes had it, which no longer do.
    pub shapes: usize,
}

/// Deletes the data graphic `name`.
pub fn delete(doc: &mut Document, name: &str) -> Result<Deleted, Problem> {
    let found = definition::find(doc, name).ok_or_else(|| missing(name))?;
    let shapes = free_of_users(doc, &found.name)?;
    let at = index_of(doc, &found.name).ok_or_else(|| missing(name))?;
    doc.masters.remove(at).ok_or_else(|| missing(name))?;
    Ok(Deleted { name: found.name, shapes })
}
