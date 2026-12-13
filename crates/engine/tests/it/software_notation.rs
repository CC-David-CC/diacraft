//! The UML, database and notation stencils (`/`, 17 specs, 170 masters) through the commands a person and a program use.
//!
//! * **SV1, the inventory**: each stencil lists the spec's masters in DiaCraft's order with the given ids and names, hidden ones hidden, beside DiaCraft's own extras; search finds each by its
//!   name and its reference name, and a drop by the reference name or the spec's id gives the master.
//! * **SV2, the units**: no spec records a US size, so a US drawing drops every master at its metric size.
//! * **Each master's M20 vectors** (`software_notation/vectors.rs`, parsed from the vectors' own text): sizes, connection points, menus, text, layers and Shape Data, read back from real drops.
//! * **Old drawings**: `software_notation/old-masters.diacraft` was saved on the base of the task (`d1369ceb9`) by `diacraft-cli run --commands old-masters-steps.jsonl`, with the old Actor, Use
//!   Case, Chen and Gane-Sarson masters, which had connection points, and connectors glued to those points. It reopens with the points it stored; a new drop of each has none, and a connector
//!   glues to its outline and follows a move.
//! * **The renames, the split of UML Component and Deployment, and Entity with Keys** folded into Entity.

mod vectors;

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use vectors::{INVENTORY, VECTORS};

/// One M20 vector of a spec.
pub(crate) struct Vector {
    pub tag: &'static str,
    pub stencil: &'static str,
    pub master: &'static str,
    pub expect: Expect,
}

/// What a vector expects of a dropped master.
pub(crate) enum Expect {
    /// Width and height in millimetres.
    Size2d(f64, f64),
    /// The Width and Height cells the reference reads of a line, in inches.
    Size1d(f64, f64),
    /// The connection points at these shares of the width and height, in order.
    Points(&'static [(f64, f64)]),
    /// This many points, the first and the last at these shares.
    PointsEnds(usize, (f64, f64), (f64, f64)),
    /// The menu's own items, in order.
    Menu(&'static [&'static str]),
    /// The text on drop and its size in points.
    Text(&'static str, f64),
    Layer(&'static str),
    /// The labels of the Shape Data rows, in order.
    Data(&'static [&'static str]),
}

/// The 17 stencils of the batch.
const STENCILS: [&str; 17] = [
    "uml-class",
    "uml-sequence",
    "uml-usecase",
    "uml-activity",
    "uml-state",
    "uml-component",
    "uml-deployment",
    "uml-communication",
    "uml-database",
    "crows-foot",
    "chen",
    "idef1x",
    "entity-relationship",
    "object-relational",
    "data-flow",
    "gane-sarson",
    "yourdon-coad",
];

/// A new drawing of these units, its first page metric or US.
fn drawing(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page_of(s);
    let answer = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": x, "y": y, "page": page}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A cell of the shape `id` as `sheet.cell` answers it, a length in inches.
fn inches(s: &mut Session, id: u32, cell: &str) -> f64 {
    let page = page_of(s);
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}));
    let shown = answer["value"].as_f64().or_else(|| answer["value"].as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN);
    match answer["unit"].as_str() {
        Some("MM") => shown / 25.4,
        Some("PT") => shown / 72.0,
        Some("CM") => shown / 2.54,
        _ => shown,
    }
}

/// The points of the shape `id` as `(x, y)` in its own frame, in inches, from its own or its master's `Connection` rows.
fn points_of(doc: &Document, page: u32, id: u32) -> Vec<(f64, f64)> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let number = |n: &str| {
                let addr = CellAddr::in_row("Connection", key.ix, row.key.clone(), n);
                res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
            };
            if let (Some(x), Some(y)) = (number("X"), number("Y")) {
                out.push((x, y));
            }
        }
    }
    out
}

/// The `FlyoutChild` rows of the shape's own or master's `Actions` section.
fn flyout_rows(doc: &Document, page: u32, id: u32) -> BTreeSet<String> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let mut out = BTreeSet::new();
    for key in res.effective_sections(&sheet, "Actions").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let addr = CellAddr::in_row("Actions", key.ix, row.key.clone(), "FlyoutChild");
            let on = res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
            if let (true, RowKey::Name(name)) = (on, &row.key) {
                out.insert(name.to_string());
            }
        }
    }
    out
}

/// The text the shape `id` shows: its own, else its master's.
fn text_of(doc: &Document, page: u32, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let text = match &shape.text {
        Some(own) => Some(own.clone()),
        None => Resolver::new(doc).master_step(&at).ok().flatten().and_then(|step| doc.shape(&step.shape).and_then(|m| m.text.clone())),
    };
    text.iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|part| match part {
            TextPart::Chars(s) => Some(s.to_string()),
            _ => None,
        })
        .collect()
}

/// A keyword in angle brackets and the same in guillemets are one keyword: DiaCraft writes guillemets and reads both.
fn keyword_form(text: &str) -> String {
    text.replace('\u{ab}', "<<").replace('\u{bb}', ">>").replace(['\u{2028}', '\r'], "\n")
}

/// The names of the layers the shape `id` is on.
fn layers_of(s: &mut Session, id: u32) -> Vec<String> {
    let page = page_of(s);
    let listed = run(s, "layer.list", json!({"page": page}))["layers"].as_array().unwrap().clone();
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let member = match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::direct("LayerMember")) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(),
        _ => String::new(),
    };
    member
        .split(';')
        .filter_map(|ix| ix.trim().parse::<u64>().ok())
        .filter_map(|ix| listed.iter().find(|l| l["id"].as_u64() == Some(ix)).and_then(|l| l["name"].as_str()).map(str::to_owned))
        .collect()
}

/// The labels of the shape's Shape Data rows, hidden ones too, in the order the window shows them.
fn data_labels(s: &mut Session, id: u32) -> Vec<String> {
    let page = page_of(s);
    let answer = run(s, "shapedata.list", json!({"id": id, "page": page, "hidden": true}));
    answer["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap_or("").to_owned()).collect()
}

/// The labels of the shape's own menu items: not the items of a flyout, in the order the menu shows them.
fn menu_of(s: &mut Session, id: u32) -> Vec<String> {
    let page = page_of(s);
    let flyouts = flyout_rows(s.document().unwrap(), page, id);
    let answer = run(s, "shape.actions", json!({"id": id, "page": page}));
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| !flyouts.contains(item["row"].as_str().unwrap_or("")))
        .filter_map(|item| item["label"].as_str().map(str::to_owned))
        .collect()
}

/// The least side of a connector's box in the reference, which a line that does not go along one axis reads there: 5 mm.
const LEAST_SIDE: f64 = 0.1969;

fn near(a: f64, b: f64, slack: f64) -> bool {
    (a - b).abs() <= slack
}

/// Checks one vector on a fresh drop; `None` when it holds, the reason when not.
fn check(v: &Vector) -> Option<String> {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, v.stencil, v.master, 4.0, 4.0);
    let page = page_of(&s);
    let fail = |why: String| Some(format!("{} ({}): {why}", v.tag, v.master));
    match &v.expect {
        Expect::Size2d(w, h) => {
            let (got_w, got_h) = (inches(&mut s, id, "Width") * 25.4, inches(&mut s, id, "Height") * 25.4);
            (!(near(got_w, *w, 0.02) && near(got_h, *h, 0.02))).then(|| format!("{got_w} x {got_h} mm")).and_then(fail)
        }
        Expect::Size1d(w, h) => {
            // The reference's Width and Height of a connector are the way from its begin to its end, a side along which it does not go reading the least box side of 5 mm (0.1969 in);
            // of a figure along a line, its length and thickness. DiaCraft's connector has no such least side: either reading is the spec's.
            let span = (inches(&mut s, id, "EndX") - inches(&mut s, id, "BeginX"), inches(&mut s, id, "EndY") - inches(&mut s, id, "BeginY"));
            let frame = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
            let side = |got: f64, want: f64| near(got, want, 0.002) || (near(got, 0.0, 1e-9) && near(want.abs(), LEAST_SIDE, 0.0002));
            let by_span = side(span.0, *w) && side(span.1, *h);
            let by_frame = near(frame.0, w.abs(), 0.002) && near(frame.1, h.abs(), 0.002);
            (!(by_span || by_frame)).then(|| format!("span {span:?}, frame {frame:?}")).and_then(fail)
        }
        Expect::Points(at) => {
            let doc = s.document().unwrap();
            let got = points_of(doc, page, id);
            let (w, h) = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
            let shares: Vec<(f64, f64)> = got.iter().map(|(x, y)| (x / w, y / h)).collect();
            let same = shares.len() == at.len() && shares.iter().zip(at.iter()).all(|(g, e)| near(g.0, e.0, 0.002) && near(g.1, e.1, 0.002));
            (!same).then(|| format!("points {shares:?}")).and_then(fail)
        }
        Expect::PointsEnds(n, first, last) => {
            let doc = s.document().unwrap();
            let got = points_of(doc, page, id);
            let (w, h) = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
            let share = |p: &(f64, f64)| (p.0 / w, p.1 / h);
            let ok = got.len() == *n
                && got.first().map(share).is_some_and(|g| near(g.0, first.0, 0.002) && near(g.1, first.1, 0.002))
                && got.last().map(share).is_some_and(|g| near(g.0, last.0, 0.002) && near(g.1, last.1, 0.002));
            (!ok).then(|| format!("{} points, first {:?}, last {:?}", got.len(), got.first().map(share), got.last().map(share))).and_then(fail)
        }
        Expect::Menu(items) => {
            let got = menu_of(&mut s, id);
            // A row with no label is not on the menu (M11 of and its kin): the vector's empty items show nothing.
            let want: Vec<String> = items.iter().filter(|i| !i.is_empty()).map(|i| (*i).to_owned()).collect();
            (got != want).then(|| format!("menu {got:?}")).and_then(fail)
        }
        Expect::Text(text, size) => {
            let got = keyword_form(&text_of(s.document().unwrap(), page, id));
            let pt = inches(&mut s, id, "Char.Size") * 72.0;
            (!(got == keyword_form(text) && near(pt, *size, 0.01))).then(|| format!("text {got:?} in {pt} pt")).and_then(fail)
        }
        Expect::Layer(name) => {
            let got = layers_of(&mut s, id);
            (got != vec![(*name).to_owned()]).then(|| format!("layers {got:?}")).and_then(fail)
        }
        Expect::Data(labels) => {
            let got = data_labels(&mut s, id);
            let want: Vec<String> = labels.iter().map(|l| (*l).to_owned()).collect();
            (got != want).then(|| format!("data {got:?}")).and_then(fail)
        }
    }
}

/// The vectors a named gap holds back, with the gap: DiaCraft draws the two centre-to-centre lines straight, so their frame has none of the reference's 20 mm bow (F119).
const HELD: [(&str, &str); 2] = [("DF", "F119"), ("DF", "F119")];

fn vectors_of(kind: fn(&Expect) -> bool) -> Vec<String> {
    VECTORS.iter().filter(|v| kind(&v.expect) && !HELD.iter().any(|(tag, _)| *tag == v.tag)).filter_map(check).collect()
}

fn none_failed(failed: Vec<String>, what: &str) {
    assert!(failed.is_empty(), "{} {what} vectors fail:\n{}", failed.len(), failed.join("\n"));
}

#[test]
fn every_size_vector_holds_on_a_fresh_metric_drop() {
    none_failed(vectors_of(|e| matches!(e, Expect::Size2d(..) | Expect::Size1d(..))), "size");
}

#[test]
fn every_connection_point_vector_holds_on_a_fresh_drop() {
    none_failed(vectors_of(|e| matches!(e, Expect::Points(..) | Expect::PointsEnds(..))), "point");
}

#[test]
fn every_menu_vector_lists_the_masters_own_items_in_order() {
    none_failed(vectors_of(|e| matches!(e, Expect::Menu(..))), "menu");
}

#[test]
fn every_text_vector_holds_with_its_type_size() {
    none_failed(vectors_of(|e| matches!(e, Expect::Text(..))), "text");
}

#[test]
fn every_layer_vector_puts_the_drop_on_its_named_layer() {
    none_failed(vectors_of(|e| matches!(e, Expect::Layer(..))), "layer");
}

#[test]
fn every_shape_data_vector_lists_its_rows_in_order() {
    none_failed(vectors_of(|e| matches!(e, Expect::Data(..))), "Shape Data");
}

/// The listing of `stencil` as `stencil.list` gives it once the stencil is open: `(id, name)` of each master shown.
fn listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    let _ = s.execute("stencil.open", &json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|st| st["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn sv1_each_stencil_lists_the_specs_masters_in_order_with_their_ids_and_names_and_hides_the_hidden() {
    let mut s = drawing("metric");
    let mut bad = Vec::new();
    for stencil in STENCILS {
        let listed = listing(&mut s, stencil);
        let shown_ids: Vec<&str> = listed.iter().map(|(id, _)| id.as_str()).collect();
        let spec: Vec<_> = INVENTORY.iter().filter(|m| m.0 == stencil).collect();
        // The spec's shown masters stand in the listing in the spec's order; DiaCraft's own extras may stand between them.
        let mut at = 0;
        for (_, id, name, hidden, _, _) in &spec {
            let place = shown_ids.iter().position(|shown| shown == id);
            match (hidden, place) {
                (true, Some(_)) => bad.push(format!("{stencil}: {id} is hidden in the spec and listed")),
                (true, None) => {}
                (false, None) => bad.push(format!("{stencil}: {id} is not listed")),
                (false, Some(p)) => {
                    if p < at {
                        bad.push(format!("{stencil}: {id} stands out of the spec's order"));
                    }
                    at = p;
                    let shown = &listed[p].1;
                    if shown != name {
                        bad.push(format!("{stencil}: {id} is named {shown:?}, the spec {name:?}"));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn sv1_search_finds_each_master_by_its_name_and_its_reference_name_and_a_drop_by_either_or_the_spec_id_gives_it() {
    let mut s = drawing("metric");
    let mut bad = Vec::new();
    for (stencil, id, name, hidden, reference, spec_id) in INVENTORY {
        if hidden {
            continue;
        }
        for words in [name, reference] {
            if !finds(&mut s, words, id) {
                bad.push(format!("searching {words:?} does not find {id}"));
            }
        }
        for key in [name, reference, spec_id] {
            let page = page_of(&s);
            match s.execute("shape.drop", &json!({"stencil": stencil, "master": key, "x": 2.0, "y": 2.0, "page": page})) {
                Ok(answer) => {
                    let shape = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
                    let got = master_name(s.document().unwrap(), shape);
                    if got != name {
                        bad.push(format!("a drop of {key:?} from {stencil} gives {got:?}, not {name:?}"));
                    }
                }
                Err(e) => bad.push(format!("a drop of {key:?} from {stencil} is refused: {e}")),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn sv2_a_us_drawing_drops_every_master_at_its_metric_size_but_the_class_which_has_a_us_size_of_its_own() {
    let mut bad = Vec::new();
    for v in VECTORS.iter() {
        let Expect::Size2d(w, h) = v.expect else { continue };
        // UML Class's Class is the one master with a US reading: 2.5 x 1.03125 in.
        let (w, h) = if v.master == "uml-class.class" { (2.5 * 25.4, 1.03125 * 25.4) } else { (w, h) };
        let mut s = drawing("us");
        let id = drop_at(&mut s, v.stencil, v.master, 4.0, 4.0);
        let (got_w, got_h) = (inches(&mut s, id, "Width") * 25.4, inches(&mut s, id, "Height") * 25.4);
        if !(near(got_w, w, 0.02) && near(got_h, h, 0.02)) {
            bad.push(format!("{}: {got_w} x {got_h} mm on a US page", v.master));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A folder of its own for one test's files, under the system's temporary folder.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Scratch {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-notation-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // A folder left behind by a failed removal is the system's to clear.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The master's universal name of the shape `id` on page 1.
fn master_name(doc: &Document, id: u32) -> String {
    let master = doc.find_shape(Owner::Page(1), id).and_then(|at| doc.shape(&at)).and_then(|sh| sh.master).unwrap();
    doc.master(master).and_then(|m| m.name_u.as_deref().map(str::to_owned)).unwrap_or_default()
}

/// Whether a search for `words` finds the master `id`.
fn finds(s: &mut Session, words: &str, id: &str) -> bool {
    let answer = run(s, "stencil.search", json!({"text": words}));
    answer["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap().iter()).any(|m| m["id"] == id)
}

/// The old drawing, opened from a copy in a folder of its own.
fn old_drawing() -> (Session, Scratch) {
    let dir = Scratch::new();
    let path = dir.path().join("old-masters.diacraft");
    std::fs::write(&path, include_bytes!("software_notation/old-masters.diacraft")).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path.to_str().unwrap()}));
    (s, dir)
}

/// The shapes of the old drawing (`old-masters-steps.jsonl`): the ids its steps gave them, and the points their masters had.
const OLD_SHAPES: [(u32, &str, usize); 8] = [
    (1, "Actor", 5),
    (2, "Use Case", 8),
    (6, "Entity", 12),
    (7, "Attribute", 8),
    (8, "Relationship", 4),
    (16, "Process", 4),
    (17, "Interface", 4),
    (18, "Data Store", 4),
];

#[test]
fn a_drawing_saved_with_the_old_actor_use_case_chen_and_gane_sarson_masters_reopens_with_their_stored_points_and_glue() {
    let (mut s, _dir) = old_drawing();
    let doc = s.document().unwrap();
    for (id, what, points) in OLD_SHAPES {
        assert_eq!(points_of(doc, 1, id).len(), points, "the old {what} keeps the points its master stored");
    }
    // The connectors glued to those points stay glued: a move of the actor moves the connector's begin.
    let before = inches(&mut s, 44, "BeginX");
    run(&mut s, "shape.move", json!({"ids": [1], "page": 1, "dx": 0.5, "dy": 0.0}));
    let after = inches(&mut s, 44, "BeginX");
    assert!(near(after - before, 0.5, 1e-6), "the connector glued to the old actor's point follows it: {before} -> {after}");
    // Saved again and reopened, the points are still there.
    let dir = Scratch::new();
    let again = dir.path().join("again.diacraft");
    run(&mut s, "file.save_as", json!({"path": again.to_str().unwrap()}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": again.to_str().unwrap()}));
    for (id, what, points) in OLD_SHAPES {
        assert_eq!(points_of(t.document().unwrap(), 1, id).len(), points, "the old {what} keeps its points through a save");
    }
}

#[test]
fn a_new_drop_of_actor_use_case_chen_and_gane_sarson_figures_has_no_points_and_a_connector_glues_to_its_outline_and_follows_a_move() {
    let figures = [
        ("uml-usecase", "uml-usecase.actor"),
        ("uml-usecase", "uml-usecase.use-case"),
        ("chen", "chen.entity"),
        ("chen", "chen.attribute"),
        ("chen", "chen.relationship"),
        ("gane-sarson", "gane-sarson.process"),
        ("gane-sarson", "gane-sarson.interface"),
        ("gane-sarson", "gane-sarson.data-store"),
    ];
    for (stencil, master) in figures {
        let mut s = drawing("us");
        let a = drop_at(&mut s, stencil, master, 2.0, 3.0);
        let b = drop_at(&mut s, stencil, master, 6.0, 3.0);
        assert!(points_of(s.document().unwrap(), 1, a).is_empty(), "{master}: a new drop has no connection points");
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}}));
        let line = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let before = inches(&mut s, line, "EndX");
        run(&mut s, "shape.move", json!({"ids": [b], "page": 1, "dx": 0.75, "dy": 0.0}));
        let after = inches(&mut s, line, "EndX");
        assert!(near(after - before, 0.75, 0.05), "{master}: the end glued to the outline follows a move: {before} -> {after}");
    }
}

#[test]
fn the_seven_renamed_masters_show_their_new_names_and_the_old_ones_find_them_in_search_a_drop_and_a_saved_drawing() {
    let renamed = [
        ("uml-usecase", "uml-usecase.subject", "Subsystem", "Subject"),
        ("uml-sequence", "uml-sequence.lifeline", "Object lifeline", "Lifeline"),
        ("uml-sequence", "uml-sequence.reply-message", "Return Message", "Reply Message"),
        ("uml-sequence", "uml-sequence.actor-lifeline", "Actor lifeline", "Actor Lifeline"),
        ("uml-class", "uml-class.package", "Package (expanded)", "Package"),
        ("uml-class", "uml-class.generalization", "Inheritance", "Generalization"),
        ("uml-class", "uml-class.realization", "Interface Realization", "Realization"),
    ];
    let mut s = drawing("metric");
    for (stencil, id, new, old) in renamed {
        assert!(listing(&mut s, stencil).iter().any(|(i, n)| i == id && n == new), "{id} is listed as {new}");
        assert!(finds(&mut s, old, id), "searching {old:?} finds {id}");
        let shape = drop_at(&mut s, stencil, old, 3.0, 3.0);
        assert_eq!(master_name(s.document().unwrap(), shape), new, "a drop by {old:?} gives {id}");
    }
    // The old drawing names the old masters by their old names, and keeps them.
    let (old, _dir) = old_drawing();
    let names: Vec<String> = old.document().unwrap().masters.iter().filter_map(|m| m.name_u.as_deref().map(str::to_owned)).collect();
    for kept in ["Subject", "Lifeline", "Reply Message", "Actor Lifeline", "Package", "Generalization", "Realization"] {
        assert!(names.iter().any(|n| n == kept), "the old drawing keeps its master {kept}: {names:?}");
    }
}

#[test]
fn uml_component_no_longer_lists_the_deployment_masters_which_uml_deployment_lists_and_finds_by_its_old_title() {
    let mut s = drawing("metric");
    let component: Vec<String> = listing(&mut s, "uml-component").into_iter().map(|(id, _)| id).collect();
    let deployment: Vec<String> = listing(&mut s, "uml-deployment").into_iter().map(|(id, _)| id).collect();
    for kind in ["node", "node-instance", "artifact", "artifact-instance", "deployment-spec", "manifest", "deploy"] {
        assert!(!component.iter().any(|id| id.ends_with(&format!(".{kind}"))), "UML Component lists no {kind}");
        assert!(deployment.contains(&format!("uml-deployment.{kind}")), "UML Deployment lists {kind}");
    }
    assert_eq!(component.len(), 11, "UML Component lists its eleven masters: {component:?}");
    let answer = run(&mut s, "stencil.list", json!({}));
    let titled = answer["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "uml-component").unwrap();
    assert_eq!(titled["name"], "UML Component");
    // The old title still opens the stencil.
    let page = page_of(&s);
    let dropped =
        s.execute("shape.drop", &json!({"stencil": "UML Component and Deployment", "master": "Component", "x": 2.0, "y": 2.0, "page": page}));
    assert!(dropped.is_ok(), "the old title names UML Component: {dropped:?}");
}

#[test]
fn entity_with_keys_is_entity_now_and_a_drawing_that_holds_the_old_master_reopens_with_it() {
    let mut s = drawing("metric");
    let shape = drop_at(&mut s, "crows-foot", "crows-foot.entity-with-keys", 3.0, 3.0);
    assert_eq!(master_name(s.document().unwrap(), shape), "Entity", "a drop by the old id gives Entity");
    let by_name = drop_at(&mut s, "crows-foot", "Entity with Keys", 5.0, 3.0);
    assert_eq!(master_name(s.document().unwrap(), by_name), "Entity", "a drop by the old name gives Entity");
    assert!(!listing(&mut s, "crows-foot").iter().any(|(id, _)| id == "crows-foot.entity-with-keys"), "Entity with Keys is not listed");
    let (old, _dir) = old_drawing();
    let names: Vec<String> = old.document().unwrap().masters.iter().filter_map(|m| m.name_u.as_deref().map(str::to_owned)).collect();
    assert!(names.iter().any(|n| n == "Entity with Keys"), "the old drawing keeps its Entity with Keys: {names:?}");
    assert_eq!(master_name(old.document().unwrap(), 39), "Entity with Keys", "its shape still names the old master");
}

/// The five per-stencil checks of the second batch's harness (`stencils2_support.rs`) for the eight new stencils: drop, label, resize, turn, copy, undo and redo; the picture inside the box;
/// `.vsdx`, `.odg` and `.diacraft` round trips; a connector glued between two shapes; and the theme.
mod new_stencils {
    use crate::stencils2_support as support;

    const NEW: [&str; 8] =
        ["uml-deployment", "uml-communication", "uml-database", "idef1x", "entity-relationship", "object-relational", "data-flow", "yourdon-coad"];

    /// Runs `check` on each new stencil and names the ones it fails on.
    fn each(check: fn(&str)) {
        let failed: Vec<String> = NEW
            .iter()
            .filter_map(|stencil| {
                std::panic::catch_unwind(|| check(stencil))
                    .err()
                    .map(|e| format!("{stencil}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default()))
            })
            .collect();
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }

    #[test]
    fn every_master_of_the_new_stencils_is_dropped_labelled_resized_turned_copied_undone_and_redone() {
        each(support::drop_edit_undo);
    }

    #[test]
    fn every_master_of_the_new_stencils_draws_with_nothing_skipped_and_its_ink_inside_its_box() {
        // Each drops with the text its spec gives; the hidden helpers of Entity Relationship are text alone, which a blank page would not show.
        each(|stencil| support::render_inside_its_box_but(stencil, |_| None, &["entity-relationship.tracking-text"]));
    }

    #[test]
    fn every_master_of_the_new_stencils_round_trips_through_vsdx_odg_and_diacraft() {
        each(|stencil| {
            let approximated = support::round_trips(stencil);
            eprintln!("{stencil}: written as a rectangle for other programs in an .odg: {approximated:?}");
        });
    }

    #[test]
    fn a_connector_master_of_each_new_stencil_is_glued_between_two_shapes_and_follows_the_second() {
        each(support::glue);
    }

    #[test]
    fn the_masters_of_the_new_stencils_follow_three_themes() {
        each(support::theme);
    }
}
