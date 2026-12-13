//! The clipboard: copy, cut, paste and duplicate, and Paste as Hyperlink's link. The rules are in `draw/clipboard.rs` and
//! `docs/editing-commands.md` (to **3**). The clipboard is the session's; the system clipboard is the window's business, which hands the session
//! what it holds in the shapes format (`Session::receive_clipboard`) before a paste. `text.copy` answers what a copy of selected label text
//! offers (to **5**, `formatting/copy.rs`).
//!
//! Every length is in paper inches, as in the other shape commands.

use std::sync::Arc;

use serde_json::{Value, json};

use super::params::{listed_ids, optional_bool, optional_number, optional_range, optional_whole, page_for, required_ids, units_per_inch};
use super::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::Session;
use crate::draw::{self, PasteRoute, Placement};
use crate::error::{Result, bad, failed};
use crate::formatting::copy_offers;
use crate::history::Selected;
use crate::undo_label;

/// The label of `edit.copy_drawio`, in one place: the window's menus and the help take it from the registry.
pub const COPY_DRAWIO_LABEL: &str = "Copy as draw.io Diagram";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "edit.copy",
            "Copy",
            ["Home", "Clipboard"],
            Some("Cmd+C"),
            "ids: array of whole numbers, optional, the shapes to copy (with everything inside them): left out or empty, nothing is selected, and the copy \
             is every shape of the page but its guides, with the page's own picture (a page with no shape to copy is refused); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes, or with no shapes named the first page that is \
             not a background)",
            has_document,
            copy
        ),
        cmd!(
            "edit.copy_drawio",
            COPY_DRAWIO_LABEL,
            ["Home", "Clipboard"],
            None,
            "ids: array of whole numbers, optional, the shapes to copy (with everything inside them): left out or empty, every shape of the page but its guides \
             (a page with no shape to copy is refused); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes, or with no shapes named the first page that is \
             not a background). The answer's text is the shapes as the XML of another diagram editor's model, percent-encoded as that editor's own copy writes it, \
             and xml is the same XML as it is: the window puts the text on the system clipboard, and the session's own copy is left as it was",
            has_document,
            copy_drawio
        ),
        cmd!(
            query "text.copy",
            "Copy Text",
            ["Home", "Clipboard"],
            None,
            "id: whole number, the shape whose label text is copied; \
             page: whole number, optional, the id of the page (default: the first page holding the shape); \
             start: whole number, optional, the first character copied, counted as shape.set_text counts them (give start and end, or neither for the whole text); \
             end: whole number, optional, one past the last character copied, see start. The answer's text is the plain text, rtf is the same runs as Rich Text \
             Format and html as an HTML fragment, each of the two null when there is nothing to copy or it was left out (notes says why): the window puts them on the \
             system clipboard, and neither the drawing nor the session's own copy is changed",
            has_document,
            copy_text
        ),
        cmd!(
            "edit.cut",
            "Cut",
            ["Home", "Clipboard"],
            Some("Cmd+X"),
            "ids: array of whole numbers, the shapes to cut: copied with everything they hold, then deleted as shape.delete does, in one undo step (glued connectors stay, with a free end). The shapes shape.delete keeps for their locks, \
             a locked member of a container or a locked item of a list among them, are copied and not removed, and are listed in the answer's locked, with says, the words of why, and copied counts the shapes put on the clipboard, and selected names the one shape to select after as shape.delete does \
             (a cut that removes nothing is no undo step, and it still answers, because it copies. A cut of a flowchart's list of lanes that takes the frame along copies the frame with all it holds. A cut of a member of a container with Lock Container on is refused as its delete is, with nothing copied); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             copy_only: true or false, optional (default false), true copies what the cut copies and takes nothing off the page (no undo step), for a window that copies first; \
             keep_clipboard: true or false, optional (default false), true leaves the session's clipboard as it is, for that window cutting once the system clipboard has the copy (not with copy_only)",
            has_document,
            cut
        ),
        cmd!(
            "edit.paste",
            "Paste",
            ["Home", "Clipboard"],
            Some("Cmd+V"),
            "page: whole number, optional, the id of the page to paste on (default: the page the shapes were copied from, else the first page that is not a background); \
             x: number, optional, inches from the page's left edge where the middle of the pasted shapes goes (give x and y, or neither: \
             the shapes are then a step, 3% of the page's width, right and down of where the paste before put them: of where they were for the first paste \
             on their page, at their place for the first on another page, and of where they were again when `selected` is exactly the shapes the copy was made of); \
             y: number, optional, inches from the page's bottom edge, see x; \
             selected: array of whole numbers, optional, the shapes selected when the paste was asked, for a paste with no place: when they are exactly the shapes that were copied, on the \
             page they were copied from, the copies go one step from those, not on from the paste before. Any other list, or none, changes nothing. \
             The window sends its selection",
            can_paste,
            paste
        ),
        cmd!(
            "edit.paste_external",
            "Paste Content",
            ["Home", "Clipboard"],
            None,
            "page: whole number, optional, the id of the page to paste on (default: the first page that is not a background); \
             x: number, optional, inches from the page's left edge where the middle of what is pasted goes (give x and y, or neither: it then goes to the \
             middle of the page, and a further paste of the same content 3% of the page's width right and down of where the paste before put it); \
             y: number, optional, inches from the page's bottom edge, see x",
            can_paste_external,
            paste_external
        ),
        cmd!(
            "edit.paste_hyperlink",
            "Paste as Hyperlink",
            ["Home", "Clipboard"],
            None,
            "address: text, the link's address, as hyperlink.set takes one (a web, FTP or mail address, a file or a path): the window gives the address the \
             clipboard's text is, or the file of the drawing the shapes on it were copied from; \
             description: text, optional, the link's description and the text the new shape shows (default: the address); \
             page: whole number, optional, the id of the page to paste on (default: the first page that is not a background); \
             x: number, optional, inches from the page's left edge where the middle of the new shape goes (give x and y, or neither: it then goes to the \
             middle of the page, 3% of the page's width further right and down for each paste of a link to the same address in a row); \
             y: number, optional, inches from the page's bottom edge, see x. \
             Makes one new text shape with one hyperlink, in one undo step, and a shape that was selected is left as it was",
            has_document,
            paste_hyperlink
        ),
        cmd!(
            "shape.duplicate",
            "Duplicate",
            ["Home", "Clipboard"],
            Some("Cmd+D"),
            "ids: array of whole numbers, the shapes to duplicate (with everything inside them): copied and pasted on the same page at once, \
             the clipboard left as it is; dx: number, optional, inches to the right of the originals (default 3% of the page's width); \
             dy: number, optional, inches up from the originals (default 3% of the page's width down); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            duplicate
        ),
        cmd!(
            "shape.transfer_page",
            "Move Shapes to Page",
            ["Home", "Clipboard"],
            None,
            "ids: array of whole numbers, the shapes to transfer, each with everything inside it, a container's members, and the callouts and data graphics tied to it; \
             page: whole number, optional, source page id (default: first page holding all shapes); \
             to: whole number, the id of another page; \
             copy: true or false, optional, keep the originals (default false). The shapes keep their place on paper as one, so the middle of their pins follows the ratio of the two pages' drawing scales \
             and their sizes and distances stay as they are in drawing units. The other page grows when it has Auto Size on and a shape is past its edge. A move is refused when a lock keeps one of the shapes. It is one undo step, and the clipboard is not changed",
            has_document,
            transfer_page
        ),
    ]
}

/// What another program's paste can run when a window has received something from one.
fn can_paste_external(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    if s.incoming().is_some() { Ok(()) } else { Err("nothing was received from another program".to_owned()) }
}

/// A paste can run when the document has something on its clipboard.
fn can_paste(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    if s.clipboard().is_some_and(|c| !c.is_empty()) { Ok(()) } else { Err("the clipboard is empty".to_owned()) }
}

/// The file of the drawing a copy is made from, it: its absolute path as text, as the session holds it for Save. `None` for a
/// drawing never saved, a path that is not text, and in a browser, where a copy names no file.
#[cfg(not(target_arch = "wasm32"))]
fn source_of(s: &Session) -> Option<Arc<str>> {
    let path = s.path()?;
    // `absolute` reads no file and follows no link: a relative path is taken from the working folder.
    let absolute = std::path::absolute(path).ok()?;
    absolute.to_str().map(Arc::from)
}

#[cfg(target_arch = "wasm32")]
fn source_of(_: &Session) -> Option<Arc<str>> {
    None
}

/// The page the command works on: the one named, else the first page holding all `ids`.
fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    draw::page_holding(doc, named, ids).ok_or_else(|| bad(cmd, "the document has no pages"))
}

/// The drawing units to a paper inch on a page.
fn page_scale(s: &Session, page: u32) -> f64 {
    s.document().map_or(1.0, |doc| units_per_inch(doc, page))
}

/// Whether `p` names no shapes: `ids` left out, `null` or an empty list.
fn names_nothing(p: &Value) -> bool {
    match p.get("ids") {
        None | Some(Value::Null) => true,
        Some(Value::Array(ids)) => ids.is_empty(),
        Some(_) => false,
    }
}

/// What a copy of selected label text offers → `{page, id, start, end, text, rtf, html, notes}` (to **5**). It reads the drawing as it is: a
/// window with text typed and not sent calls [`copy_offers`] with its edit instead.
fn copy_text(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.copy";
    let id = required_u32(p, "id", ID)?;
    let named = optional_whole(p, "page", ID)?;
    let range = optional_range(p, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, named, &[id], ID)?;
    // A shape that is not there is refused below, in the words every command about a range has.
    let (start, end) = range.unwrap_or_else(|| (0, draw::shown_text_view(doc, page, id).map_or(0, |view| view.chars.chars().count())));
    let offers = copy_offers(doc, page, id, None, start, end).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({
        "page": page, "id": id, "start": start, "end": end,
        "text": offers.text, "rtf": offers.rtf, "html": offers.html, "notes": offers.notes,
    }))
}

/// Puts the shapes on the clipboard → `{page, copied}`: how many shapes were copied, not counting their members. With no shapes named, every shape of the
/// page. The document is not changed, and the call is no undo step.
fn copy(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.copy";
    let (page, clip) = if names_nothing(p) {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let page = match optional_whole(p, "page", ID)? {
            Some(page) => page,
            None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
        };
        (page, draw::copy_page(doc, page).map_err(|problem| problem.into_engine(ID))?)
    } else {
        let ids = required_ids(p, "ids", ID)?;
        let page = target_page(s, p, &ids, ID)?;
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        (page, draw::copy_shapes(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?)
    };
    let copied = clip.len();
    let source = source_of(s);
    s.set_clipboard(Some(clip.with_source(source)));
    Ok(json!({ "page": page, "copied": copied }))
}

/// The shapes as a diagram's model for another editor (`draw/diagram_copy.rs`) → `{page, copied, cells, bytes, text, xml, notes}`: the text its copy
/// writes, the XML, and what was written only in part. The document and the session's copy are not changed, and the call is no undo step; the system clipboard
/// holds other data once a window puts the text there, so the session no longer counts its own copy as what it holds.
fn copy_drawio(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.copy_drawio";
    let (page, ids) = if names_nothing(p) {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let page = match optional_whole(p, "page", ID)? {
            Some(page) => page,
            None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
        };
        let ids = draw::page_shapes(doc, page).map_err(|problem| problem.into_engine(ID))?;
        if ids.is_empty() {
            return Err(failed(ID, "the page has no shapes to copy"));
        }
        (page, ids)
    } else {
        let ids = required_ids(p, "ids", ID)?;
        (target_page(s, p, &ids, ID)?, ids)
    };
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let copy = draw::copy_diagram(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    s.clipboard_handed_over();
    let mut answer = json!({
        "page": page,
        "copied": ids.len(),
        "cells": copy.cells,
        "bytes": copy.text.len(),
        "text": copy.text,
        "xml": copy.xml,
    });
    if !copy.notes.is_empty() {
        answer["notes"] = json!(copy.notes);
    }
    Ok(answer)
}

/// **Why a Cut differs from a Delete**: a delete that the locks leave nothing to remove fails, while a cut of the same shapes answers `Ok`, because it still copies
/// (the owner's ruling on Q37), so the clipboard changed and "nothing changed" does not hold. This is the lead's reading of the owner's ruling of 2026-12-05, which the owner
/// may overrule: `false` turns it over, and the cut then fails with nothing copied.
const CUT_STILL_COPIES: bool = true;

/// Copies the shapes (unless `keep_clipboard`) and takes off the page what a delete of them would → `{page, cut}`, one undo step. With `copy_only` it copies and takes
/// nothing off → `{page, copied}`. What the locks keep is listed under `locked` with `says`, and `selected` is the one shape to select after, as `shape.delete` says it; see
/// [`CUT_STILL_COPIES`] for a cut they leave nothing to remove.
fn cut(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.cut";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let (keep, copy_only) = (optional_bool(p, "keep_clipboard", ID)?.unwrap_or(false), optional_bool(p, "copy_only", ID)?.unwrap_or(false));
    if keep && copy_only {
        return Err(bad(ID, "`keep_clipboard` and `copy_only` do not go together: one keeps the clipboard, the other only fills it"));
    }
    // Cut takes off the page what Delete takes, and copies every shape named with all it holds (the owner's ruling on Q37, 2026-11-30, as the reference was observed to do:
    // "Cut on a locked shape removes nothing, but still copies to the clipboard"): the shapes the locks keep stay on the page and are listed,
    // a container goes with its free members, and a container or a list kept by its own lock gives up the free shapes it holds, cut with the rest.
    // The two sets differ: what is copied is `draw::cut_copy`, what goes is `split.taken()`.
    let split = super::shape::deletable(s, page, &ids, ID, "cut")?;
    if !CUT_STILL_COPIES && split.taken().is_empty() {
        super::protect::refused_whole(ID, false, &split.passed, "removed")?;
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    // A member of a container with Lock Container on is not cut, as it is not deleted: refused before anything is copied.
    draw::check_cut(doc, page, &split).map_err(|problem| problem.into_engine(ID))?;
    let copy = draw::cut_copy(doc, page, &ids, &split.frames).map_err(|problem| problem.into_engine(ID))?;
    let copied = copy.len();
    if copy_only {
        let source = source_of(s);
        s.set_clipboard(Some(copy.into_clipboard().with_source(source)));
        return Ok(json!({ "page": page, "copied": copied }));
    }
    // A cut the locks leave nothing to remove is no undo step; the copy is made all the same.
    let cut = if split.taken().is_empty() {
        0
    } else {
        // The step keeps what the command was given, for its Undo to select again.
        s.edit_selected("Cut", Selected::of(page, &ids), |doc| {
            draw::cut_remove(doc, page, &ids, &copy, &split).map_err(|problem| problem.into_engine(ID))
        })?
    };
    if !keep {
        let source = source_of(s);
        s.set_clipboard(Some(copy.into_clipboard().with_source(source)));
    }
    let mut out = json!({ "page": page, "cut": cut });
    if !split.passed.is_empty() {
        out["copied"] = json!(copied);
        super::protect::note(&split.passed, "removed", &mut out);
    }
    super::protect::note_selected(&split.select_after, &mut out);
    Ok(out)
}

/// What a paste or a duplicate answers: `{page, ids, created}`, and `notes`, words that say what it left out, only when there are some (a master it put back held references to parts
/// of its file).
fn paste_answer(page: u32, pasted: &draw::Pasted) -> Value {
    let mut answer = json!({ "page": page, "ids": pasted.ids, "created": pasted.created });
    if !pasted.notes.is_empty() {
        answer["notes"] = json!(pasted.notes);
    }
    answer
}

fn transfer_page(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.transfer_page";
    let ids = required_ids(p, "ids", ID)?;
    let source = target_page(s, p, &ids, ID)?;
    let target = optional_whole(p, "to", ID)?.ok_or_else(|| bad(ID, "missing `to`"))?;
    if source == target {
        return Err(bad(ID, "the destination must be a different page"));
    }
    let copy = optional_bool(p, "copy", ID)?.unwrap_or(false);
    let above = s.id_floor(target);
    let undo = if copy { undo_label::COPY_TO_PAGE } else { undo_label::MOVE_TO_PAGE };
    let pasted = s.edit(undo, |doc| {
        let pasted = draw::transfer_shapes(doc, source, target, &ids, copy, above).map_err(|problem| problem.into_engine(ID))?;
        // The page they come to grows to take them in when it has Auto Size on, as for a paste (`draw/page_fit.rs`), in the same undo step.
        draw::fit_page(doc, target, &pasted.ids).map_err(|problem| problem.into_engine(ID))?;
        Ok(pasted)
    })?;
    s.note_id(target, pasted.highest);
    Ok(paste_answer(target, &pasted))
}

/// Pastes the clipboard → `{page, ids, created}`, and `notes` when it left something out (see [`paste_answer`]): the `ID`s of the shapes pasted (not their members), and how many shapes were made in all.
fn paste(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.paste";
    let at = (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?);
    if at.0.is_some() != at.1.is_some() {
        return Err(bad(ID, "`x` and `y` go together: give both or neither"));
    }
    let selected = listed_ids(p, "selected", ID)?;
    let clip = s.clipboard().filter(|c| !c.is_empty()).cloned().ok_or_else(|| failed(ID, "the clipboard is empty"))?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    // The page the shapes were copied from is a page of this drawing only for a copy of this drawing.
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None if !clip.is_foreign() && doc.page(clip.source_page()).is_some() => clip.source_page(),
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let came_from_here = !clip.is_foreign() && page == clip.source_page();
    let k = page_scale(s, page);
    let placement = match at {
        (Some(x), Some(y)) => Placement::CenterAt(x * k, y * k),
        _ => {
            // A step on from where the paste before put them (census). The first paste is a step off on the page the shapes came from, and on another page, or from
            // another drawing, it is where they were. With the originals selected it is one step from them, whatever the paste before did (census (c)); any other selection
            // changes nothing.
            let step = draw::paste_step(doc, page);
            let (dx, dy) = match clip.last_shift() {
                _ if came_from_here && clip.stands_on(&selected) => (step, -step),
                Some((x, y)) => (x + step, y - step),
                None if came_from_here => (step, -step),
                None => (0.0, 0.0),
            };
            Placement::Offset(dx, dy)
        }
    };
    let shift = clip.shift_for(placement).map_err(|problem| problem.into_engine(ID))?;
    let above = s.id_floor(page);
    let pasted = s.edit("Paste", |doc| {
        let pasted = draw::paste_shapes(doc, page, &clip, placement, above, PasteRoute::Paste).map_err(|problem| problem.into_engine(ID))?;
        // A page with Auto Size on grows to take the copies in (`draw/page_fit.rs`), in the same undo step.
        draw::fit_page(doc, page, &pasted.ids).map_err(|problem| problem.into_engine(ID))?;
        // An SVG or WebP picture pasted from another drawing shows its PNG stand-in; a cache, no part of the step.
        crate::picture_standin::fill_page(doc, page, crate::picture_standin::OPEN);
        Ok(pasted)
    })?;
    s.note_id(page, pasted.highest);
    s.set_pasted_clipboard(clip.pasted_at(shift));
    Ok(paste_answer(page, &pasted))
}

/// Puts on the page what a window read from another program (`draw/external.rs`) → `{page, ids, created}`, and `notes` when it left
/// something out, as one undo step; a list that held no picture changes nothing.
fn paste_external(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.paste_external";
    let at = (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?);
    let at = match at {
        (Some(x), Some(y)) => Some((x, y)),
        (None, None) => None,
        _ => return Err(bad(ID, "`x` and `y` go together: give both or neither")),
    };
    let (content, last) = s.incoming().ok_or_else(|| failed(ID, "nothing was received from another program"))?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let centre = draw::external_centre(doc, page, at, last).map_err(|problem| problem.into_engine(ID))?;
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let pasted = s.edit_if("Paste", |doc| {
        let pasted = draw::insert_external(doc, page, &content, centre, above, follow).map_err(|problem| problem.into_engine(ID))?;
        let changed = !pasted.ids.is_empty();
        // A copied SVG file pasted as a picture shows its PNG stand-in; a cache, no part of the step.
        if changed {
            crate::picture_standin::fill_page(doc, page, crate::picture_standin::OPEN);
        }
        Ok((pasted, changed))
    })?;
    s.note_id(page, pasted.highest);
    // A paste that added nothing put it nowhere.
    if !pasted.ids.is_empty() {
        s.pasted_incoming(centre);
    }
    Ok(paste_answer(page, &pasted))
}

/// Makes one new text shape with one hyperlink to `address` → `{page, ids, created}` as `edit.paste`, as one undo step. The shape
/// shows the description; a shape that was selected is left as it was.
fn paste_hyperlink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.paste_hyperlink";
    let address = required_text(p, "address", ID)?.to_owned();
    if address.trim().is_empty() {
        return Err(bad(ID, "`address` must not be empty"));
    }
    let description = optional_text(p, "description", ID)?.filter(|d| !d.trim().is_empty()).map_or_else(|| address.clone(), str::to_owned);
    let at = match (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?) {
        (Some(x), Some(y)) => Some((x, y)),
        (None, None) => None,
        _ => return Err(bad(ID, "`x` and `y` go together: give both or neither")),
    };
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let steps = s.link_pastes(&address);
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let pasted = s.edit("Paste as Hyperlink", |doc| {
        draw::insert_link(doc, page, (&address, &description), at, steps, above, follow).map_err(|problem| problem.into_engine(ID))
    })?;
    s.note_id(page, pasted.highest);
    s.pasted_link(&address);
    Ok(paste_answer(page, &pasted))
}

/// Copies the shapes and pastes them on the same page at once → `{page, ids, created}` as `edit.paste`.
fn duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.duplicate";
    let ids = required_ids(p, "ids", ID)?;
    let (dx, dy) = (optional_number(p, "dx", ID)?, optional_number(p, "dy", ID)?);
    let page = target_page(s, p, &ids, ID)?;
    let k = page_scale(s, page);
    // A distance given is in paper inches; one left out is the page's step, which is in drawing units already.
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let step = draw::paste_step(doc, page);
    let offset = (dx.map_or(step, |dx| dx * k), dy.map_or(-step, |dy| dy * k));
    let above = s.id_floor(page);
    let pasted = s.edit(undo_label::DUPLICATE, |doc| {
        let pasted = draw::duplicate_shapes(doc, page, &ids, offset, above).map_err(|problem| problem.into_engine(ID))?;
        draw::fit_page(doc, page, &pasted.ids).map_err(|problem| problem.into_engine(ID))?;
        Ok(pasted)
    })?;
    s.note_id(page, pasted.highest);
    Ok(paste_answer(page, &pasted))
}
