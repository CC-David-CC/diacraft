//! A themed drawing saved as a draw.io file keeps how it looks (M-OUT-LOST's "themes and styles as such: their
//! colours are written as the colours they give", M-OUT-WARN). A shape of a themed page reads its fill, line, shadow and effects from the `Theme` style, whose cells hold `THEMEVAL()` with the
//! marker `Themed` as their value; the writer read a marker as no number, so `FillPattern` and `LinePattern` were 0 and every such shape was written with `fillColor=none;strokeColor=none`
//! and opened again blank. Each test compares the file with what DiaCraft draws (`shape.formatting`, the renderer's reading) and the drawing opened again with the one saved.

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, Member, Owner, Resolver, ShapeRef, ShapeType, SheetRef, TextPart, Value, WriteOrigin,
};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, shown_parts_with};
use serde_json::{Value as Json, json};

use crate::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ helpers

/// A new drawing of the template `template` in `units`, and the id of its first page that is not a background.
fn from_template(template: &str, units: &str) -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": template, "units": units}));
    let page = s.document().unwrap().first_foreground_page().expect("a page").id;
    (s, page)
}

fn id_of(made: &Json) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

fn drop_flowchart(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})))
}

/// `shape.formatting` of `ids` on `page`, by id: what DiaCraft draws.
fn formatting(s: &mut Session, page: u32, ids: &[u32]) -> Vec<(u32, Json)> {
    let mut out = Vec::new();
    for chunk in ids.chunks(1000) {
        let answer = run(s, "shape.formatting", json!({"page": page, "ids": chunk}));
        for shape in answer["shapes"].as_array().expect("shapes") {
            out.push((u32::try_from(shape["id"].as_u64().expect("an id")).unwrap(), shape.clone()));
        }
    }
    out
}

fn look_of(looks: &[(u32, Json)], id: u32) -> &Json {
    &looks.iter().find(|(n, _)| *n == id).unwrap_or_else(|| panic!("no formatting of {id}")).1
}

/// The colour a `shape.formatting` key or a style key holds, the same however it is cased: `#rrggbb`, or `none`.
fn colour(value: &str) -> String {
    value.to_ascii_lowercase()
}

fn text_of(look: &Json, key: &str) -> String {
    colour(look[key].as_str().unwrap_or_else(|| panic!("no {key} in {look}")))
}

/// A session holding `doc` (a drawing opened again), for the commands that read it.
fn session_of(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("test: the drawing opened again", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

/// The page of `doc` named `name`.
fn page_named(doc: &Document, name: &str) -> u32 {
    doc.pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name}")).id
}

/// The pixels the first page of `doc` that is not a background draws on white paper at 40 to the inch: those not white.
fn drawn_pixels(doc: &Document) -> usize {
    let page = doc.first_foreground_page().expect("a page").id;
    let view = diacraft_render::View::fit_page(doc, page, 40.0).unwrap();
    let mut renderer = diacraft_render::Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    out.rgba_premul.chunks(4).filter(|p| p.iter().take(3).any(|c| *c < 245)).count()
}

/// The middle of shape `id`'s box on the page.
fn centre(doc: &Document, page: u32, id: u32) -> Option<(f64, f64)> {
    let corners = shape_corners(doc, page, id)?;
    let (x, y) = corners.iter().fold((0.0, 0.0), |(x, y), p| (x + p.0 / 4.0, y + p.1 / 4.0));
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

fn is_one_d(doc: &Document, page: u32, id: u32) -> bool {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return false };
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    ["BeginX", "BeginY", "EndX", "EndY"]
        .iter()
        .all(|name| res.resolve(&sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()))
}

fn shows_text(doc: &Document, page: u32, id: u32) -> bool {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return false };
    let res = Resolver::new(doc);
    shown_parts_with(&res, &at).iter().any(|part| matches!(part, TextPart::Chars(c) if !c.trim().is_empty()))
}

/// The colours of the first and last stops of a gradient `shape.formatting` gives, or `None` for none.
fn gradient_ends(look: &Json) -> Option<(String, String)> {
    let stops = look["gradient"]["stops"].as_array()?;
    let colour_at = |stop: Option<&Json>| stop.and_then(|s| s["color"].as_str()).map(colour);
    Some((colour_at(stops.first())?, colour_at(stops.last())?))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the fault

/// The fault as it was found: a Basic Flowchart drawing of a Process and a Decision joined by a connector, saved as a draw.io file. Each cell is written with the fill and line DiaCraft draws
/// (the theme's colours, not `none`), the connector with its line, and the file opened again draws the page as it was drawn before (it drew nothing at all).
#[test]
fn a_themed_flowchart_saved_as_a_drawio_file_keeps_its_fill_and_line_and_is_drawn_again() {
    let (mut s, page) = from_template("basic_flowchart", "metric");
    let process = drop_flowchart(&mut s, page, "Process", 3.0, 6.0);
    let decision = drop_flowchart(&mut s, page, "Decision", 3.0, 3.0);
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"id": decision}})));
    let ids = [process, decision, connector];
    let before = formatting(&mut s, page, &ids);
    for id in [process, decision] {
        assert_ne!(text_of(look_of(&before, id), "fill"), "none", "the theme fills shape {id}: {}", look_of(&before, id));
    }
    for id in ids {
        assert_ne!(text_of(look_of(&before, id), "line"), "none", "the theme gives shape {id} a line: {}", look_of(&before, id));
    }
    let doc = s.document().unwrap().clone();
    let (xml, _) = save(&doc);
    let key = |id: u32, name: &str| key_of(&xml, &format!("s{id}"), name).map(|v| colour(&v));
    for id in [process, decision] {
        assert_eq!(key(id, "fillColor"), Some(text_of(look_of(&before, id), "fill")), "the fill of {id}: {}", style_of(&xml, &format!("s{id}")));
    }
    for id in ids {
        assert_eq!(key(id, "strokeColor"), Some(text_of(look_of(&before, id), "line")), "the line of {id}: {}", style_of(&xml, &format!("s{id}")));
    }
    // Opened again: the shapes are filled and lined as they were, and the page is drawn as it was.
    let back = reopen(&xml);
    let back_page = page_named(&back, &doc.page(page).unwrap().name);
    let back_ids: Vec<u32> = back.page(back_page).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(back_ids.len(), 3, "the three shapes come back");
    let mut again = session_of(back.clone());
    let after = formatting(&mut again, back_page, &back_ids);
    for was in ids {
        let middle = centre(&doc, page, was).expect("a box");
        let now = back_ids
            .iter()
            .copied()
            .min_by(|a, b| {
                let off = |id: u32| centre(&back, back_page, id).map_or(f64::INFINITY, |c| (c.0 - middle.0).hypot(c.1 - middle.1));
                off(*a).total_cmp(&off(*b))
            })
            .expect("a shape");
        for key in ["fill", "line"] {
            if key == "fill" && was == connector {
                continue;
            }
            assert_eq!(text_of(look_of(&after, now), key), text_of(look_of(&before, was), key), "{key} of {was} opened again as {now}");
        }
    }
    let (drawn, redrawn) = (drawn_pixels(&doc), drawn_pixels(&back));
    assert!(drawn > 500, "the page draws its shapes: {drawn} pixels");
    assert!(
        redrawn * 5 >= drawn * 4 && redrawn * 4 <= drawn * 5,
        "the file opened again draws about the pixels the page drew: {redrawn} against {drawn}"
    );
}

/// For a themed look: a Quick Style whose theme entry gives a shadow is written `shadow=1` and counted (`drawio_write_shadow_approximated`), and one that gives a
/// gradient is written with `gradientColor`, as DiaCraft draws each. Before the fix the marker read 0 for `ShdwPattern` and `FillGradientEnabled`: no shadow and no gradient, and no word.
#[test]
fn a_themed_shadow_and_gradient_are_written_and_the_shadow_is_counted() {
    let (mut s, page) = from_template("basic_flowchart", "us");
    let mut ids = Vec::new();
    for row in 1..=6u32 {
        let id = drop_flowchart(&mut s, page, "Process", 1.5 * f64::from(row), 4.0);
        run(&mut s, "shape.quick_style", json!({"page": page, "ids": [id], "row": row, "column": 2}));
        ids.push(id);
    }
    let looks = formatting(&mut s, page, &ids);
    let shadowed: Vec<u32> = ids.iter().copied().filter(|id| !look_of(&looks, *id)["shadow"].is_null()).collect();
    assert!(!shadowed.is_empty(), "a Quick Style of the theme gives a shadow: {looks:?}");
    let (xml, saved) = save(s.document().unwrap());
    for id in &ids {
        let style = style_of(&xml, &format!("s{id}"));
        let look = look_of(&looks, *id);
        assert_eq!(style.contains("shadow=1"), shadowed.contains(id), "shape {id}'s shadow: {style}; {look}");
        assert_eq!(key_of(&xml, &format!("s{id}"), "gradientColor").is_some(), !look["gradient"].is_null(), "shape {id}'s gradient: {style}; {look}");
        if let Some((first, last)) = gradient_ends(look) {
            assert_eq!(key_of(&xml, &format!("s{id}"), "fillColor").map(|v| colour(&v)), Some(first), "{style}");
            assert_eq!(key_of(&xml, &format!("s{id}"), "gradientColor").map(|v| colour(&v)), Some(last), "{style}");
        }
    }
    let counted = saved.written.notes.iter().find(|n| n.class == "drawio_write_shadow_approximated").map_or(0, |n| n.count);
    assert_eq!(counted, shadowed.len() as u64, "each shadow is counted: {:?}", saved.written.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the sweep

/// The parts the sweep of the templates is cut into, each a test of its own (the templates `k` with `k % SWEEP_PARTS == part`), so that each part runs in parallel and within its limit.
const SWEEP_PARTS: usize = 4;

/// The most differences a part says in its message: the count is said whole.
const SAID: usize = 400;

/// The tooltip (`Comment`, written as the cell's `tooltip` and read back into `Comment`) each top-level shape is given before the save, so that it is found again whatever
/// order the file holds the shapes in (the writer writes them layer by layer).
fn tag(k: usize) -> String {
    format!("sweep-{k}")
}

/// Whether the shape at `at` paints a fill and a line of its own, as the picture reads its `Geometry`: a shown section that has rows, `NoFill` (`NoLine`) not set. A shape with no
/// shown section (a text block, a group with no outline of its own) paints neither, whatever its `FillPattern` and `LinePattern` say, and `shape.formatting` gives those all the same.
fn paints(doc: &Document, at: &ShapeRef) -> (bool, bool) {
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let flag = |ix: Option<u32>, name: &str| matches!(diacraft_render::read_cell(doc, &sheet, &CellAddr::in_section("Geometry", ix, name)), diacraft_render::CellValue::Num(n) if n != 0.0);
    let mut out = (false, false);
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        if flag(key.ix, "NoShow") || res.effective_rows(&sheet, &key).is_none_or(|rows| rows.is_empty()) {
            continue;
        }
        out.0 |= !flag(key.ix, "NoFill");
        out.1 |= !flag(key.ix, "NoLine");
    }
    out
}

/// The shape `shape.formatting` answers for the shape at `at`: itself, or for a group its first member, going down through the first member at each level.
fn answering(doc: &Document, at: &ShapeRef) -> ShapeRef {
    let res = Resolver::new(doc);
    let mut at = at.clone();
    for _ in 0..16 {
        match res.effective_members(&at).and_then(|members| members.into_iter().next()) {
            Some(Member::Local(next) | Member::Omitted(next)) => at = next,
            None => break,
        }
    }
    at
}

/// Whether the shape at `at` has members: a group, whose own shape draws nothing but them.
fn is_group(doc: &Document, at: &ShapeRef) -> bool {
    Resolver::new(doc).effective_members(at).is_some_and(|m| !m.is_empty())
}

/// What the sweep compares of one shape, before the save and opened again.
struct Compared<'a> {
    template: &'a str,
    name: String,
    /// A one-dimensional shape with no members: written as an edge or as its path alone, with no fill.
    line: bool,
    /// Whether the shape `shape.formatting` answers for paints a fill and a line.
    paints: (bool, bool),
    text: bool,
}

/// Compares one shape; `counted` adds the fills, lines and text colours it compared.
fn compare(what: &Compared<'_>, (before, after): (&Json, &Json), counted: &mut [usize; 3], differ: &mut Vec<String>) {
    let Compared { template, name, line, paints, text } = what;
    let mut keys = Vec::new();
    if paints.1 {
        keys.push("line");
    }
    if !line && paints.0 {
        // A gradient of the gradient cells is written as its first and last stops; a pattern (a hatch, or one of the old gradient patterns) is written solid in the fill's
        // colour and counted (`drawio_write_fill_pattern`), and so is compared as the fill.
        let pattern = before["fill_pattern"].as_f64().unwrap_or(1.0);
        match (gradient_ends(before), gradient_ends(after)) {
            (Some(b), Some(a)) if pattern == 1.0 && a == b => {}
            (Some(b), a) if pattern == 1.0 => differ.push(format!("{template} {name}: gradient {b:?}, opened again {a:?}")),
            _ => keys.push("fill"),
        }
    }
    if *text {
        keys.push("color");
    }
    for key in keys {
        let slot = match key {
            "fill" => 0,
            "line" => 1,
            _ => 2,
        };
        if let Some(n) = counted.get_mut(slot) {
            *n += 1;
        }
        let (b, a) = (text_of(before, key), text_of(after, key));
        if a != b {
            differ.push(format!("{template} {name}: {key} {b}, opened again {a}"));
        }
    }
}

/// Drops every master of every stencil open in `s` in a row on `page`, each `2` drawing units past the one before; a master whose drop is refused is left out. → how many were dropped.
fn drop_every_master(s: &mut Session, page: u32) -> usize {
    let stencils = run(s, "stencil.list", json!({"page": page}));
    let (mut x, mut dropped) = (2.0, 0);
    for stencil in stencils["stencils"].as_array().expect("stencils") {
        let Some(id) = stencil["id"].as_str() else { continue };
        for master in stencil["masters"].as_array().into_iter().flatten() {
            let width = master["width"].as_f64().filter(|w| w.is_finite()).map_or(1.0, f64::abs).min(200.0);
            if s.execute("shape.drop", &json!({"master": master["id"], "stencil": id, "page": page, "x": x + width / 2.0, "y": 4.0})).is_ok() {
                dropped += 1;
                x += width + 2.0;
            }
        }
    }
    dropped
}

/// Gives each shape of `tops` the tooltip [`tag`] of its place in the list.
fn tag_shapes(s: &mut Session, page: u32, tops: &[u32]) {
    s.edit("test: a tooltip on each shape, to find it again", |doc| {
        let writes: Vec<(SheetRef, CellWrite)> = tops
            .iter()
            .enumerate()
            .filter_map(|(k, id)| {
                let at = doc.find_shape(Owner::Page(page), *id)?;
                let cell = Cell::constant(Value::from_text(&tag(k))).with_unit("STR");
                Some((
                    SheetRef::Shape(at),
                    CellWrite { addr: CellAddr::direct("Comment"), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce },
                ))
            })
            .collect();
        for chunk in writes.chunks(1000) {
            doc.write_batch(chunk.to_vec()).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// The shapes `ids` of page `page` of `doc` by their tooltips.
fn tags_of(doc: &Document, page: u32, ids: &[u32]) -> std::collections::HashMap<String, u32> {
    let res = Resolver::new(doc);
    ids.iter()
        .filter_map(|id| {
            let at = doc.find_shape(Owner::Page(page), *id)?;
            let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct("Comment"))?;
            Some((found.value.cell?.value.as_ref()?.text().to_owned(), *id))
        })
        .collect()
}

/// Every built-in template in the part, every master of each stencil it opens dropped in a row on its first page (a master whose drop is refused, a part of a structure, is left out),
/// saved as a draw.io file and opened again: each shape's fill, line and text colour, where the shape paints them, are what DiaCraft drew before the save. Each shape is given a
/// tooltip that finds it again.
fn sweep(part: usize) {
    let mut lister = blank_session();
    let list = run(&mut lister, "template.list", json!({}));
    let templates: Vec<(String, String)> = list["templates"]
        .as_array()
        .expect("templates")
        .iter()
        .map(|t| (t["id"].as_str().expect("an id").to_owned(), t["variants"][0].as_str().unwrap_or("us").to_owned()))
        .collect();
    assert!(templates.len() >= 8, "the templates are listed: {}", templates.len());
    let (mut differ, mut unmatched): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let (mut compared, mut themed, mut dropped, mut groups_1d) = (0usize, 0usize, 0usize, 0usize);
    let mut counted = [0usize; 3];
    for (k, (template, units)) in templates.iter().enumerate() {
        if k % SWEEP_PARTS != part {
            continue;
        }
        let (mut s, page) = from_template(template, units);
        dropped += drop_every_master(&mut s, page);
        let tops: Vec<u32> =
            s.document().unwrap().page(page).unwrap().shapes.iter().filter(|sh| !sh.del && sh.kind != ShapeType::Guide).map(|sh| sh.id).collect();
        if tops.is_empty() {
            continue;
        }
        tag_shapes(&mut s, page, &tops);
        let doc = s.document().unwrap().clone();
        let before = formatting(&mut s, page, &tops);
        let res = Resolver::new(&doc);
        let (xml, _) = save(&doc);
        let back = reopen(&xml);
        let back_page = page_named(&back, &doc.page(page).unwrap().name);
        let back_ids: Vec<u32> = back.page(back_page).unwrap().shapes.iter().map(|sh| sh.id).collect();
        let tagged = tags_of(&back, back_page, &back_ids);
        let mut again = session_of(back.clone());
        let after = formatting(&mut again, back_page, &back_ids);
        for (k, id) in tops.iter().copied().enumerate() {
            let Some(at) = doc.find_shape(Owner::Page(page), id) else { continue };
            let shape = res.shape(&at).expect("the shape");
            let name = shape.name_u.as_deref().or(shape.name.as_deref()).map_or_else(|| format!("Sheet.{id}"), str::to_owned);
            let style_follows_theme = ["FillPattern", "LinePattern"]
                .iter()
                .any(|cell| res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(cell)).is_some_and(|f| f.reads_theme()));
            if style_follows_theme {
                themed += 1;
            }
            let (one_d, group) = (is_one_d(&doc, page, id), is_group(&doc, &at));
            // A one-dimensional group is written as a group with its members, and so is compared as any other shape.
            if one_d && group {
                groups_1d += 1;
            }
            let Some(back_id) = tagged.get(&tag(k)).copied() else {
                unmatched.push(format!("{template} {name}: not found again by its tooltip"));
                continue;
            };
            compared += 1;
            let what =
                Compared { template, name, line: one_d && !group, paints: paints(&doc, &answering(&doc, &at)), text: shows_text(&doc, page, id) };
            compare(&what, (look_of(&before, id), look_of(&after, back_id)), &mut counted, &mut differ);
        }
    }
    assert!(
        dropped > 0 && compared > 0 && themed > 0,
        "the part saved shapes, themed ones among them: {dropped} dropped, {compared} compared, {themed} themed"
    );
    let said = |list: &[String]| list.iter().take(SAID).map(String::as_str).collect::<Vec<_>>().join("\n");
    let [fills, lines, colours] = counted;
    eprintln!(
        "part {part}: {dropped} masters dropped, {compared} shapes compared ({themed} themed, {groups_1d} one-dimensional groups): {fills} fills, {lines} lines and {colours} text colours"
    );
    // Most shapes paint a line and many a fill: a comparison that met none would prove nothing.
    assert!(fills * 5 >= compared && lines * 5 >= compared, "fills and lines were compared: {fills} fills and {lines} lines of {compared} shapes");
    assert!(
        differ.is_empty() && unmatched.is_empty(),
        "{} of {compared} shapes ({themed} themed) differ opened again:\n{}\n{} shapes were not found again:\n{}",
        differ.len(),
        said(&differ),
        unmatched.len(),
        said(&unmatched)
    );
}

#[test]
fn every_master_of_the_templates_saved_as_drawio_is_drawn_again_in_its_colours_part_1() {
    sweep(0);
}

#[test]
fn every_master_of_the_templates_saved_as_drawio_is_drawn_again_in_its_colours_part_2() {
    sweep(1);
}

#[test]
fn every_master_of_the_templates_saved_as_drawio_is_drawn_again_in_its_colours_part_3() {
    sweep(2);
}

#[test]
fn every_master_of_the_templates_saved_as_drawio_is_drawn_again_in_its_colours_part_4() {
    sweep(3);
}
