//! Undo and redo.

use std::collections::HashSet;

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{CommandSpec, can_redo, can_undo};
use crate::history::Selected;
use crate::{Result, Session, draw};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("edit.undo", "Undo", ["Edit"], Some("Cmd+Z"), "none", can_undo, undo),
        cmd!("edit.redo", "Redo", ["Edit"], Some("Cmd+Shift+Z"), "none", can_redo, redo),
    ]
}

/// Takes back the newest step → `{label}`, the step's name. A step of a Delete or a Cut answers `{label, selected, page}`: `selected` is what the command was given
/// that is on the page again, in its order, and `page` the page it worked on, for a frontend to select. No other step, and no redo, says what to select.
fn undo(s: &mut Session, _: &Value) -> Result<Value> {
    let (label, selected) = s.step_history("edit.undo", true)?;
    let mut out = json!({ "label": &*label });
    if let Some(selected) = selected {
        out["selected"] = json!(s.document().map_or_else(Vec::new, |doc| on_page_again(doc, &selected)));
        out["page"] = json!(selected.page);
    }
    Ok(out)
}

/// Puts again the step undo took back → `{label}`.
fn redo(s: &mut Session, _: &Value) -> Result<Value> {
    let (label, _) = s.step_history("edit.redo", false)?;
    Ok(json!({ "label": &*label }))
}

/// The `ID`s of `selected` that a shape of its page has, at any depth, in their order: one walk of the page for all of them. A page that cannot be walked has none.
fn on_page_again(doc: &Document, selected: &Selected) -> Vec<u32> {
    let wanted: HashSet<u32> = selected.ids.iter().copied().collect();
    let found = draw::find_named(doc, selected.page, &wanted).unwrap_or_default();
    selected.ids.iter().copied().filter(|id| found.contains_key(id)).collect()
}
