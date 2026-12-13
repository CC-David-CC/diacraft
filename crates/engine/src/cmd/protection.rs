//! Developer › Shape Design › Protection (owner ruling 2026-11-30: a person can set the Protection locks): `shape.protection` reads the 25 locks of each shape and
//! `shape.protect` sets and clears them, in one undo step. The rules are in `draw/protection.rs`; the window's dialog only gathers the boxes and sends one
//! `shape.protect` (`ui-egui/src/protection_dialog.rs`).

use crate::json_object;
use diacraft_sort::SharedSort as _;
use serde_json::{Value, json};

use super::params::{optional_whole, page_for, required_ids};
use super::{CommandSpec, has_document};
use crate::Session;
use crate::draw::protection::{self, Lock};
use crate::error::{Result, bad, failed, shown};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.protection",
            "Show Protection",
            ["Developer", "Shape Design"],
            None,
            "ids: array of whole numbers, the shapes to describe, up to 4096; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            protection
        ),
        cmd!(
            "shape.protect",
            "Protection",
            ["Developer", "Shape Design"],
            None,
            "ids: array of whole numbers, the shapes to set, up to 4096; \
             locks: object, each key a lock and each value true (locked) or false (free), at least one: width, height, aspect, move_x, move_y, rotate, begin, end, text_edit, \
             format, select, delete, from_group_format, replace, theme_colors, theme_effects, theme_fonts, theme_connectors, theme_index (the Protection dialog's boxes), \
             calc_wh, crop, cust_prop, group, variation and vtx_edit, or the name of the lock's cell (LockWidth). A lock a shape reads already is not written, and a guarded one is kept \
             and named in the answer; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            protect
        ),
    ]
}

fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    page_for(doc, named, ids, cmd)
}

/// The words of every lock, for an answer that refuses a key.
fn every_word() -> String {
    Lock::ALL.iter().map(|l| l.word()).collect::<Vec<_>>().join(", ")
}

/// The locks a call asks for, in the order of [`Lock::ALL`], each once.
fn asked_locks(p: &Value, cmd: &str) -> Result<Vec<(Lock, bool)>> {
    let Some(Value::Object(map)) = p.get("locks") else {
        return Err(bad(cmd, "`locks` must be an object whose keys are locks and whose values are true or false"));
    };
    if map.is_empty() {
        return Err(bad(cmd, "`locks` must name at least one lock"));
    }
    let mut asked: Vec<(Lock, bool)> = Vec::with_capacity(map.len().min(Lock::ALL.len()));
    for (key, value) in map {
        let lock = Lock::from_key(key).ok_or_else(|| bad(cmd, format!("`{}` is no lock; the locks are {}", shown(key), every_word())))?;
        let on = value.as_bool().ok_or_else(|| bad(cmd, format!("the lock `{}` must be true or false", lock.word())))?;
        if let Some(seen) = asked.iter().find(|(l, _)| *l == lock) {
            if seen.1 != on {
                return Err(bad(cmd, format!("the lock `{}` is named twice, once true and once false", lock.word())));
            }
            continue;
        }
        asked.push((lock, on));
    }
    // The order of the enum is the order of `Lock::ALL`.
    asked.shared_sort_by_key(|(lock, _)| *lock);
    Ok(asked)
}

/// Describes shapes → `{page, shapes: [{id, locks: {width: true|false, ...}}]}`: each of the 25 locks, on when its value is not 0.
fn protection(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.protection";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let shapes = protection::shape_locks(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
    let shapes: Vec<Value> = shapes
        .iter()
        .map(|shape| {
            let locks = json_object(Lock::ALL.iter().map(|lock| (lock.word().to_owned(), json!(shape.is_on(*lock)))));
            json!({"id": shape.id, "locks": locks})
        })
        .collect();
    Ok(json!({"page": page, "shapes": shapes}))
}

/// Sets and clears locks → `{page, changed, guarded: [{id, lock}]}`: how many shapes were written, and the locks kept because they are guarded. One undo step, "Protection",
/// when anything was written.
fn protect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.protect";
    let ids = required_ids(p, "ids", ID)?;
    let change = asked_locks(p, ID)?;
    let page = target_page(s, p, &ids, ID)?;
    s.edit_if("Protection", |doc| {
        let done = protection::protect(doc, page, &ids, &change).map_err(|e| e.into_engine(ID))?;
        let guarded: Vec<Value> = done.guarded.iter().map(|g| json!({"id": g.id, "lock": g.lock.word()})).collect();
        Ok((json!({"page": page, "changed": done.changed, "guarded": guarded}), done.changed > 0))
    })
}
