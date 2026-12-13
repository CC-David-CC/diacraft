//! The eleven org chart stencils against their specifications, through the commands a person's program runs: SV1 (each stencil's masters, in order, by id and name), SV2 (the
//! units) and every master's M20 vectors ([`vectors`], read from the vectors' sentences alone), and each declared menu row run through `shape.run_action`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::{VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{number, run};

/// The eleven stencils and their titles (each spec's), in their order in More Shapes: each family in its reference family's place in the reference's list (owner ruling,
/// 2026-11-29, option (b)).
const STENCILS: [(&str, &str); 11] = [
    ("orgchart", "Outline - Organization Chart Shapes"),
    ("orgchart-shaded", "Shaded - Organization Chart Shapes"),
    ("orgchart-compact", "Compact - Organization Chart Shapes"),
    ("orgchart-round", "Round - Organization Chart Shapes"),
    ("orgchart-tab", "Tab - Organization Chart Shapes"),
    ("orgchart-stack", "Stack - Organization Chart Shapes"),
    ("orgchart-raised", "Raised - Organization Chart Shapes"),
    ("orgchart-spacious", "Spacious - Organization Chart Shapes"),
    ("orgchart-side-bar", "Side Bar - Organization Chart Shapes"),
    ("orgchart-split", "Split - Organization Chart Shapes"),
    ("orgchart-underline", "Underline - Organization Chart Shapes"),
];

/// What DiaCraft does not do as a vector says, each by name: the master's kind and the thing that differs (`docs/gaps.md` F105). A gap that closes fails the test until it is taken off.
/// Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: the reporting lines hold no Actions row for them, so `shape.actions` lists none.
const GAPS: [(&str, &str); 3] = [(".dynamic-connector", "menu"), (".dotted-line-report", "menu"), (".direct-additional-manager", "menu")];

fn is_gap(line: &str) -> bool {
    GAPS.iter().any(|(end, what)| line.split_once(' ').is_some_and(|(id, rest)| id.ends_with(end) && rest.starts_with(&format!("{what}:"))))
}

/// A new drawing of `units` (`us` or `metric`) with every stencil of the family open.
fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    for (id, _) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    // The page's chart family is a row of the page: a choice on the empty page makes it, and `choose` writes it.
    run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
    s
}

/// Makes the family of the stencil `stencil` the page's chart family, so that a position master of it drops as itself.
fn choose(s: &mut Session, stencil: &str) {
    let word = stencil.strip_prefix("orgchart-").unwrap_or("outline");
    run(s, "sheet.set_cell", json!({"page": 1, "cell": "User.DiaCraftOrgFamily", "formula": format!("\"{word}\"")}));
}

fn drop(s: &mut Session, stencil: &str, master: &str) -> u32 {
    choose(s, stencil);
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The cell of a shape on page 1 as a number, if the shape holds it or takes it from its master or styles.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The shape that holds the words: itself, or for a group whose `IsTextEditTarget` is 0 its member on top.
fn holder(s: &Session, id: u32) -> u32 {
    if held(s, id, &CellAddr::direct("IsTextEditTarget")) != Some(0.0) {
        return id;
    }
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.children.len().checked_sub(1).and_then(|k| shape.children.get(k)).map(|m| m.id)).unwrap_or(id)
}

/// The items of a shape's own menu that stand on the menu itself: those in no flyout (a row with `FlyoutChild` 1 stands in the flyout of the row before it).
fn top_items(s: &mut Session, id: u32) -> Vec<String> {
    let items = run(s, "shape.actions", json!({"id": id}))["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .filter(|i| {
            let row = i["row"].as_str().unwrap_or_default();
            held(s, id, &CellAddr::in_row("Actions", None, RowKey::name(row), "FlyoutChild")).is_none_or(|n| n == 0.0)
        })
        .map(|i| i["label"].as_str().unwrap().to_owned())
        .collect()
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_new_stencils_are_closed_in_a_new_drawing_and_all_stand_in_organization_chart() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    for (id, title) in STENCILS {
        let open = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == id);
        let found =
            open.or_else(|| answer["available"].as_array().unwrap().iter().find(|e| e["id"] == id)).unwrap_or_else(|| panic!("{id} is not listed"));
        assert!(id == "orgchart" || open.is_none(), "{id}: closed in a new drawing");
        assert_eq!(found["name"], title, "{id}");
        let path = found["category_path"].to_string();
        assert!(path.contains("Business") && path.contains("Organization Chart"), "{id}: {path}");
    }
}

#[test]
fn more_shapes_files_the_eleven_stencils_under_organization_chart_in_the_reference_lists_order() {
    // Owner ruling, 2026-11-29, option (b): Belt, Bound, Cards, Coin, Notch, Panel, Perspective, Petals, Pip, Shapetacular, Stone.
    let mut s = drawing("metric");
    let answer = run(&mut s, "stencil.list", json!({}));
    let all: Vec<Value> = ["stencils", "available"].iter().flat_map(|key| answer[*key].as_array().cloned().unwrap_or_default()).collect();
    let mut filed: Vec<(usize, &str)> = Vec::new();
    for (place, entry) in all.iter().enumerate() {
        let path = entry["category_path"].to_string();
        if path.contains("Organization Chart") {
            filed.push((place, entry["id"].as_str().unwrap()));
        }
    }
    let ids: Vec<&str> = filed.iter().map(|(_, id)| *id).collect();
    assert_eq!(ids, STENCILS.map(|(id, _)| id), "the folder's stencils in the catalogue's order");
}

#[test]
fn the_families_gallery_shows_the_reference_change_style_ten_in_its_order() {
    // Owner ruling 2026-11-30, Q38-C (a): the Change Style gallery shows the reference's ten styles, no Cards.
    let gallery: Vec<&str> = crate::draw::relayout::org_family::families().into_iter().map(|(id, _)| id).collect();
    assert_eq!(gallery, ["outline", "tab", "side-bar", "split", "shaded", "round", "stack", "spacious", "underline", "raised"]);
    assert!(!gallery.contains(&"compact"), "Compact is no tile of the gallery");
}

#[test]
fn the_name_member_holds_the_three_band_locks_and_no_lock_text_edit_and_rounds_picture_member_keeps_its_pin_when_hidden() {
    // The name member holds LockMoveX, LockMoveY and LockRotate on every family. Owner ruling Q48 (a), 2026-12-07: it holds no LockTextEdit, so the name opens for typing
    // where the reference types it.
    // With the flag 1 Round's picture member keeps its PinX, PinY and LocPinY and takes LocPinX 0; Outline's moves to PinX 0 and half the card's height.
    let mut s = drawing("us");
    let id = drop(&mut s, "orgchart", "orgchart.position");
    let members = |s: &Session, id: u32| -> (u32, u32, u32) {
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let group = doc.shape(&at).unwrap();
        let band = group.children.iter().next().unwrap();
        let name = band.children.iter().next().unwrap();
        let frame = group.children.iter().nth(1).unwrap();
        (band.id, name.id, frame.id)
    };
    let (_, outline_name, outline_frame) = members(&s, id);
    for lock in ["LockMoveX", "LockMoveY", "LockRotate"] {
        assert_eq!(held(&s, outline_name, &CellAddr::direct(lock)), Some(1.0), "the Outline name member: {lock}");
    }
    assert_ne!(held(&s, outline_name, &CellAddr::direct("LockTextEdit")), Some(1.0), "the Outline name member holds no LockTextEdit");
    let place =
        |s: &Session, frame: u32| ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"].map(|n| held(s, frame, &CellAddr::direct(n)).unwrap());
    // The master holds the flag at 1 (the owner's ruling of 2026-12-08): 0 shows the frame's place, as Insert Picture writes it.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    let outline_shown = place(&s, outline_frame);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "1"}));
    let outline_hidden = place(&s, outline_frame);
    let card = held(&s, id, &CellAddr::direct("Height")).unwrap();
    assert_eq!(outline_hidden, [0.0, 0.0, 0.0, card * 0.5, 0.0, 0.0], "Outline's hidden place");
    run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    let (_, round_name, round_frame) = members(&s, id);
    for lock in ["LockMoveX", "LockMoveY", "LockRotate"] {
        assert_eq!(held(&s, round_name, &CellAddr::direct(lock)), Some(1.0), "the Round name member: {lock}");
    }
    assert_ne!(held(&s, round_name, &CellAddr::direct("LockTextEdit")), Some(1.0), "the Round name member holds no LockTextEdit");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    let shown = place(&s, round_frame);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "1"}));
    let hidden = place(&s, round_frame);
    assert_eq!((hidden[0], hidden[1]), (0.0, 0.0), "0 by 0");
    assert!((hidden[2] - shown[2]).abs() < 1e-9 && (hidden[3] - shown[3]).abs() < 1e-9, "the pin stays: {hidden:?}, was {shown:?}");
    assert!(hidden[4].abs() < 1e-9, "LocPinX 0: {hidden:?}");
    assert!((hidden[5] - shown[5]).abs() < 1e-9, "LocPinY kept: {hidden:?}, was {shown:?}");
    assert_ne!(outline_shown[2], shown[2], "the families' frames sit at their own places");
}

#[test]
fn the_stack_positions_first_member_holds_lock_text_edit_where_the_outline_band_does_not() {
    // /: the reference's Panel Sheet.2, M4's member 1 (the box), holds LockTextEdit 1; the Outline band holds the band's seven locks only.
    let mut s = drawing("us");
    for master in [
        "orgchart-stack.executive",
        "orgchart-stack.manager",
        "orgchart-stack.position",
        "orgchart-stack.assistant",
        "orgchart-stack.consultant",
        "orgchart-stack.vacancy",
        "orgchart-stack.staff",
    ] {
        let id = drop(&mut s, "orgchart-stack", master);
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let first = doc.shape(&at).unwrap().children.iter().next().unwrap().id;
        assert_eq!(held(&s, first, &CellAddr::direct("LockTextEdit")), Some(1.0), "{master}: the first member's LockTextEdit");
    }
    let id = drop(&mut s, "orgchart", "orgchart.position");
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let first = doc.shape(&at).unwrap().children.iter().next().unwrap().id;
    assert!(held(&s, first, &CellAddr::direct("LockTextEdit")) != Some(1.0), "the Outline band holds no LockTextEdit");
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_and_each_drops_by_its_name_and_its_import_name() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push(v.id);
    }
    assert_eq!(want.values().map(Vec::len).sum::<usize>(), 156, "the eleven specs give 156 masters");
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let listed = listing(&mut s, stencil);
        if listed != *ids {
            wrong.push(format!("{stencil}: listed {listed:?}, the spec's order {ids:?}"));
        }
        choose(&mut s, stencil);
        for id in ids {
            let name = crate::stencil::find_master(id).map(|m| m.name).unwrap_or_else(|| panic!("{id} is a master"));
            let answer = run(&mut s, "shape.drop", json!({"master": name, "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
            let dropped = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
            let doc = s.document().unwrap();
            let master = crate::stencil::builtin_of_shape(doc, 1, dropped).map(|m| m.id);
            if master != Some(*id) {
                wrong.push(format!("{stencil}: the name {name:?} dropped {master:?}"));
            }
        }
    }
    // The reference's names are import keys: a drawing or a person that names one gets DiaCraft's master.
    for (key, id) in [
        ("Executive Belt", "orgchart.executive"),
        ("Staff Belt", "orgchart.staff"),
        ("Manager Bound", "orgchart-shaded.manager"),
        ("Vacancy Shapetacular", "orgchart-split.vacancy"),
    ] {
        if crate::stencil::find_master(key).map(|m| m.id) != Some(id) {
            wrong.push(format!("the import name {key:?} finds {:?}", crate::stencil::find_master(key).map(|m| m.id)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_a_search_finds_each_master_by_its_name_and_its_import_name() {
    let mut s = drawing("metric");
    let mut missed = Vec::new();
    for v in &VECTORS {
        let spec = crate::stencil::find_master(v.id).unwrap();
        let found = run(&mut s, "stencil.search", json!({"text": spec.name}));
        if !found.to_string().contains(&format!("\"{}\"", v.id)) {
            missed.push(format!("{} by {:?}", v.id, spec.name));
        }
    }
    let found = run(&mut s, "stencil.search", json!({"text": "Executive Belt"}));
    assert!(found.to_string().contains("\"orgchart.executive\""), "the import name is a search word: {found}");
    assert!(missed.is_empty(), "not found: {missed:?}");
}

/// The US sizes the order tables give: the only masters of the batch with one.
const US_SIZES: [(&str, (f64, f64)); 13] = [
    ("orgchart.executive", (1.625, 0.875)),
    ("orgchart.manager", (1.625, 0.875)),
    ("orgchart.position", (1.625, 0.875)),
    ("orgchart.assistant", (1.625, 0.875)),
    ("orgchart.consultant", (1.625, 0.875)),
    ("orgchart.vacancy", (1.625, 0.875)),
    ("orgchart.staff", (1.0, 0.25)),
    ("orgchart.team-frame", (3.0, 3.0)),
    ("orgchart.multiple-shapes", (1.0, 0.5)),
    ("orgchart.three-positions", (1.0, 0.5)),
    ("orgchart.title", (2.375, 0.75)),
    ("orgchart.title-date", (2.375, 0.75)),
    ("orgchart-compact.executive", (2.0, 0.5)),
];

#[test]
fn sv2_a_us_drawing_drops_the_masters_with_a_us_size_at_it_and_the_others_at_the_metric_size() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        let want = US_SIZES.iter().find(|(m, _)| *m == v.id).map_or_else(|| v.size_mm.map(|(w, h)| (w / 25.4, h / 25.4)).unwrap(), |(_, size)| *size);
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} in, expected {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Connection points as shares of the width and height from the box's lower left corner, to a thousandth.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let reader = crate::draw::Reader::new(doc);
    let pose = reader.pose(&SheetRef::Shape(at));
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    crate::draw::connection_points(doc, 1, id)
        .iter()
        .map(|p| {
            let (x, y) = pose.down_vector((p.x - pose.pin.0, p.y - pose.pin.1));
            let (lx, ly) = (x + number_of(doc, id, "LocPinX"), y + number_of(doc, id, "LocPinY"));
            (round(lx / w), if h.abs() > 1e-9 { round(ly / h) } else { round(ly) })
        })
        .collect()
}

fn number_of(doc: &diacraft_doc::Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

/// What differs between a drop and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
    choose(&mut s, v.stencil);
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "stencil": v.stencil, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{} drop: not dropped: {why}", v.id)],
    };
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want}", v.id));
    if let Some((w, h)) = v.size_mm {
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        if (got.0 - w).abs() > 0.005 || (got.1 - h).abs() > 0.005 {
            say("size mm", json!(got), json!((w, h)));
        }
    }
    if let Some(length) = v.line_mm {
        let (dx, dy) = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX"), number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"));
        let got = dx.hypot(dy) * 25.4;
        if (got - length).abs() > 0.005 {
            say("length mm", json!(got), json!(length));
        }
    }
    if let Some(count) = v.points {
        let got = shares(&mut s, id);
        let first_ok = v.first_point.is_none_or(|(x, y)| got.first().is_some_and(|p| (p.0 - x).abs() <= 0.0015 && (p.1 - y).abs() <= 0.0015));
        if got.len() != count || !first_ok {
            say("connection points", json!(got), json!((count, v.first_point)));
        }
    }
    if let Some(rows) = v.data {
        let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<(String, bool)> = fields["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["label"].as_str().unwrap().trim().to_owned(), f["invisible"].as_bool().unwrap_or(false)))
            .collect();
        let want: Vec<(String, bool)> = rows.iter().map(|(label, hidden)| (label.trim().to_owned(), *hidden)).collect();
        if got != want {
            say("shape data", json!(got), json!(want));
        }
    }
    if let Some(items) = v.menu {
        let got = top_items(&mut s, id);
        if got != items {
            say("menu", json!(got), json!(items));
        }
    }
    if let Some((pt, across, down)) = v.text {
        let words = holder(&s, id);
        // The vectors are the reference's cells, whose words stand beside a picture. A DiaCraft position holds its picture flag at 1 and centres the words of a card with no
        // picture (the owner's ruling of 2026-12-08), so the alignment is read with the flag at 0, as Insert Picture writes it; and the title of a position with a
        // `name` member stands at its block's foot (`VerticalAlign` 2) and grows upward, clear of the name.
        let flag = CellAddr::in_row("User", None, RowKey::name("DiaCraftOrgPictureHidden"), "Value");
        let position = held(&s, id, &flag).is_some();
        if position {
            run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
        }
        // The Staff's one line stands in the middle of its block (`VerticalAlign` 1) in every family with the flag.
        let down = match (position && words == id, v.id.ends_with(".staff")) {
            (true, false) => 2,
            (true, true) => 1,
            _ => down,
        };
        let size = held(&s, words, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text size pt", json!(size), json!(pt));
        }
        let horizontal = held(&s, words, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(&s, words, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!((horizontal, vertical)), json!((across, down)));
        }
    }
    if let Some(count) = v.handles {
        let answer = run(&mut s, "shape.controls", json!({"id": id, "page": 1}));
        let got = answer["handles"].as_array().map_or(0, Vec::len);
        if got != count {
            say("control handles", json!(got), json!(count));
        }
    }
    wrong
}

#[test]
fn each_master_drops_as_its_m20_vectors_say() {
    let mut wrong = Vec::new();
    let mut tested: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut named = Vec::new();
    for v in &VECTORS {
        let (gaps, found): (Vec<String>, Vec<String>) = differences(v).into_iter().partition(|line| is_gap(line));
        let count = tested.entry(v.stencil).or_default();
        count.0 += 1;
        count.1 += usize::from(found.is_empty() && gaps.is_empty());
        named.extend(gaps);
        wrong.extend(found);
    }
    println!("vectors per stencil (masters, masters that agree): {tested:?}");
    for (end, what) in GAPS {
        assert!(named.iter().any(|line| line.contains(&format!("{end} {what}:"))), "{end}: its {what} now agree; take the gap off the list");
    }
    assert!(wrong.is_empty(), "{} differences\n{}", wrong.len(), wrong.join("\n"));
}

/// The number of undo steps a session holds.
fn undo_steps(s: &mut Session) -> usize {
    s.history().map_or(0, crate::history::History::undo_len)
}

#[test]
fn each_menu_row_with_an_effect_runs_through_shape_run_action_in_one_undo_step() {
    let mut wrong = Vec::new();
    let mut ran = 0usize;
    for v in VECTORS.iter().filter(|v| v.stencil == "orgchart" || v.id.ends_with(".executive")) {
        let Some(spec) = crate::stencil::find_master(v.id) else { continue };
        let Some(catalog) = spec.catalog() else { continue };
        for row in catalog.actions.iter().filter(|a| (a.does.is_some() || a.action.is_some()) && a.invisible == crate::stencil::Flag::Off) {
            let mut s = drawing("metric");
            let id = drop(&mut s, v.stencil, v.id);
            if row.row == "DeletePicture" || row.row == "ShowPicture" {
                // A picture to delete or hide.
                let dir = std::env::temp_dir().join(format!("diacraft-b04-{}-{}", std::process::id(), ran));
                std::fs::create_dir_all(&dir).unwrap();
                let file = dir.join("face.png");
                image_png(&file);
                run(&mut s, "orgchart.picture_set", json!({"id": id, "path": file.to_str().unwrap()}));
            }
            let before = undo_steps(&mut s);
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row.row})) {
                Ok(answer) => {
                    ran += 1;
                    // A choice already made changes nothing, and a dialog's item writes nothing: no step. Any other run is one step.
                    let still = answer.get("opens").is_some() || answer["changed"] == false;
                    let want = before + usize::from(!still);
                    let after = undo_steps(&mut s);
                    if after != want {
                        wrong.push(format!("{} {}: {} undo steps ({answer})", v.id, row.row, after - before));
                    }
                }
                Err(why) => wrong.push(format!("{} {}: {why}", v.id, row.row)),
            }
        }
    }
    assert!(ran > 0, "no menu row ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A small PNG at `path`: 2 by 2 pixels.
fn image_png(path: &std::path::Path) {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 2, 2);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[200, 120, 40, 200, 120, 40, 200, 120, 40, 200, 120, 40]).unwrap();
    }
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn change_position_type_swaps_the_master_for_the_kinds_master_of_the_same_family_and_keeps_the_data() {
    let mut s = drawing("metric");
    let id = drop(&mut s, "orgchart-shaded", "orgchart-shaded.position");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ann Lee"}));
    let before = undo_steps(&mut s);
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Manager"}));
    assert_eq!(undo_steps(&mut s), before + 1, "one undo step");
    let doc = s.document().unwrap();
    assert_eq!(crate::stencil::builtin_of_shape(doc, 1, id).map(|m| m.id), Some("orgchart-shaded.manager"));
    let info = run(&mut s, "orgchart.info", json!({"ids": [id]}));
    assert_eq!(info["selected"][0]["kind"], "Manager", "{info}");
    let data = run(&mut s, "shapedata.list", json!({"id": id, "page": 1}));
    assert!(data.to_string().contains("Ann Lee"), "{data}");
    let w = number(&mut s, id, "Width") * 25.4;
    assert!((w - 31.75).abs() < 0.01, "the manager's own width: {w}");
    let items = run(&mut s, "shape.actions", json!({"id": id}));
    let ticked: Vec<&str> = items["items"].as_array().unwrap().iter().filter(|i| i["checked"] == true).map(|i| i["row"].as_str().unwrap()).collect();
    assert_eq!(ticked, ["Manager"], "the new kind is ticked");
}
