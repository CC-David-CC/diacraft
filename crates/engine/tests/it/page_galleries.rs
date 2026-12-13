//! What the Backgrounds and the Borders & Titles galleries take from the reference galleries:
//! a design is one page-sized shape on a background page the gallery makes and assigns (S-R7); a background is locked against moving, sizing, turning and typing,
//! takes no connector glue and joins no container (S-R4, M7 to M12); a border holds the page's title, a footer of the page number and a date, and the Hide Footer item (S-R4, M6, M11);
//! None takes it off with its page (M12). DiaCraft's own 24 designs of each family keep their names, order and drawings. Every test drives the public commands.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeType, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::decor;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::{run, snapshot};

const MM: f64 = 25.4;
/// The first design of each gallery and the last of the 24 drawn from the boards, in gallery order.
const BACKGROUNDS: [&str; 2] = ["brackish-lintel", "tidal-fold"];
const BORDERS: [&str; 2] = ["harbor-docket", "paper-anchorage"];
/// The locks every background holds (S-R4, M9 and M6).
const BACKGROUND_LOCKS: [&str; 6] = ["LockWidth", "LockHeight", "LockMoveX", "LockMoveY", "LockRotate", "LockTextEdit"];

/// A blank drawing in `units`, whose clock reads 28 November 2026 at noon (UTC).
fn drawing(units: &str) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(1_795_867_200));
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn first_page(s: &Session) -> u32 {
    doc(s).first_foreground_page().unwrap().id
}

/// The size of a page, in inches.
fn page_size(s: &Session, page: u32) -> (f64, f64) {
    let sheet = &doc(s).page(page).unwrap().sheet;
    let cell = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    (cell("PageWidth"), cell("PageHeight"))
}

fn resolved(d: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Cell> {
    let at = d.find_shape(Owner::Page(page), id)?;
    Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.cloned())
}

/// The number a shape's cell holds, or `None` when it holds none.
fn number_or(s: &Session, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    resolved(doc(s), page, id, addr).and_then(|c| c.value.as_ref().and_then(|v| v.number()))
}

fn number(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    number_or(s, page, id, &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} of page {page} has no number in {cell}"))
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::Name(name.into()), "Value")
}

fn user_text(s: &Session, page: u32, id: u32, name: &str) -> String {
    resolved(doc(s), page, id, &user(name)).and_then(|c| c.value.map(|v| v.text().to_owned())).unwrap_or_default()
}

/// What `User.DiaCraftDecor` of a shape says.
fn mark(shape: &Shape) -> String {
    shape
        .sheet
        .sections
        .iter()
        .find(|sec| sec.name.as_str() == "User")
        .and_then(|sec| sec.rows.iter().find(|row| row.name.as_deref() == Some("DiaCraftDecor")))
        .and_then(|row| row.cells.get("Value"))
        .and_then(|c| c.value.as_ref())
        .map_or_else(String::new, |v| v.text().to_owned())
}

/// The one shape of the background page that is the design of `family` (`background` or `border`).
fn design_shape(s: &Session, back: u32, family: &str) -> Shape {
    let found: Vec<Shape> =
        doc(s).page(back).unwrap().shapes.iter().filter(|sh| mark(sh).starts_with(&format!("{family}:"))).map(|sh| sh.as_ref().clone()).collect();
    assert_eq!(found.len(), 1, "one {family} shape on page {back}: {:?}", found.iter().map(|sh| (sh.id, mark(sh))).collect::<Vec<_>>());
    found.into_iter().next().unwrap()
}

fn apply(s: &mut Session, command: &str, design: &str, page: u32) -> u32 {
    let said = run(s, command, json!({"design": design, "page": page}));
    u32::try_from(said["background_page"].as_u64().unwrap_or_else(|| panic!("{command} {design}: no background_page in {said}"))).unwrap()
}

/// The characters and the field texts a shape shows.
fn shown_text(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The formula of the `Value` cell of field row `ix` of a shape.
fn field_formula(shape: &Shape, ix: u32) -> String {
    shape
        .sheet
        .sections
        .iter()
        .find(|sec| sec.name.as_str() == "Field")
        .and_then(|sec| sec.rows.iter().find(|row| row.ix == Some(ix)))
        .and_then(|row| row.cells.get("Value"))
        .and_then(|c| c.formula.text())
        .map_or_else(String::new, |f| f.to_ascii_uppercase())
}

/// The members of the border group that show a field reading `call` (`PAGENUMBER`, `NOW`).
fn footer(group: &Shape, call: &str) -> Shape {
    let found: Vec<&std::sync::Arc<Shape>> = group.children.iter().filter(|m| field_formula(m, 0).contains(call)).collect();
    assert_eq!(found.len(), 1, "one footer member reads {call}");
    found[0].as_ref().clone()
}

fn items(s: &mut Session, page: u32, id: u32) -> Vec<Value> {
    run(s, "shape.actions", json!({"id": id, "page": page}))["items"].as_array().unwrap().clone()
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

/// SV1 of both galleries, as DiaCraft's form has it: the two galleries list DiaCraft's own designs after their None tile (25 backgrounds, the last of them the Sketch Paper, and
/// 24 borders), and the reference's designs are no tiles.
#[test]
fn the_galleries_list_diacrafts_designs_and_none() {
    let mut s = drawing("metric");
    let listed = run(&mut s, "page.designs", json!({}));
    for family in ["backgrounds", "borders"] {
        let ids: Vec<&str> = listed[family].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap()).collect();
        assert_eq!(ids.len(), if family == "backgrounds" { 25 } else { 24 }, "{family}: {ids:?}");
        for reference in ["solid", "vertical-gradient", "world", "verve", "tiles", "classic", "none"] {
            assert!(!ids.contains(&reference), "{family} has no tile of the reference's design {reference}");
        }
    }
    assert_eq!(listed["backgrounds"][0]["id"], BACKGROUNDS[0]);
    assert_eq!(listed["backgrounds"][23]["id"], BACKGROUNDS[1]);
    assert_eq!(listed["backgrounds"][24]["id"], "sketch-paper");
    assert_eq!(listed["borders"][0]["id"], BORDERS[0]);
    assert_eq!(listed["borders"][23]["id"], BORDERS[1]);
}

/// Backgrounds and S-R7, and V1 (None), with the first and the last design on a metric page (A4, 210 by 297 mm, the reference's blank page) and on a US one (the page's own
/// size: the reference's US file dropped on an A4 page too, its Q3).
#[test]
fn a_background_is_a_locked_page_sized_shape_on_a_new_background_page_and_none_takes_both_off() {
    for units in ["metric", "us"] {
        for design in BACKGROUNDS {
            let mut s = drawing(units);
            let page = first_page(&s);
            let size = page_size(&s, page);
            if units == "metric" {
                close(size.0, 210.0 / MM, "the blank metric page is A4 across");
                close(size.1, 297.0 / MM, "and down");
            }
            let steps = undo_steps(&s);
            let back = apply(&mut s, "page.design_background", design, page);
            assert_eq!(undo_steps(&s), steps + 1, "{units} {design}: one undo step");
            assert!(doc(&s).page(back).unwrap().background, "{units} {design}: a background page");
            assert_eq!(doc(&s).page(page).unwrap().back_page, Some(back), "{units} {design}: assigned to the page");
            assert_eq!(page_size(&s, back), size, "{units} {design}: the background page takes the page's size");
            let shape = design_shape(&s, back, "background");
            assert_eq!(shape.kind, ShapeType::Group, "{units} {design}: one shape of the design's pieces");
            close(number(&s, back, shape.id, "Width"), size.0, "the design is as wide as the page");
            close(number(&s, back, shape.id, "Height"), size.1, "and as high");
            close(number(&s, back, shape.id, "PinX") - number(&s, back, shape.id, "LocPinX"), 0.0, "from the page's left edge");
            close(number(&s, back, shape.id, "PinY") - number(&s, back, shape.id, "LocPinY"), 0.0, "and its bottom edge");
            for lock in BACKGROUND_LOCKS {
                assert_eq!(number(&s, back, shape.id, lock), 1.0, "{units} {design}: {lock}");
            }
            assert_eq!(number(&s, back, shape.id, "GlueType"), 8.0, "{units} {design}: no dynamic glue to it");
            assert_eq!(user_text(&s, back, shape.id, "Background"), "0", "{units} {design}: User.Background");
            assert_eq!(user_text(&s, back, shape.id, "msvShapeCategories"), "DoNotContain", "{units} {design}: it joins no container");
            let handles = run(&mut s, "shape.controls", json!({"id": shape.id, "page": back}));
            assert_eq!(handles["handles"].as_array().map_or(0, Vec::len), 0, "{units} {design}: no control handle: {handles}");
            assert!(items(&mut s, back, shape.id).is_empty(), "{units} {design}: no right-click item");
            let points =
                |sh: &Shape| sh.sheet.sections.iter().filter(|sec| sec.name.as_str() == "Connection").map(|sec| sec.rows.len()).sum::<usize>();
            assert_eq!(points(&shape) + shape.children.iter().map(|m| points(m)).sum::<usize>(), 0, "{units} {design}: no connection point");
            // None takes the design and the page the gallery made off, in one undo step.
            let said = run(&mut s, "page.design_background", json!({"design": "none", "page": page}));
            assert_eq!(said["background_page"], Value::Null, "{units} {design}: {said}");
            assert!(doc(&s).page(back).is_none(), "{units} {design}: the background page goes");
            assert_eq!(doc(&s).page(page).unwrap().back_page, None);
            assert_eq!(undo_steps(&s), steps + 2);
        }
    }
}

/// M9: the program's calls to move, size or turn a background change nothing that can be read; the locks refuse them.
#[test]
fn a_background_does_not_move_size_or_turn() {
    let mut s = drawing("metric");
    let page = first_page(&s);
    let back = apply(&mut s, "page.design_background", BACKGROUNDS[0], page);
    let id = design_shape(&s, back, "background").id;
    let before = snapshot(&s);
    for (command, params) in [
        ("shape.move", json!({"ids": [id], "page": back, "dx": 0.25, "dy": 0.25})),
        ("shape.resize", json!({"id": id, "page": back, "width": 9.0, "height": 12.0})),
        ("shape.rotate", json!({"ids": [id], "page": back, "angle": 15.0})),
    ] {
        let _ = s.execute(command, &params);
        assert_eq!(snapshot(&s).document, before.document, "{command} changes nothing");
    }
}

/// S-R7 (agrees): a person's own background is kept under the design, unchanged, and comes back when the design goes.
#[test]
fn a_persons_own_background_is_kept_under_a_design_and_comes_back_without_it() {
    let mut s = drawing("us");
    let page = first_page(&s);
    let watermark = u32::try_from(run(&mut s, "page.add", json!({"name": "Watermark", "background": true}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": watermark, "x": 4.0, "y": 4.0}));
    run(&mut s, "page.background", json!({"page": page, "background": watermark}));
    let before = doc(&s).page(watermark).unwrap().shapes.clone();
    for design in BACKGROUNDS {
        let back = apply(&mut s, "page.design_background", design, page);
        assert_ne!(back, watermark);
        assert_eq!(doc(&s).page(back).unwrap().back_page, Some(watermark), "{design}: the person's background is under the design");
        assert_eq!(doc(&s).page(watermark).unwrap().shapes, before, "{design}: and is not changed");
    }
    let said = run(&mut s, "page.design_background", json!({"design": "none", "page": page}));
    assert_eq!(said["background_page"], watermark);
    assert_eq!(doc(&s).page(page).unwrap().back_page, Some(watermark));
    assert_eq!(doc(&s).page(watermark).unwrap().shapes, before);
}

/// Borders, S-R4 and S-R7, with the first and the last design on a metric and a US page: a page-sized group with no lock, the title, the footer of the page number and the date,
/// and one right-click item, Hide Footer; None takes it off with its page.
#[test]
fn a_border_is_a_page_sized_group_with_a_title_a_footer_and_hide_footer_and_none_takes_it_off() {
    for units in ["metric", "us"] {
        for design in BORDERS {
            let mut s = drawing(units);
            let page = first_page(&s);
            let size = page_size(&s, page);
            let steps = undo_steps(&s);
            let back = apply(&mut s, "page.design_border", design, page);
            assert_eq!(undo_steps(&s), steps + 1, "{units} {design}: one undo step");
            assert!(doc(&s).page(back).unwrap().background);
            assert_eq!(doc(&s).page(page).unwrap().back_page, Some(back));
            let group = design_shape(&s, back, "border");
            assert_eq!(group.kind, ShapeType::Group, "{units} {design}");
            close(number(&s, back, group.id, "Width"), size.0, "the border is as wide as the page");
            close(number(&s, back, group.id, "Height"), size.1, "and as high");
            for lock in ["LockWidth", "LockHeight", "LockMoveX", "LockMoveY", "LockRotate"] {
                assert_ne!(number_or(&s, back, group.id, &CellAddr::direct(lock)), Some(1.0), "{units} {design}: no {lock}");
            }
            assert_eq!(user_text(&s, back, group.id, "Background"), "2", "{units} {design}: User.Background");
            assert_eq!(number_or(&s, back, group.id, &user("ShowFooter")), Some(1.0), "{units} {design}: the footer shows");
            assert_eq!(number_or(&s, back, group.id, &user("AntiScale")), Some(1.0), "{units} {design}: User.AntiScale");
            assert_eq!(user_text(&s, back, group.id, "msvShapeCategories"), "DoNotContain");
            // Typing on the border goes to its title (IsTextEditTarget 0, and the title is the last member), which shows the word Title.
            assert_eq!(number(&s, back, group.id, "IsTextEditTarget"), 0.0);
            let title = group.children.iter().next_back().unwrap();
            assert!(mark(title).starts_with("title:"), "{units} {design}: the last member is the title");
            assert_eq!(shown_text(title), "Title");
            // The footer: "Page" and the page's number, and a date.
            let number_member = footer(&group, "PAGENUMBER");
            assert_eq!(shown_text(&number_member), "Page 1", "{units} {design}");
            let date = footer(&group, "NOW");
            assert_eq!(shown_text(&date), "11/28/2026", "{units} {design}: the date the clock reads");
            // One right-click item, Hide Footer (M11), and no handle.
            let menu = items(&mut s, back, group.id);
            assert_eq!(menu.len(), 1, "{units} {design}: {menu:?}");
            assert_eq!(menu[0]["label"], "Hide Footer");
            assert_eq!(menu[0]["checked"], false);
            let handles = run(&mut s, "shape.controls", json!({"id": group.id, "page": back}));
            assert_eq!(handles["handles"].as_array().map_or(0, Vec::len), 0, "{units} {design}: {handles}");
            run(&mut s, "page.design_border", json!({"design": "none", "page": page}));
            assert!(doc(&s).page(back).is_none(), "{units} {design}: the border's page goes");
            assert_eq!(doc(&s).page(page).unwrap().back_page, None);
            assert_eq!(undo_steps(&s), steps + 2);
        }
    }
}

/// The footer shows the number of the page the border is put on.
#[test]
fn the_footer_shows_the_number_of_its_page() {
    let mut s = drawing("metric");
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let back = apply(&mut s, "page.design_border", BORDERS[0], second);
    let group = design_shape(&s, back, "border");
    assert_eq!(shown_text(&footer(&group, "PAGENUMBER")), "Page 2");
}

/// Hide Footer (M11, our reading of its label): one undo step hides the page number and the date, the item is ticked, and the same item shows them again.
#[test]
fn hide_footer_hides_the_page_number_and_the_date_in_one_undo_step_and_shows_them_again() {
    let mut s = drawing("metric");
    let page = first_page(&s);
    let back = apply(&mut s, "page.design_border", BORDERS[1], page);
    let group = design_shape(&s, back, "border").id;
    let hidden = |s: &Session| {
        let group = design_shape(s, back, "border");
        ["PAGENUMBER", "NOW"].map(|call| number(s, back, footer(&group, call).id, "HideText") != 0.0)
    };
    assert_eq!(hidden(&s), [false, false]);
    let steps = undo_steps(&s);
    let said = run(&mut s, "shape.run_action", json!({"id": group, "page": back, "row": "HideFooter"}));
    assert_eq!(said["effect"], "toggle", "{said}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(hidden(&s), [true, true]);
    assert_eq!(number_or(&s, back, group, &user("ShowFooter")), Some(0.0));
    assert_eq!(items(&mut s, back, group)[0]["checked"], true, "the item is ticked");
    // The title stays.
    let title = design_shape(&s, back, "border").children.iter().next_back().unwrap().id;
    assert_eq!(number_or(&s, back, title, &CellAddr::direct("HideText")).unwrap_or(0.0), 0.0);
    run(&mut s, "shape.run_action", json!({"id": group, "page": back, "row": "HideFooter"}));
    assert_eq!(hidden(&s), [false, false]);
    assert_eq!(undo_steps(&s), steps + 2);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(hidden(&s), [true, true]);
}

/// S-R7: the title is the page's title text a person types (`page.design_title`), in one undo step, and it stays when the design changes.
#[test]
fn the_title_a_person_types_stands_on_the_border_in_one_undo_step() {
    let mut s = drawing("us");
    let page = first_page(&s);
    let back = apply(&mut s, "page.design_border", BORDERS[0], page);
    let steps = undo_steps(&s);
    let said = run(&mut s, "page.design_title", json!({"text": "Quarterly plan", "page": page}));
    assert_eq!(said["title"], "Quarterly plan");
    assert_eq!(undo_steps(&s), steps + 1);
    let title = |s: &Session| shown_text(design_shape(s, back, "border").children.iter().next_back().unwrap());
    assert_eq!(title(&s), "Quarterly plan");
    apply(&mut s, "page.design_border", BORDERS[1], page);
    assert_eq!(title(&s), "Quarterly plan", "the words go to the next border");
}

/// The gallery shows the current choice: what the page shows is the design picked last, or none.
#[test]
fn what_the_page_shows_is_the_design_picked_last() {
    let mut s = drawing("metric");
    let page = first_page(&s);
    apply(&mut s, "page.design_background", BACKGROUNDS[1], page);
    apply(&mut s, "page.design_border", BORDERS[0], page);
    let shown = decor::shown(doc(&s), page);
    assert_eq!(shown.background.as_deref(), Some(BACKGROUNDS[1]));
    assert_eq!(shown.border.as_deref(), Some(BORDERS[0]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(decor::shown(doc(&s), page).border, None);
}

/// A reopened drawing keeps the background page, its assignment, the design shapes, the footer and the lock cells, from a `.diacraft`, a `.vsdx` and an `.odg` file.
#[test]
fn a_reopened_drawing_keeps_the_design_pages() {
    for name in ["galleries.diacraft", "galleries.vsdx", "galleries.odg"] {
        let dir = Dir::new();
        let mut s = drawing("metric");
        let page = first_page(&s);
        let back = apply(&mut s, "page.design_background", BACKGROUNDS[0], page);
        apply(&mut s, "page.design_border", BORDERS[0], page);
        let group = design_shape(&s, back, "border").id;
        run(&mut s, "shape.run_action", json!({"id": group, "page": back, "row": "HideFooter"}));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        let first = first_page(&again);
        let reopened = doc(&again).page(first).unwrap().back_page.unwrap_or_else(|| panic!("{name}: the page names no background"));
        assert!(doc(&again).page(reopened).unwrap().background, "{name}");
        let shown = decor::shown(doc(&again), first);
        assert_eq!((shown.background.as_deref(), shown.border.as_deref()), (Some(BACKGROUNDS[0]), Some(BORDERS[0])), "{name}");
        let background = design_shape(&again, reopened, "background");
        for lock in BACKGROUND_LOCKS {
            assert_eq!(number(&again, reopened, background.id, lock), 1.0, "{name}: {lock}");
        }
        let border = design_shape(&again, reopened, "border");
        assert_eq!(number_or(&again, reopened, border.id, &user("ShowFooter")), Some(0.0), "{name}: the footer stays hidden");
        assert_eq!(shown_text(&footer(&border, "PAGENUMBER")), "Page 1", "{name}");
        // The item runs in the reopened drawing too.
        run(&mut again, "shape.run_action", json!({"id": border.id, "page": reopened, "row": "HideFooter"}));
        assert_eq!(number_or(&again, reopened, border.id, &user("ShowFooter")), Some(1.0), "{name}");
        // None takes both off in the reopened drawing.
        run(&mut again, "page.design_background", json!({"design": "none", "page": first}));
        run(&mut again, "page.design_border", json!({"design": "none", "page": first}));
        assert!(doc(&again).page(reopened).is_none(), "{name}");
    }
}

/// The box of a shape on its page: left, bottom, right and top.
fn box_of(s: &Session, page: u32, id: u32) -> (f64, f64, f64, f64) {
    let (x, y) = (number(s, page, id, "PinX") - number(s, page, id, "LocPinX"), number(s, page, id, "PinY") - number(s, page, id, "LocPinY"));
    (x, y, x + number(s, page, id, "Width"), y + number(s, page, id, "Height"))
}

/// The footer stands in the bottom margin, under the frame, on the page and clear of every other member of every border, on a portrait and a landscape page.
#[test]
fn the_footer_of_every_border_stands_clear_of_its_pieces() {
    for (units, landscape) in [("metric", false), ("us", true)] {
        let mut s = drawing(units);
        let page = first_page(&s);
        if landscape {
            run(&mut s, "page.size", json!({"width": 11.0, "height": 8.5, "page": page}));
        }
        let listed = run(&mut s, "page.designs", json!({}));
        let mut met = Vec::new();
        for design in listed["borders"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_owned()) {
            let back = apply(&mut s, "page.design_border", &design, page);
            let group = design_shape(&s, back, "border");
            let footers: Vec<u32> = ["PAGENUMBER", "NOW"].iter().map(|call| footer(&group, call).id).collect();
            let (pw, ph) = page_size(&s, back);
            for f in &footers {
                let fb = box_of(&s, back, *f);
                assert!(
                    fb.0 >= -1.0e-9 && fb.1 >= -1.0e-9 && fb.2 <= pw + 1.0e-9 && fb.3 <= ph + 1.0e-9,
                    "{units} {design}: the footer is on the {pw} by {ph} page: {fb:?}"
                );
                for member in group.children.iter().filter(|m| !footers.contains(&m.id)) {
                    let mb = box_of(&s, back, member.id);
                    let overlaps = fb.0 < mb.2 - 1.0e-9 && mb.0 < fb.2 - 1.0e-9 && fb.1 < mb.3 - 1.0e-9 && mb.1 < fb.3 - 1.0e-9;
                    if overlaps {
                        met.push(format!("{units} {design}: footer {f} {fb:?} meets member {} ({}) {mb:?}", member.id, mark(member)));
                    }
                }
            }
        }
        assert!(met.is_empty(), "{}", met.join("\n"));
    }
}
