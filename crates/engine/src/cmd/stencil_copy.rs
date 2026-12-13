//! `stencil.copy`: the Copy of a master in the Shapes window.
//!
//! DiaCraft's own, provisional: no row says what a paste on a drawing gives, and DiaCraft has no stencil that can be edited. The session's
//! clipboard is given **what a drop of each master would make**, so that `edit.paste` places it. The drops are made in a session of its own, which holds the
//! page's cells and the drawing's masters, styles, themes, colours and faces and no shape: the first at the middle of the page, each later one a paste's step
//! right and down of the one before. The copy is read back from its shapes format, so that it is a copy from another drawing: a paste brings the
//! master and what it uses into the drawing. **The drawing, its history and its revision are not changed**, and a refused copy leaves the
//! clipboard as it was.

use std::sync::Arc;

use diacraft_doc::{Document, Page};
use serde_json::{Value, json};

use super::params::{optional_whole, units_per_inch};
use super::report::page_centre;
use super::{CommandSpec, MAX_BATCH_STEPS, has_document, optional_text};
use crate::draw::{self, Clipboard};
use crate::error::{EngineError, Result, bad, failed, shown};
use crate::{Session, stencil};

const ID: &str = "stencil.copy";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "stencil.copy",
        "Copy Master",
        ["Home", "Shapes"],
        None,
        "masters: array of objects {master, stencil}, the masters to copy, at least one and at most 256: master is the id or name that shape.drop takes, and stencil, \
         which may be left out, the id of the stencil it is in as shape.drop takes it; \
         page: whole number, optional, the id of the page the copy is made for, whose scale and theme it takes (default: the first page that is not a background). \
         The session's clipboard holds the shapes a drop of each master would make, for edit.paste, and the drawing is not changed",
        has_document,
        copy
    )]
}

/// One master asked for.
struct Wanted {
    master: String,
    stencil: Option<String>,
}

fn wanted(p: &Value) -> Result<Vec<Wanted>> {
    const SHAPE: &str = "`masters` must be an array of objects {master, stencil}";
    let Some(Value::Array(items)) = p.get("masters") else { return Err(bad(ID, SHAPE)) };
    if items.is_empty() {
        return Err(bad(ID, "`masters` must name at least one master"));
    }
    if items.len() > MAX_BATCH_STEPS {
        return Err(bad(ID, format!("`masters` names {} masters: one copy takes at most {MAX_BATCH_STEPS}", items.len())));
    }
    items
        .iter()
        .map(|item| {
            let Value::Object(map) = item else { return Err(bad(ID, SHAPE)) };
            if let Some(unknown) = map.keys().find(|key| !matches!(key.as_str(), "master" | "stencil")) {
                return Err(bad(ID, format!("unknown key `{}` in `masters`: an entry takes master and stencil", shown(unknown))));
            }
            Ok(Wanted { master: super::stencils::master_key(item, ID)?, stencil: optional_text(item, "stencil", ID)?.map(str::to_owned) })
        })
        .collect()
}

fn copy(s: &mut Session, p: &Value) -> Result<Value> {
    let masters = wanted(p)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    // A bundled stencil that is closed is read once for the copy, as a drop of its shape reads it, and not opened.
    for id in masters.iter().filter_map(|one| one.stencil.as_deref()) {
        if stencil::named_stencil(id).is_none() {
            super::stencils::stencil_for_use(s, id, ID)?;
        }
    }
    let mut work = work_session(s, page)?;
    drop_each(s, &mut work, page, &masters)?;
    let made = work.document().ok_or_else(|| failed(ID, "no document open"))?;
    let ids = draw::page_shapes(made, page).map_err(|problem| problem.into_engine(ID))?;
    let clip = draw::copy_shapes(made, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    let clip = as_from_elsewhere(&clip)?;
    let copied = clip.len();
    s.set_clipboard(Some(clip));
    Ok(json!({ "page": page, "copied": copied }))
}

/// A session beside `s` for the drops: a drawing of one page, `page` with its cells and no shape, with what a drop on it reads.
fn work_session(s: &Session, page: u32) -> Result<Session> {
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let held = doc.page(page).ok_or_else(|| bad(ID, format!("there is no page {page}")))?;
    let mut empty = Page::new(held.id, "Copy");
    empty.sheet = Arc::clone(&held.sheet);
    let mut from = Document::empty();
    from.masters = doc.masters.clone();
    from.styles = doc.styles.clone();
    from.themes = doc.themes.clone();
    from.colors = Arc::clone(&doc.colors);
    from.fonts = Arc::clone(&doc.fonts);
    from.sheet = Arc::clone(&doc.sheet);
    from.pages.push(Arc::new(empty));
    let mut work = Session::working_copy_on(s.budget().clone());
    work.replace_document(ID, from)?;
    work.set_apply_theme_to_new_shapes(s.apply_theme_to_new_shapes());
    work.pin_clock(s.now());
    Ok(work)
}

/// Drops each master on the page of `work`, a step apart.
fn drop_each(s: &Session, work: &mut Session, page: u32, masters: &[Wanted]) -> Result<()> {
    let doc = work.document().ok_or_else(|| failed(ID, "no document open"))?;
    let (x, y) = page_centre(doc, page);
    let step = draw::paste_step(doc, page) / units_per_inch(doc, page);
    for (at, one) in masters.iter().enumerate() {
        let away = step * f64::from(u32::try_from(at).unwrap_or(u32::MAX));
        let mut params = json!({ "master": one.master, "page": page, "x": x + away, "y": y - away });
        if let Some(id) = &one.stencil {
            // A stencil file or a bundled stencil is shared with the work session and not read again. One that is not open is refused by the drop, in its words.
            if stencil::named_stencil(id).is_none() && !work.adopt_file(s, id) {
                work.adopt_bundled(s, id);
            }
            if let Some(map) = params.as_object_mut() {
                map.insert("stencil".to_owned(), json!(id));
            }
        }
        let before = work.revision();
        work.execute("shape.drop", &params).map_err(ours)?;
        // A report master runs its report and places a table only when something matches.
        if work.revision() == before {
            return Err(failed(ID, format!("`{}` places no shape on an empty page, so there is nothing to copy", shown(&one.master))));
        }
    }
    Ok(())
}

/// The copy read back from its shapes format: a copy from another drawing, whose paste brings what it uses.
fn as_from_elsewhere(clip: &Clipboard) -> Result<Clipboard> {
    let fragment = clip.to_fragment().map_err(|problem| problem.into_engine(ID))?;
    let reservation = crate::memory::reserve_read_brief();
    let limits =
        diacraft_native::Limits { max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET), ..diacraft_native::fragment::limits() };
    Clipboard::from_fragment(&fragment, &limits).map_err(|problem| problem.into_engine(ID))
}

/// A refusal of the drop, said as the copy's.
fn ours(e: EngineError) -> EngineError {
    match e {
        EngineError::BadParams { msg, .. } => bad(ID, msg),
        EngineError::Failed { msg, .. } | EngineError::Disabled { reason: msg, .. } => failed(ID, msg),
        EngineError::Internal { msg, .. } => EngineError::Internal { cmd: ID.to_owned(), msg },
        other => failed(ID, other.to_string()),
    }
}
