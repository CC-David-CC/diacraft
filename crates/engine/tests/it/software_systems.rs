//! The system, program and website stencils (`/`: COM and OLE, Enterprise Application, Language Level Shapes, Memory Objects, Conceptual
//! Web Site Shapes, Web Site Map Shapes) reached through the commands a person and a program use: `stencil.list`, `stencil.open`, `stencil.search`, `shape.drop`, `shape.actions`,
//! `shape.run_action`, `shapedata.list`, `hyperlink.list` and the saves. Each spec's inventory (SV1), units (SV2) and every master's M20 vectors are checked against the numbers the
//! specs give (`software_systems/vectors.rs`), never against DiaCraft's own tables.

use std::collections::BTreeMap;

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use serde_json::{Value, json};

mod vectors;
use vectors::{VECTORS, Want};

/// The stencils, their masters in DiaCraft's order as the specs' R4 tables give them (shown, then hidden), and their Quick Shapes.
const STENCILS: [(&str, &str, usize, usize); 6] = [
    ("com-ole", "COM and OLE", 16, 0),
    ("enterprise-application", "Enterprise Application", 19, 0),
    ("language-level", "Language Level Shapes", 12, 0),
    ("memory-objects", "Memory Objects", 14, 0),
    ("conceptual-web-site", "Conceptual Web Site Shapes", 19, 0),
    ("web-site-map", "Web Site Map Shapes", 41, 38),
];

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A blank drawing of `units` (`us` or `metric`), whose page is unscaled.
fn blank(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// Drops master `master` of `stencil` at `(x, y)` and gives its id.
fn drop(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": x, "y": y, "page": page })))
}

fn stencil_of(master: &str) -> &str {
    master.split('.').next().unwrap()
}

/// Opens the built-in stencil and gives its entry of `stencil.list`, with its masters.
fn opened(s: &mut Session, stencil: &str) -> Value {
    run(s, "stencil.open", json!({ "id": stencil }));
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is open: {listed}")).clone()
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A cell of the shape `id` on `page`, worked out, in inches for a length.
fn cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}

/// The names of the layers the shape is on.
fn layers_of(doc: &Document, page: u32, id: u32) -> Vec<String> {
    let lists = diacraft_engine::draw::layers::lists_of(doc, page, &[id]).unwrap();
    let layers = diacraft_engine::draw::layers::read_layers(doc, page).unwrap();
    lists[0].iter().filter_map(|ix| layers.iter().find(|l| l.ix == *ix).map(|l| l.name.clone())).collect()
}

/// The shape that holds a shape's words: itself, or a group's last member, to which the group sends typing.
fn holder(doc: &Document, page: u32, id: u32) -> u32 {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap();
    shape.children.iter().next_back().map_or(id, |member| member.id)
}

/// The shape's text and its size in points.
fn words(doc: &Document, page: u32, id: u32) -> (String, Option<f64>) {
    let id = holder(doc, page, id);
    let view = shown_text_view(doc, page, id).unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    let addr = diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Size");
    let size =
        res.resolve(&diacraft_doc::SheetRef::Shape(at), &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()).map(|inches| inches * 72.0);
    (view.chars, size)
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

/// The spec's master ids in DiaCraft's order, as each spec's R4 table lists them (transcribed with the vectors' master ids, which run in that order).
fn spec_order(stencil: &str) -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for (_, master, _) in VECTORS.iter() {
        if stencil_of(master) == stencil && !out.contains(master) {
            out.push(master);
        }
    }
    out
}

#[test]
fn sv1_each_stencil_lists_the_specs_masters_in_order_with_the_hidden_link_forms_left_out() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    for (stencil, title, shown, hidden) in STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], title, "{stencil}");
        assert_eq!(entry["category"], "Software and Database", "{stencil}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let opened = opened(&mut s, stencil);
        let masters = ids(&opened["masters"]);
        assert_eq!(masters.len(), shown, "{stencil}: {masters:?}");
        let order = spec_order(stencil);
        assert_eq!(order.len(), shown + hidden, "{stencil}: the spec's vectors name every master");
        assert_eq!(masters, order[..shown].iter().map(|m| (*m).to_owned()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
        // The hidden link forms drop by id and stand in no listing.
        for master in &order[shown..] {
            assert!(master.ends_with("-links"), "{master}");
            assert!(!masters.iter().any(|m| m == master), "{master} is listed");
        }
    }
}

#[test]
fn sv1_the_folders_are_software_and_web_diagram() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    for (stencil, _, _, _) in STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap();
        let path: Vec<&str> = entry["category_path"].as_array().unwrap().iter().filter_map(|f| f["name"].as_str()).collect();
        let folder = if stencil.contains("web-") { "Web Diagram" } else { "Software" };
        assert_eq!(path, ["Software and Database", folder], "{stencil}: {entry}");
    }
}

#[test]
fn sv1_search_finds_each_master_by_its_name_and_its_import_key() {
    let mut s = blank("metric");
    for (stencil, _, _, _) in STENCILS {
        let opened = opened(&mut s, stencil);
        for m in opened["masters"].as_array().unwrap() {
            let (id, name) = (m["id"].as_str().unwrap(), m["name"].as_str().unwrap());
            let found = run(&mut s, "stencil.search", json!({ "text": name }));
            let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == stencil).unwrap_or_else(|| panic!("{name}: {found}"));
            assert!(ids(&group["masters"]).iter().any(|m| m == id), "{name}: {group}");
        }
    }
}

#[test]
fn sv1_the_quick_shapes_are_the_references_in_its_order() {
    let mut s = blank("metric");
    for (stencil, want) in [
        (
            "com-ole",
            vec![
                "com-ole.com-object",
                "com-ole.reference",
                "com-ole.weak-reference",
                "com-ole.vtable",
                "com-ole.interface",
                "com-ole.process-boundary",
            ],
        ),
        (
            "enterprise-application",
            vec![
                "enterprise-application.server",
                "enterprise-application.mainframe",
                "enterprise-application.workstation",
                "enterprise-application.user",
            ],
        ),
        ("language-level", vec!["language-level.function-subroutine", "language-level.function-with-invocation"]),
        ("memory-objects", vec!["memory-objects.3d-stack-top", "memory-objects.3d-stack-middle", "memory-objects.array", "memory-objects.pointer"]),
        ("conceptual-web-site", vec!["conceptual-web-site.home-page", "conceptual-web-site.web-page", "conceptual-web-site.page-element"]),
        (
            "web-site-map",
            vec![
                "web-site-map.html",
                "web-site-map.graphic-bitmap",
                "web-site-map.text",
                "web-site-map.style-sheet",
                "web-site-map.script-client-side",
                "web-site-map.script-server-side",
            ],
        ),
    ] {
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        let got: Vec<String> = ids(&quick["stencils"][0]["masters"]);
        assert_eq!(got, want, "{stencil}: {quick}");
    }
}

// ---- the renames: Applet, Applet Links ---------------------------------------------------------------------------------------------------

/// The reference's names, kept out of shipped words a person reads: written in two parts here.
fn old(rest: &str) -> String {
    format!("{}{rest}", concat!("Ja", "va"))
}

#[test]
fn applet_and_applet_links_are_listed_by_their_new_names_and_found_by_the_reference_names() {
    let mut s = blank("metric");
    let opened = opened(&mut s, "web-site-map");
    let applet = opened["masters"].as_array().unwrap().iter().find(|m| m["id"] == "web-site-map.applet").unwrap();
    assert_eq!(applet["name"], "Applet");
    // No listing, tooltip or search answer shows the old name.
    let text = opened.to_string();
    assert!(!text.contains(&old("")), "the listing names the reference's name: {text}");
    // The link form is hidden: a search answers none of it.
    let links = run(&mut s, "stencil.search", json!({ "text": old(" Links") }));
    assert!(!links.to_string().contains("applet-links"), "{links}");
    for word in [old(""), "applet".to_owned()] {
        let found = run(&mut s, "stencil.search", json!({ "text": word }));
        let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == "web-site-map").unwrap_or_else(|| panic!("{word}: {found}"));
        assert!(ids(&group["masters"]).iter().any(|m| m == "web-site-map.applet"), "{word}: {group}");
        let names: Vec<&str> =
            found["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).filter_map(|m| m["name"].as_str()).collect();
        assert!(!names.iter().any(|n| n.contains(&old(""))), "{word}: {names:?}");
    }
    // A drop by the reference's name is a drop of DiaCraft's master, under its own name.
    for (key, want, name) in [(old(""), "web-site-map.applet", "Applet"), (old(" Links"), "web-site-map.applet-links", "Applet Links")] {
        let id = drop(&mut s, "web-site-map", &key, 2.0, 2.0);
        let doc = s.document().unwrap();
        let shape = doc.find_shape(Owner::Page(page(&s)), id).and_then(|at| doc.shape(&at)).unwrap();
        let master = doc.master(shape.master.unwrap()).unwrap();
        assert_eq!(master.name.as_deref(), Some(name), "{key} drops {want}");
        // The same drop with no stencil named finds it too.
        let p = page(&s);
        let again = id_of(&run(&mut s, "shape.drop", json!({ "master": key, "x": 3.0, "y": 3.0, "page": p })));
        let doc = s.document().unwrap();
        let shape = doc.find_shape(Owner::Page(page(&s)), again).and_then(|at| doc.shape(&at)).unwrap();
        assert_eq!(doc.master(shape.master.unwrap()).unwrap().name.as_deref(), Some(name));
    }
}

// ---- SV2: the units ---------------------------------------------------------------------------------------------------------------------

#[test]
fn sv2_every_master_drops_at_its_metric_size_on_a_us_page_and_a_metric_page() {
    // No spec records a US size: a US page takes the metric file's size (each spec's R5).
    for (stencil, _, shown, hidden) in STENCILS {
        for master in spec_order(stencil).into_iter().take(shown + hidden) {
            let mut sizes = Vec::new();
            for units in ["us", "metric"] {
                let mut s = blank(units);
                let id = drop(&mut s, stencil, master, 4.0, 4.0);
                let doc = s.document().unwrap();
                let p = page(&s);
                sizes.push((cell(doc, p, id, "Width").unwrap(), cell(doc, p, id, "Height").unwrap()));
            }
            assert!((sizes[0].0 - sizes[1].0).abs() < 1e-9 && (sizes[0].1 - sizes[1].1).abs() < 1e-9, "{master}: {sizes:?}");
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

/// The shape `id`'s frame on the page, unturned: its width and height in inches.
fn size(doc: &Document, page: u32, id: u32) -> (f64, f64) {
    let f = shape_frame(doc, page, id).unwrap();
    (f.width, f.height)
}

/// Checks one vector on a fresh metric drop, and says what is wrong.
fn check(vector: &str, master: &str, want: Want) -> Option<String> {
    let mut s = blank("metric");
    let id = drop(&mut s, stencil_of(master), master, 4.0, 4.0);
    let p = page(&s);
    let doc = s.document().unwrap().clone();
    let near = |a: f64, b: f64, slack: f64| (a - b).abs() <= slack;
    match want {
        Want::Size(w, h) => {
            let (gw, gh) = size(&doc, p, id);
            (!(near(gw, w, 6e-4) && near(gh, h, 6e-4))).then(|| format!("{gw:.4} × {gh:.4} in"))
        }
        Want::Cells(w, h) => {
            let (gw, gh) = (cell(&doc, p, id, "Width").unwrap_or(f64::NAN), cell(&doc, p, id, "Height").unwrap_or(f64::NAN));
            (!(near(gw, w, 6e-4) && near(gh, h, 6e-4))).then(|| format!("Width {gw:.4}, Height {gh:.4}"))
        }
        Want::Points(n, places, ends) => {
            let points = connection_points(&doc, p, id);
            if points.len() != n {
                return Some(format!("{} points", points.len()));
            }
            let f = shape_frame(&doc, p, id).unwrap();
            let share = |pt: &diacraft_engine::draw::ConnectionPoint| {
                ((pt.x - (f.pin_x - f.width / 2.0)) / f.width, (pt.y - (f.pin_y - f.height / 2.0)) / f.height)
            };
            let close = |a: (f64, f64), b: (f64, f64)| near(a.0, b.0, 2e-3) && near(a.1, b.1, 2e-3);
            let got: Vec<(f64, f64)> = points.iter().map(share).collect();
            if !places.is_empty() && !got.iter().zip(places).all(|(a, b)| close(*a, *b)) {
                return Some(format!("points at {got:?}"));
            }
            if let Some((first, last)) = ends
                && !(close(got[0], first) && close(got[got.len() - 1], last))
            {
                return Some(format!("first {:?}, last {:?}", got[0], got[got.len() - 1]));
            }
            None
        }
        Want::Data(labels) => {
            let listed = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
            let got: Vec<&str> = listed["fields"].as_array().unwrap().iter().filter_map(|f| f["label"].as_str()).collect();
            (got != labels).then(|| format!("rows {got:?}"))
        }
        Want::Menu(items) => {
            let menu = run(&mut s, "shape.actions", json!({ "id": id }));
            let got: Vec<&str> = menu["items"].as_array().unwrap().iter().filter_map(|i| i["label"].as_str()).collect();
            // The shape's own items, in that order (a connector's menu adds the application's items after them).
            (got.iter().take(items.len()).copied().collect::<Vec<_>>() != items).then(|| format!("items {got:?}"))
        }
        Want::Text(text, pt) => {
            let (got, size) = words(&doc, p, id);
            (got != text || !size.is_some_and(|z| near(z, pt, 1e-6))).then(|| format!("text {got:?} in {size:?} pt"))
        }
        Want::Layer(layer) => {
            let got = layers_of(&doc, p, id);
            (!got.iter().any(|l| l == layer)).then(|| format!("layers {got:?}"))
        }
    }
    .map(|bad| format!("{vector} ({master}): {bad}"))
}

/// Runs every vector of one kind and gathers what is wrong.
fn vectors_of(kind: fn(&Want) -> bool) {
    let bad: Vec<String> = VECTORS.iter().filter(|(_, _, w)| kind(w)).filter_map(|(v, m, w)| check(v, m, *w)).collect();
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn m20_sizes() {
    vectors_of(|w| matches!(w, Want::Size(..)));
}

#[test]
fn m20_one_dimensional_cells() {
    vectors_of(|w| matches!(w, Want::Cells(..)));
}

#[test]
fn m20_connection_points() {
    vectors_of(|w| matches!(w, Want::Points(..)));
}

#[test]
fn m20_shape_data() {
    vectors_of(|w| matches!(w, Want::Data(..)));
}

#[test]
fn m20_menus() {
    vectors_of(|w| matches!(w, Want::Menu(..)));
}

#[test]
fn m20_text() {
    vectors_of(|w| matches!(w, Want::Text(..)));
}

#[test]
fn m20_layers() {
    vectors_of(|w| matches!(w, Want::Layer(..)));
}

#[test]
fn every_master_of_the_six_specs_has_vectors() {
    let mut by_master: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, master, _) in VECTORS.iter() {
        *by_master.entry(master).or_default() += 1;
    }
    assert_eq!(by_master.len(), 159);
}

// ---- the templates that open these stencils --------------------------------------------------------------------------------------------

#[test]
fn the_templates_of_these_stencils_are_listed_and_open_them() {
    let mut s = blank("metric");
    let listed = run(&mut s, "template.list", json!({}));
    let ids: Vec<&str> = listed["templates"].as_array().unwrap().iter().filter_map(|t| t["id"].as_str()).collect();
    for (template, stencils) in [
        ("com_and_ole", vec!["com-ole"]),
        ("enterprise_application", vec!["enterprise-application"]),
        ("program_structure", vec!["memory-objects", "language-level"]),
        ("conceptual_web_site", vec!["web-site-map", "conceptual-web-site"]),
        ("web_site_map", vec!["web-site-map"]),
    ] {
        assert!(ids.contains(&template), "{template} is listed: {ids:?}");
        let mut t = Session::isolated();
        run(&mut t, "file.new", json!({ "template": template }));
        let open = run(&mut t, "stencil.list", json!({}));
        let opened = ids_of_open(&open);
        for stencil in stencils {
            assert!(opened.iter().any(|o| o == stencil), "{template} opens {stencil}: {opened:?}");
        }
    }
}

fn ids_of_open(listed: &Value) -> Vec<String> {
    ids(&listed["stencils"])
}
