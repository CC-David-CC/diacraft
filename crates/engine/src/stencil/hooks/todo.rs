//! What the to-do lists do: a drop of a task list fills it with tasks, Change Bullet Style turns the
//! boxes of a list and of every task it holds, and the list's handle sets its width. The masters' figures are the family's
//! (`family_infographics/todo.rs`), which reads the heading's height here.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value as Json, json};

use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::draw::ties::{LIST_MEMBERS, Ties};
use crate::draw::{Follow, Problem, drop_shape_from, shape_frame};
use crate::sheetview::Target;
use crate::stencil::{builtin_stencil, number_text};

/// Change Bullet Style.
pub(in crate::stencil) const CHANGE_BULLETS: Handler = Handler { key: "change_bullet_style", word: "change_bullet_style", run: change_bullets };

/// The lists a drop fills: the list master, the master of its pending tasks and of its done ones (M12).
const LISTS: [(&str, &str, &str); 4] = [
    ("todo-list.task-list", "todo-list.task", "todo-list.task-2-marked"),
    ("todo-list.task-list-2", "todo-list.task", "todo-list.task-2-marked"),
    ("todo-list.task-list-3", "todo-list.task-2", "todo-list.task-2-marked"),
    ("todo-list.task-list-4", "todo-list.task", "todo-list.task-2-marked"),
];

/// How many done and pending tasks a drop of a list makes (M12: "3 Task 2 Marked, 4 Task").
const DONE: usize = 3;
const PENDING: usize = 4;

/// The heading of a list on paper, and the room round its tasks (M4, M12: `User.msvSDContainerMargin` 0.02 in), in inches.
pub(in crate::stencil) const HEADING: f64 = 0.2;
pub(in crate::stencil) const MARGIN: f64 = 0.02;

/// Whether a drop of the built-in master `id` makes more shapes than its own (a test that counts the shapes of one drop passes them over).
pub(super) fn fills_on_drop(id: &str) -> bool {
    LISTS.iter().any(|(list, ..)| *list == id)
}

/// A number a cell of the shape `id` works out to.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The drag law of a list's handle: the list's width where the handle is let go, at least a fifth of an inch.
pub(super) fn drag(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    if !master.starts_with("todo-list.") || !master.contains("task-list") || !matches!(row, "Resize" | "0" | "Row_1") {
        return None;
    }
    let width = number(doc, page, id, &CellAddr::direct("Width"))?;
    let new = (width + delta.0).max(0.2);
    Some(json!({"writes": [{"page": page, "id": id, "cell": "Width", "formula": format!("{} in", number_text(new))}]}))
}

/// A write of `User.BulletType` of the shape `id`.
fn bullet_write(page: u32, id: u32, kind: f64) -> Write {
    Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value"),
        text: number_text(kind),
        force: false,
    }
}

/// The members of the list `id`, in its order.
fn members(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return Vec::new() };
    doc.shape(&at).and_then(|s| Ties::of_shape(s)).map(|t| t.ids(LIST_MEMBERS)).unwrap_or_default().into_iter().filter(|m| *m != id).collect()
}

/// Whether the shape `id` has a `User.BulletType` row a write may change.
fn has_bullets(doc: &Document, page: u32, id: u32) -> bool {
    number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value")).is_some()
}

/// Change Bullet Style: the list's `User.BulletType` and every task's it holds, turned between square (0) and round (1), in one step.
fn change_bullets(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let now = number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value"))
        .ok_or_else(|| Problem::bad(format!("shape {id} is not a task list: it has no bullet style")))?;
    let next = if now == 1.0 { 0.0 } else { 1.0 };
    let mut writes = vec![bullet_write(page, id, next)];
    writes.extend(members(doc, page, id).into_iter().filter(|m| has_bullets(doc, page, *m)).map(|m| bullet_write(page, m, next)));
    apply(doc, &writes, true).map(|_| ())
}

/// After the drop of the master `master` as the shape `id` of `page`: the tasks of a list a drop fills, in words for the drop's answer; `None`
/// for any other master. `above` is the greatest `ID` of the page, which the new tasks' are above.
pub(super) fn on_drop(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Option<String>, Problem> {
    let Some((_, pending, done)) = LISTS.iter().find(|(list, ..)| *list == master) else { return Ok(None) };
    let masters = builtin_stencil("todo-list").map(|s| s.masters()).unwrap_or_default();
    let spec_of = |want: &str| masters.iter().find(|m| m.id == want).ok_or_else(|| Problem::failed(format!("no master {want}")));
    let (pending, done) = (spec_of(pending)?, spec_of(done)?);
    let own = masters.iter().find(|m| m.id == master).map_or(1.0, |m| m.height);
    let frame = shape_frame(doc, page, id).ok_or_else(|| Problem::failed(format!("page {page} has no shape {id}")))?;
    let scale = if own > 0.0 { frame.height / own } else { 1.0 };
    let (left, top) = (frame.pin_x - frame.width / 2.0, frame.pin_y + frame.height / 2.0);
    let bullets = number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value")).unwrap_or(0.0);
    let mut made = Vec::with_capacity(DONE + PENDING);
    let mut next = above.max(id);
    let mut offset = (HEADING) * scale;
    for k in 0..DONE + PENDING {
        let spec = if k < DONE { done } else { pending };
        let info = drop_shape_from(doc, page, spec, (left, top), next, Follow::Page, Some("todo-list"))?;
        next = next.max(info.id);
        let (x, y) = (left + MARGIN * scale + info.width / 2.0, top - offset - info.height / 2.0);
        crate::draw::move_shapes(doc, page, &[info.id], x - left, y - top)?;
        offset += info.height;
        made.push(info.id);
    }
    crate::draw::container::fill_list(doc, page, id, &made)?;
    let writes: Vec<Write> = made.iter().map(|m| bullet_write(page, *m, bullets)).collect();
    apply(doc, &writes, true)?;
    Ok(Some(format!("filled the task list with {} tasks", DONE + PENDING)))
}
