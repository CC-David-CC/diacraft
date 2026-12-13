//! The answers of the routes of the locks (the rules are in `draw/protect.rs`): the shapes a lock made a route pass over are listed under
//! `locked`, with the words that say why under `says`, as `shape.move` lists the shapes its move locks held.
//!
//! **The answer form** (owner ruling, 2026-12-05 12:13 UTC: "Error only if nothing changed"), built here once: a command a lock refuses whole, so that nothing
//! changed, fails in the lock's words ([`refused_whole`], [`held_whole`], [`on_locked_layer`]); one refused in part, the rest done, answers `Ok` ([`note`]); one that
//! changes nothing and that no lock passed anything over is no refusal. Each is asked inside the command's own edit, so that the failure puts the (empty) edit back.

use serde_json::{Value, json};

use crate::Session;
use crate::draw::move_lock::{Held, held_words};
use crate::draw::protect::{self, CLEAR_LOCK, Lock, Passed, passed_words, refusal};
use crate::error::{EngineError, Result, failed};

/// Adds to the answer `out` the shapes a lock made the route pass over: their `ID`s under `locked`, and why under `says` (`done` is what was not done to them: "deleted").
/// Nothing is added when none was.
pub(super) fn note(passed: &[Passed], done: &str, out: &mut Value) {
    if passed.is_empty() {
        return;
    }
    if let Some(map) = out.as_object_mut() {
        map.insert("locked".to_owned(), json!(passed.iter().map(|p| p.id).collect::<Vec<u32>>()));
        if let Some(words) = passed_words(passed, done) {
            map.insert("says".to_owned(), Value::String(words));
        }
    }
}

/// Adds to the answer `out` of a delete or a cut the shapes to select after, under `selected` (`draw::protect::Deletable::select_after`). Nothing is added when there is none.
pub(super) fn note_selected(select: &[u32], out: &mut Value) {
    if select.is_empty() {
        return;
    }
    if let Some(map) = out.as_object_mut() {
        map.insert("selected".to_owned(), json!(select));
    }
}

/// The refusal of the command `cmd` every shape of which a lock made it pass over, in the words of [`note`].
pub(super) fn refuse(cmd: &str, passed: &[Passed], done: &str) -> EngineError {
    refusal(passed, done).into_engine(cmd)
}

/// [`refuse`] when the command changed nothing and a lock passed a shape over.
pub(super) fn refused_whole(cmd: &str, changed: bool, passed: &[Passed], done: &str) -> Result<()> {
    if changed || passed.is_empty() { Ok(()) } else { Err(refuse(cmd, passed, done)) }
}

/// [`refused_whole`] for the shapes a move's locks held, in the words of [`held_words`].
pub(super) fn held_whole(cmd: &str, changed: bool, held: &[Held]) -> Result<()> {
    match held_words(held) {
        Some(words) if !changed => Err(failed(cmd, format!("{words}{CLEAR_LOCK}"))),
        _ => Ok(()),
    }
}

/// The words of a command that a locked layer refused whole: `left` says what it left ("2 matches are in shapes"), `done` what was not done ("replaced"). A layer is not
/// cleared in the Protection dialog, so the words say what to unlock.
pub(super) fn on_locked_layer(left: &str, done: &str) -> String {
    format!("{left} on a locked layer, so nothing was {done}: unlock the layer first")
}

/// "shape 3 is" or "shapes 3, 4 are", at most five named and the rest counted: the shapes a locked layer left out of a layout.
pub(super) fn shapes_are(ids: &[u32]) -> String {
    const NAMED: usize = 5;
    let named: Vec<String> = ids.iter().take(NAMED).map(u32::to_string).collect();
    let more = ids.len().saturating_sub(NAMED);
    let tail = if more > 0 { format!(" and {more} more") } else { String::new() };
    if ids.len() == 1 { format!("shape {} is", named.join(", ")) } else { format!("shapes {}{tail} are", named.join(", ")) }
}

/// The shapes `ids` named on `page` that `lock` leaves to the command `cmd`, and the ones it passes over (`draw::protect::split_own`); when every shape named is passed over, the
/// refusal in words (`done`: "formatted").
pub(super) fn free_of(s: &Session, page: u32, ids: &[u32], lock: Lock, cmd: &str, done: &str) -> Result<(Vec<u32>, Vec<Passed>)> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let (free, passed) = protect::split_own(doc, page, ids, lock).map_err(|problem| problem.into_engine(cmd))?;
    if free.is_empty() && !passed.is_empty() {
        return Err(refuse(cmd, &passed, done));
    }
    Ok((free, passed))
}

/// [`free_of`] for a format command: a shape with `LockFormat` is not formatted, a group with it neither (nor its members through it).
pub(super) fn formattable(s: &Session, page: u32, ids: &[u32], cmd: &str) -> Result<(Vec<u32>, Vec<Passed>)> {
    free_of(s, page, ids, Lock::Format, cmd, "formatted")
}
