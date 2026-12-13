//! Design, Backgrounds: the commands behind the Backgrounds and the Borders & Titles galleries. The designs and the rules of the shapes they make are in `draw/decor` and in
//! `docs/editing-commands.md`, "Page designs".

use serde_json::{Value, json};

use super::page_setup::target_page;
use super::{CommandSpec, always, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::decor::{self, Family};
use crate::error::{Result, bad, failed};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "page.designs",
            "Page Designs",
            ["Design", "Backgrounds"],
            None,
            "none",
            always,
            designs
        ),
        cmd!(
            "page.design_background",
            "Background Design",
            ["Design", "Backgrounds"],
            None,
            "design: text, the id of a background design in page.designs, or none to take the page's background design off; \
             page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            background
        ),
        cmd!(
            "page.design_border",
            "Borders and Titles",
            ["Design", "Backgrounds"],
            None,
            "design: text, the id of a border design in page.designs, or none to take the page's border and title off; \
             page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            border
        ),
        cmd!(
            "page.design_background_color",
            "Background Color",
            ["Design", "Backgrounds"],
            None,
            "color: text, the colour of the ground of the page's background design: #RRGGBB, a colour of the theme of the page the design is drawn on as theme:accent1 \
             (with a shade as theme:accent1:40 lighter or theme:accent1:-25 darker), which follows that theme, or default for the design's own colour; \
             page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            background_color
        ),
        cmd!(
            "page.design_title",
            "Border Title",
            ["Design", "Backgrounds"],
            None,
            "text: text, the words of the title of the page's border design (a new line is `\\n`, and an empty text clears them); \
             page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            title
        ),
    ]
}

/// → `{backgrounds, borders}`: each a list in board order of `{id, name, board, row, column, inks}`: the board of DiaCraft's own design handoff each was drawn from, the place on it counted
/// from 1, and the inks as `#RRGGBB`. The Sketch Paper, which comes last, was drawn from no board and has no `board`, `row` or `column`. The lists do not depend on the document.
fn designs(_: &mut Session, _: &Value) -> Result<Value> {
    let list = |family: Family| -> Vec<Value> {
        decor::designs(family)
            .iter()
            .enumerate()
            .map(|(index, d)| {
                let inks: Vec<String> = d.inks.iter().map(|ink| ink.hex()).collect();
                let mut entry = json!({ "id": d.id, "name": d.name, "inks": inks });
                if let (Some((board, row, column)), Some(map)) = (decor::board_place(family, index), entry.as_object_mut()) {
                    map.insert("board".to_owned(), json!(board));
                    map.insert("row".to_owned(), json!(row));
                    map.insert("column".to_owned(), json!(column));
                }
                entry
            })
            .collect()
    };
    Ok(json!({ "backgrounds": list(Family::Background), "borders": list(Family::Border) }))
}

/// `{page, background_page, background, border, title, ground}`: what the page shows now; `ground` is the colour the ground of its background design shows, null when it shows none.
fn answer(doc: &diacraft_doc::Document, page: u32) -> Value {
    let shown = decor::shown(doc, page);
    let ground = decor::ground_of(doc, page).ok().and_then(|ground| ground.colour);
    json!({
        "page": page,
        "background_page": shown.background_page,
        "background": shown.background,
        "border": shown.border,
        "title": shown.title,
        "ground": ground,
    })
}

fn apply(s: &mut Session, p: &Value, family: Family, cmd: &'static str, label: &'static str) -> Result<Value> {
    let page = target_page(s, p, cmd)?;
    let word = required_text(p, "design", cmd)?;
    let id = (!word.eq_ignore_ascii_case("none")).then_some(word);
    // The new shapes' ids are above every id the session has given on the pages concerned.
    let back = s.document().and_then(|d| d.page(page)).and_then(|p| p.back_page);
    let above = s.id_floor(page).max(back.map_or(0, |b| s.id_floor(b)));
    let mut given = None;
    // A border's footer shows the date the session's clock reads.
    let clock = crate::draw::fields::Env::new(s.now(), None);
    let said = s.edit_if(label, |doc| {
        let before = doc.clone();
        let applied = decor::set_design(doc, page, family, id, above).map_err(|e| e.into_engine(cmd))?;
        if applied.changed {
            crate::draw::settle_pages(doc, &before).map_err(|e| e.into_engine(cmd))?;
            crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
        }
        if let Some(on) = applied.drawn_on {
            // A refresh that cannot be made leaves the texts as they were, as an edit's own refresh does.
            let _ = crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Page(on), &clock, false);
        }
        given = applied.drawn_on.map(|on| (on, applied.highest));
        Ok((answer(doc, page), applied.changed))
    })?;
    if let Some((on, highest)) = given {
        s.note_id(on, highest);
    }
    Ok(said)
}

/// Puts a background design on a page, or takes it off → what the page shows. A change of nothing is no undo step.
fn background(s: &mut Session, p: &Value) -> Result<Value> {
    apply(s, p, Family::Background, "page.design_background", "Background design")
}

/// Puts a border and title design on a page, or takes it off → what the page shows.
fn border(s: &mut Session, p: &Value) -> Result<Value> {
    apply(s, p, Family::Border, "page.design_border", "Borders and titles")
}

/// Background Color: gives the ground of the page's background design a colour → what the page shows. One undo step; the colour the ground has is none. Refused in words, with
/// nothing changed, when the page shows no background design or its design has no ground.
fn background_color(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.design_background_color";
    let page = target_page(s, p, ID)?;
    let word = required_text(p, "color", ID)?;
    let paint = crate::formatting::parse_paint(word, "color", false).map_err(|e| e.into_engine(ID))?;
    s.edit_if("Background Color", |doc| {
        let before = doc.clone();
        let changed = decor::set_ground_colour(doc, page, paint).map_err(|e| e.into_engine(ID))?;
        // A design page copied for this page is a new page, which formulas that read pages see.
        if changed {
            crate::draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
            crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
        }
        Ok((answer(doc, page), changed))
    })
}

/// Sets the title words of the border design of a page → what the page shows.
fn title(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.design_title";
    let page = target_page(s, p, ID)?;
    let text = optional_text(p, "text", ID)?.ok_or_else(|| bad(ID, "missing `text`"))?;
    if s.document().is_some_and(|d| decor::title_target(d, page).is_none()) {
        return Err(failed(ID, format!("page {page} has no border design to give a title: apply one with page.design_border")));
    }
    s.edit_if("Border title", |doc| {
        let before = doc.clone();
        let changed = decor::set_title(doc, page, text).map_err(|e| e.into_engine(ID))?;
        // A design page copied for this page is a new page, which formulas that read pages see.
        if changed {
            crate::draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
            crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
        }
        Ok((answer(doc, page), changed))
    })
}
