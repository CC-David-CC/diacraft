//! A recipe made a drawing, and the drawing made the two pictures of the template.
//!
//! **The drawing** is the template's own: `file.new` of the template in the units it lists first, with its page, theme and stencils, and then each step of the
//! recipe as the engine command it names, as a person's drop or a program's call would make it. A master must be one of the template's own stencils: the step
//! names it and the drop names that stencil, so that no master of another stencil can stand in.
//!
//! **The pictures** are DiaCraft's renderer's, told to draw no words ([`Renderer::set_words`]): the shapes' text, its block's background and every label are
//! left out, and a line that looks like text is drawn only where it is a shape. The part of the page the drawing covers (its ink, found in a first frame of the
//! whole page) is fitted, centred and with a margin, into each picture, which is laid over the frame's paper colour. The frames are held to the limits of a
//! picture that goes into a file (no time limit), so the same drawing gives the same pixels however busy the machine is.

use std::collections::HashMap;

use diacraft_engine::Session;
use diacraft_engine::doc::Document;
use diacraft_render::{Limits, Renderer, SkipKind, View};
use kurbo::Affine;
use serde_json::{Value, json};

use super::picture::{ONCE, Rgb, TWICE};
use super::recipe::{Recipe, Step};

/// The paper of the frame the pictures are shown in (the Quayside Folio's, `crates/ui-egui/src/theme.rs` `folio::PAPER`).
pub const PAPER: [u8; 3] = [0xEF, 0xE9, 0xDC];

/// The time the drawings are made at, in seconds since 1970: 1 March 2027, 00:00 UTC. A calendar, a Gantt chart or a timeline dropped takes today's date
/// from the session's clock, so the clock is pinned: the pictures are the same whatever day they are made on.
pub const MADE_AT: i64 = 1_803_859_200;

/// The margin around the drawing in the picture at the tile's size, in pixels; twice it at twice the size.
const MARGIN: u32 = 4;

/// The most pixels along the longer side of the first frame, which finds where the drawing is.
const PROBE_SIDE: f64 = 2400.0;
/// The most pixels to the inch of that frame.
const PROBE_PPI: f64 = 48.0;

/// A template's drawing made from its recipe: the document, and the page the recipe drew on.
pub struct Drawing {
    pub doc: Document,
    pub page: u32,
}

fn said(step: &str, e: impl std::fmt::Display) -> String {
    format!("{step}: {e}")
}

/// The id of the shape a command's answer names.
fn made_id(answer: &Value) -> Option<u32> {
    answer.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

/// The masters of the template's own stencils, by id and by name (in lower case), each with the stencil that holds it, as `stencil.list` lists the stencils
/// the template opened. A master two of them hold is taken from the first the template lists.
fn own_masters(s: &mut Session, stencils: &[&str]) -> Result<HashMap<String, String>, String> {
    let listed = s.execute("stencil.list", &json!({})).map_err(|e| said("stencil.list", e))?;
    let mut masters = HashMap::new();
    for stencil in stencils {
        let Some(entry) = listed
            .get("stencils")
            .and_then(Value::as_array)
            .and_then(|all| all.iter().find(|e| e.get("id").and_then(Value::as_str) == Some(stencil)))
        else {
            return Err(format!("the template's stencil `{stencil}` is not open"));
        };
        for master in entry.get("masters").and_then(Value::as_array).into_iter().flatten() {
            for key in ["id", "name"] {
                if let Some(word) = master.get(key).and_then(Value::as_str) {
                    masters.entry(word.to_ascii_lowercase()).or_insert_with(|| (*stencil).to_owned());
                }
            }
        }
    }
    Ok(masters)
}

/// The text of a `run` step's parameters with each `"@name"` put as that shape's id.
fn with_ids(params: &str, shapes: &HashMap<String, u32>) -> Result<Value, String> {
    let mut text = params.to_owned();
    let mut names: Vec<(&String, &u32)> = shapes.iter().collect();
    // The longer names first, so that `@a` does not take the start of `@ab`.
    names.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    for (name, id) in names {
        text = text.replace(&format!("\"@{name}\""), &id.to_string());
    }
    if let Some(at) = text.find("\"@") {
        return Err(format!("`{}` names no shape of the recipe", text.get(at..).unwrap_or_default().chars().take(24).collect::<String>()));
    }
    serde_json::from_str(&text).map_err(|e| format!("the parameters are not JSON: {e}"))
}

/// Makes the drawing of `recipe`: the template's new drawing, and its steps in order. Fails, naming the step, on a template that is not listed, a master of
/// another stencil, and any step the engine refuses.
pub fn make(recipe: &Recipe) -> Result<Drawing, String> {
    let (s, page, _) = session(recipe)?;
    let doc = s.document().cloned().ok_or("the drawing was closed")?;
    Ok(Drawing { doc, page })
}

/// [`make`]'s session, with the drawing open, its page and the template's stencils.
fn session(recipe: &Recipe) -> Result<(Session, u32, &'static [&'static str]), String> {
    let spec = diacraft_engine::template::templates()
        .iter()
        .find(|t| t.id == recipe.template)
        .ok_or_else(|| format!("`{}` is not a template the catalogue lists", recipe.template))?;
    let mut s = Session::new();
    s.pin_clock(Some(MADE_AT));
    s.execute("file.new", &json!({ "template": spec.id, "units": spec.first.units.word() })).map_err(|e| said("file.new", e))?;
    let page = s.document().and_then(|d| d.first_foreground_page()).map(|p| p.id).ok_or("the new drawing has no page")?;
    let own = own_masters(&mut s, spec.first.stencils)?;
    let stencil_of = |master: &str| -> Result<String, String> {
        own.get(&master.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| format!("`{master}` is no master of the template's stencils ({})", spec.first.stencils.join(", ")))
    };
    let mut shapes: HashMap<String, u32> = HashMap::new();
    let mut places: HashMap<String, (f64, f64)> = HashMap::new();
    let run = |s: &mut Session, command: &str, params: Value| s.execute(command, &params).map_err(|e| said(command, e));
    for (n, step) in recipe.steps.iter().enumerate() {
        let at = |e: String| format!("{}, step {}: {e}", recipe.template, n + 1);
        let id_of = |name: &str| shapes.get(name).copied().ok_or_else(|| at(format!("no shape is called `{name}`")));
        match step {
            Step::Drop { name, master, x, y } => {
                let stencil = stencil_of(master).map_err(at)?;
                let answer = run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": page, "x": x, "y": y })).map_err(at)?;
                shapes.insert(name.clone(), made_id(&answer).ok_or_else(|| at("the drop made no shape".to_owned()))?);
                places.insert(name.clone(), (*x, *y));
            }
            Step::Size { name, width, height } => {
                let mut params = json!({ "ids": [id_of(name)?], "page": page });
                if let Some(map) = params.as_object_mut() {
                    if let Some(w) = width {
                        map.insert("width".to_owned(), json!(w));
                    }
                    if let Some(h) = height {
                        map.insert("height".to_owned(), json!(h));
                    }
                }
                run(&mut s, "shape.size", params).map_err(at)?;
            }
            Step::Link { from, to, master: None } => {
                run(&mut s, "connector.add", json!({ "from": { "id": id_of(from)? }, "to": { "id": id_of(to)? }, "page": page })).map_err(at)?;
            }
            Step::Link { from, to, master: Some(master) } => {
                let stencil = stencil_of(master).map_err(at)?;
                let (a, b) = (places.get(from).copied().unwrap_or_default(), places.get(to).copied().unwrap_or_default());
                let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let answer = run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": page, "x": middle.0, "y": middle.1 }))
                    .map_err(at)?;
                let link = made_id(&answer).ok_or_else(|| at("the drop made no connector".to_owned()))?;
                for (end, shape) in [("begin", from), ("end", to)] {
                    run(&mut s, "connector.reconnect", json!({ "id": link, "end": end, "target": { "id": id_of(shape)? }, "page": page }))
                        .map_err(at)?;
                }
            }
            Step::Line { name, master, from, to } => {
                let stencil = stencil_of(master).map_err(at)?;
                let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
                let answer = run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": page, "x": middle.0, "y": middle.1 }))
                    .map_err(at)?;
                let line = made_id(&answer).ok_or_else(|| at("the drop made no shape".to_owned()))?;
                for (end, (x, y)) in [("begin", from), ("end", to)] {
                    run(&mut s, "shape.set_end", json!({ "id": line, "end": end, "x": x, "y": y, "page": page })).map_err(at)?;
                }
                shapes.insert(name.clone(), line);
                places.insert(name.clone(), middle);
            }
            Step::Name { name, id } => {
                let held = s.document().and_then(|d| d.page(page)).is_some_and(|p| p.shapes.iter().any(|shape| shape.id == *id));
                if !held {
                    return Err(at(format!("the page holds no shape {id}")));
                }
                shapes.insert(name.clone(), *id);
            }
            Step::Cell { name, cell, formula } => {
                run(&mut s, "sheet.set_cell", json!({ "id": id_of(name)?, "page": page, "cell": cell, "formula": formula })).map_err(at)?;
            }
            Step::Run { command, params } => {
                let params = with_ids(params, &shapes).map_err(at)?;
                run(&mut s, command, params).map_err(at)?;
            }
        }
    }
    Ok((s, page, spec.first.stencils))
}

/// What the author of a recipe looks at (`--pages`): the page drawn whole with its words and a line every inch (from the lower left corner, as the steps
/// place shapes; every fifth darker), `document.inspect` of the drawing, and the masters of the template's stencils, one `stencil<TAB>id<TAB>name` a line.
/// A recipe that fails shows the template's drawing as it starts, and the words of the failure come first in the list of masters.
pub fn pages(recipe: &Recipe) -> Result<(Rgb, String, String), String> {
    const PPI: u32 = 40;
    let (mut s, page, stencils, failed) = match session(recipe) {
        Ok((s, page, stencils)) => (s, page, stencils, None),
        Err(why) => {
            let (s, page, stencils) = session(&Recipe { steps: Vec::new(), ..recipe.clone() })?;
            (s, page, stencils, Some(why))
        }
    };
    let listed = s.execute("stencil.list", &json!({})).map_err(|e| said("stencil.list", e))?;
    let mut masters = failed.map(|why| format!("THE RECIPE FAILS: {why}\n")).unwrap_or_default();
    for entry in listed.get("stencils").and_then(Value::as_array).into_iter().flatten() {
        let stencil = entry.get("id").and_then(Value::as_str).unwrap_or_default();
        if !stencils.contains(&stencil) {
            continue;
        }
        for master in entry.get("masters").and_then(Value::as_array).into_iter().flatten() {
            let word = |key: &str| master.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
            masters.push_str(&format!("{stencil}\t{}\t{}\n", word("id"), word("name")));
        }
    }
    let ids: Vec<u32> = s.document().and_then(|d| d.page(page)).map(|p| p.shapes.iter().map(|shape| shape.id).collect()).unwrap_or_default();
    let placed = if ids.is_empty() { Value::Null } else { s.execute("shape.placement", &json!({ "ids": ids, "page": page })).unwrap_or(Value::Null) };
    let inspect = json!({ "document": s.execute("document.inspect", &json!({})).map_err(|e| said("document.inspect", e))?, "shapes": placed });
    let doc = s.document().ok_or("the drawing was closed")?;
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::preview());
    let view = View::fit_page(doc, page, f64::from(PPI)).ok_or("the page is too large to draw")?;
    let frame = renderer.render(doc, page, &view);
    let mut picture = Rgb::over_paper(frame.width, frame.height, &frame.rgba_premul, [255, 255, 255]).ok_or("the frame has no pixels")?;
    let (w, h) = (picture.width.max(1), picture.height);
    for (i, p) in picture.pixels.iter_mut().enumerate() {
        let i = u32::try_from(i).unwrap_or(u32::MAX);
        let (x, y) = (i % w, h.saturating_sub(1 + i / w));
        let (on_x, on_y) = (x % PPI == 0, y % PPI == 0);
        if on_x || on_y {
            let fifth = (on_x && x % (5 * PPI) == 0) || (on_y && y % (5 * PPI) == 0);
            let dark = if fifth { 110 } else { 200 };
            *p = [p[0].min(dark), p[1].min(dark), p[2]];
        }
    }
    Ok((picture, serde_json::to_string_pretty(&inspect).unwrap_or_default(), masters))
}

/// The masters a recipe places, each once, in the order it first places them.
#[cfg(test)]
pub fn masters_of(recipe: &Recipe) -> Vec<&str> {
    let mut seen = std::collections::HashSet::new();
    recipe.steps.iter().filter_map(Step::master).filter(|m| seen.insert(*m)).collect()
}

/// A renderer that draws no words, within the limits of a picture that goes into a file, on no paper.
pub fn renderer() -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_words(false);
    renderer.set_limits(Limits::preview());
    renderer.set_paper(None);
    renderer
}

/// Fails on a frame that left anything out but what a picture may: a frame that met a bug, was refused, or ran out of its work.
fn whole(rendered: &diacraft_render::Rendered, what: &str) -> Result<(), String> {
    let bad = [
        SkipKind::Recovered,
        SkipKind::ViewRefused,
        SkipKind::NoSuchPage,
        SkipKind::FrameBudget,
        SkipKind::Cancelled,
        SkipKind::ShapeLimit,
        SkipKind::RowLimit,
        SkipKind::WorkLimit,
    ];
    match rendered.skipped.iter().find(|s| bad.contains(&s.kind)) {
        Some(s) => Err(format!("{what}: the frame left out {} ({:?}): {}", s.count, s.kind, s.first)),
        None => Ok(()),
    }
}

/// The part of the page the drawing covers, in paper inches from the page's lower left corner: `(left, bottom, right, top)`.
pub fn ink_box(renderer: &mut Renderer, doc: &Document, page: u32) -> Result<(f64, f64, f64, f64), String> {
    let (w, h) = diacraft_render::page_paper_size(doc, page).ok_or("the page has no size")?;
    let ppi = (PROBE_SIDE / w.max(h)).min(PROBE_PPI);
    let view = View::fit_page(doc, page, ppi).ok_or("the page is too large to draw")?;
    let frame = renderer.render(doc, page, &view);
    whole(&frame, "the drawing")?;
    let (width, height) = (frame.width as usize, frame.height as usize);
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
    for (i, px) in frame.rgba_premul.as_chunks::<4>().0.iter().enumerate() {
        if px[3] > 8 {
            let (x, y) = (i % width.max(1), i / width.max(1));
            (left, right, top, bottom) = (left.min(x), right.max(x), top.min(y), bottom.max(y));
        }
    }
    if left > right || top > bottom || width == 0 || height == 0 {
        return Err("the drawing draws nothing".to_owned());
    }
    let inches = |px: usize| px as f64 / ppi;
    Ok((inches(left), h - inches(bottom + 1), inches(right + 1), h - inches(top)))
}

/// The drawing's part `ink` (paper inches) fitted, centred, into a picture of `size` pixels with `margin` pixels around it, laid over [`PAPER`].
pub fn picture(renderer: &mut Renderer, doc: &Document, page: u32, ink: (f64, f64, f64, f64), size: (u32, u32), margin: u32) -> Result<Rgb, String> {
    let (bw, bh) = ((ink.2 - ink.0).max(1.0e-3), (ink.3 - ink.1).max(1.0e-3));
    let room = |side: u32| f64::from(side.saturating_sub(2 * margin).max(1));
    let scale = (room(size.0) / bw).min(room(size.1) / bh);
    let (cx, cy) = ((ink.0 + ink.2) / 2.0, (ink.1 + ink.3) / 2.0);
    let (half_w, half_h) = (f64::from(size.0) / 2.0, f64::from(size.1) / 2.0);
    let view = View { to_px: Affine::new([scale, 0.0, 0.0, -scale, half_w - cx * scale, half_h + cy * scale]), width: size.0, height: size.1 };
    let frame = renderer.render(doc, page, &view);
    whole(&frame, "the picture")?;
    Rgb::over_paper(frame.width, frame.height, &frame.rgba_premul, PAPER).ok_or_else(|| "the frame has no pixels".to_owned())
}

/// The template's file: the picture at twice the tile's size over the one at the tile's size, on the paper.
pub fn pictures(drawing: &Drawing) -> Result<Rgb, String> {
    let mut renderer = renderer();
    let ink = ink_box(&mut renderer, &drawing.doc, drawing.page)?;
    let twice = picture(&mut renderer, &drawing.doc, drawing.page, ink, TWICE, 2 * MARGIN)?;
    let once = picture(&mut renderer, &drawing.doc, drawing.page, ink, ONCE, MARGIN)?;
    let mut file = Rgb::filled(super::picture::FILE.0, super::picture::FILE.1, PAPER);
    file.put(&twice, 0, 0);
    file.put(&once, 0, TWICE.1);
    if renderer.texts_laid_out() != 0 {
        return Err(format!("{} blocks of text were laid out", renderer.texts_laid_out()));
    }
    Ok(file)
}
