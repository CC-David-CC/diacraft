//! `file.export` with an `.html` or `.htm` name: the drawing as one web page.
//!
//! The command's own half is the parameters and the answer; the page is made by [`crate::webpage`], which the command line runs too. **An export changes nothing in the drawing**: no
//! undo step, no saved mark, no file for it. **No dialog opens and no browser starts**: the window's own Export does the second, after a good write.

use std::path::Path;

use diacraft_render::export::TextMode;
use serde_json::{Value, json};

use super::{export_renderer, optional_text, optional_whole, skipped_json};
use crate::error::{bad, failed};
use crate::file::write_target;
use crate::webpage::{self, Failure, Pick, Request};
use crate::{Result, Session};

/// The most characters of a title a caller may give.
const MAX_TITLE_CHARS: usize = 1_000;

/// Whether `path` names a web page: it ends in `.html` or `.htm`, in any case.
pub(super) fn is_web_page(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
}

/// What `pages` asked for.
enum Pages {
    /// Not given.
    Left,
    /// `all`.
    All,
    /// A list of page ids.
    Ids(Vec<u32>),
}

/// `pages`: `all`, or a list of page ids.
fn pages_of(p: &Value, cmd: &str) -> Result<Pages> {
    match p.get("pages") {
        None | Some(Value::Null) => Ok(Pages::Left),
        Some(Value::String(word)) if word == "all" => Ok(Pages::All),
        Some(Value::Array(list)) => {
            if list.len() > webpage::MAX_PAGE_LIST {
                return Err(bad(cmd, format!("`pages` names more than {} pages", webpage::MAX_PAGE_LIST)));
            }
            let mut ids = Vec::with_capacity(list.len());
            for item in list {
                let id = item
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| bad(cmd, "`pages` must be `all` or a list of page ids (whole numbers)"))?;
                ids.push(id);
            }
            Ok(Pages::Ids(ids))
        }
        Some(_) => Err(bad(cmd, "`pages` must be `all` or a list of page ids (whole numbers)")),
    }
}

/// The `true` or `false` `p` gives for `key`, or `default` when it is left out.
fn flag_or(p: &Value, key: &str, cmd: &str, default: bool) -> Result<bool> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// Writes the web page. The caller has judged `target` (a link is refused unless it leads to the open drawing, and the drawing's own file is never written) and read `text`. → `{out, format,
/// bytes, pages: [{id, name}], links: {written, refused}, data_rows, data_rows_left_out, skipped}`.
pub(super) fn export(s: &Session, cmd: &str, p: &Value, path: &Path, target: &Path, text: TextMode) -> Result<Value> {
    for key in ["dpi", "transparent", "compressed"] {
        if p.get(key).is_some_and(|value| !value.is_null()) {
            return Err(bad(
                cmd,
                format!("`{key}` is not for a web page: it is one file of inline SVG, drawn on white paper, and it has no form but its own"),
            ));
        }
    }
    let page = optional_whole(p, "page", cmd)?;
    let pages = pages_of(p, cmd)?;
    if page.is_some() && !matches!(pages, Pages::Left) {
        return Err(bad(cmd, "`page` and `pages` cannot be given together: `page` is one page, `pages` is `all` or a list of them"));
    }
    let details = flag_or(p, "details", cmd, true)?;
    let title = optional_text(p, "title", cmd)?.map(str::trim).filter(|t| !t.is_empty());
    if title.is_some_and(|t| t.chars().count() > MAX_TITLE_CHARS) {
        return Err(bad(cmd, format!("`title` is longer than {MAX_TITLE_CHARS} characters")));
    }
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let one = page.map(|id| [id]);
    let pick = match (&pages, &one) {
        (Pages::Ids(ids), _) => Pick::Only(ids),
        (_, Some(one)) => Pick::Only(one),
        _ => Pick::All,
    };
    let chosen = webpage::pick_pages(doc, pick).map_err(|e| refusal(cmd, e))?;
    let first = chosen.first().map(|(_, name)| name.as_str()).unwrap_or_default();
    let title = title.map_or_else(|| webpage::default_title(s.path(), doc, first), str::to_owned);
    let mut renderer = export_renderer();
    let made = webpage::make(doc, &mut renderer, &Request { pick, title: &title, details, text }).map_err(|e| refusal(cmd, e))?;
    write_target(target, &made.bytes).map_err(|e| failed(cmd, format!("the web page could not be saved: {e}")))?;
    let pages: Vec<Value> = made.pages.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect();
    Ok(json!({
        "out": crate::text::shown(&path.to_string_lossy(), 300),
        "format": "html",
        "bytes": made.bytes.len(),
        "pages": pages,
        "links": { "written": made.links_written, "refused": made.links_refused },
        "data_rows": made.data_rows,
        "data_rows_left_out": made.data_rows_left_out,
        "skipped": skipped_json(&made.skipped),
    }))
}

/// A refusal of the web page as the command words it.
fn refusal(cmd: &str, failure: Failure) -> crate::EngineError {
    match failure {
        Failure::Bad(msg) => bad(cmd, msg),
        Failure::Failed(msg) => failed(cmd, msg),
    }
}
